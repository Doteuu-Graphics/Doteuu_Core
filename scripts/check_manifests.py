"""Check dot. manifest v1 examples against the JSON schemas and the extra rules.

Usage (from the repository root):
    python -I scripts/check_manifests.py            # check examples/v1
    python -I scripts/check_manifests.py FILE...    # check given files

Every file under examples/v1/invalid/ must be rejected; every other example must pass.
Rules that JSON Schema cannot express (MANIFEST_V1.md 2.4, 2.8, 5.2, 5.3, 6.2, 6.3, 7.2)
are checked here. This is a stopgap until the dot-manifest crate exists.
Needs Python 3.10+ and jsonschema 4.18+.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parent.parent
SCHEMA_DIR = ROOT / "schemas" / "v1"
EXAMPLE_DIR = ROOT / "examples" / "v1"

SCHEMA_BY_FORMAT = {
    "dot.server-manifest": "server-manifest.schema.json",
    "dot.client-manifest": "client-manifest.schema.json",
    "dot.distribution": "distribution.schema.json",
    "dot.notices": "notices.schema.json",
}

WINDOWS_RESERVED = re.compile(r"^(con|prn|aux|nul|com[1-9]|lpt[1-9])(\..*)?$", re.IGNORECASE)

SERVER_RESERVED = {
    "common": ["server.properties"],
    "bedrock": ["bedrock_server", "bedrock_server.exe", "*.dll", "worlds", "allowlist.json", "permissions.json"],
    "java": [
        "eula.txt", "*.jar", "libraries", "versions", "world", "world_nether", "world_the_end",
        "ops.json", "whitelist.json", "banned-players.json", "banned-ips.json", "usercache.json",
    ],
}
SOFTWARE_RESERVED = {
    "paper": ["config/paper-global.yml"],
    "purpur": ["config/paper-global.yml"],
    "velocity": ["velocity.jar", "velocity.toml", "forwarding.secret"],
}
# MANIFEST_V1 5.5: secrets never travel in a manifest (matched against the file name or the whole path).
SECRET_NAMES = ["*.pem", "*.key", "*.p12", "*.pfx", "*.jks", ".env", ".env.*", "forwarding.secret"]
SECRET_PATHS = ["plugins/floodgate/key.pem"]
CLIENT_PROTECTED = ["saves", "screenshots", "logs", "crash-reports", "servers.dat"]


def load_validators() -> dict[str, Draft202012Validator]:
    resources = []
    schemas = {}
    for path in SCHEMA_DIR.glob("*.schema.json"):
        schema = json.loads(path.read_text(encoding="utf-8"))
        resources.append((schema["$id"], Resource.from_contents(schema)))
        schemas[path.name] = schema
    registry = Registry().with_resources(resources)
    return {
        fmt: Draft202012Validator(schemas[name], registry=registry, format_checker=FormatChecker())
        for fmt, name in SCHEMA_BY_FORMAT.items()
    }


def glob_to_regex(pattern: str) -> re.Pattern[str]:
    """MANIFEST_V1 2.5: * within a segment, ** across segments, a bare name covers its subtree."""
    parts = pattern.split("/")
    body = ""
    for i, part in enumerate(parts):
        last = i == len(parts) - 1
        if part == "**":
            body += ".*" if last else "(?:[^/]+/)*"
        else:
            body += re.escape(part).replace(r"\*", "[^/]*") + ("" if last else "/")
    return re.compile(rf"^{body}(?:/.*)?$", re.IGNORECASE)


def matches_any(path: str, patterns: list[str]) -> str | None:
    return next((p for p in patterns if glob_to_regex(p).match(path)), None)


def check_path(path: str, where: str, errors: list[str]) -> None:
    for segment in path.split("/"):
        if WINDOWS_RESERVED.match(segment):
            errors.append(f"{where}: reserved Windows name '{segment}' in '{path}'")
        if len(segment.encode("utf-8")) > 255:
            errors.append(f"{where}: segment longer than 255 bytes in '{path}'")
    if len(path.encode("utf-8")) > 1024:
        errors.append(f"{where}: path longer than 1024 bytes")


def check_url(url: str, where: str, errors: list[str]) -> None:
    if not url.lower().startswith("https://"):
        # MANIFEST_V1 2.8: relative references must not climb out of the manifest's folder.
        if any(seg == ".." for seg in url.split("?")[0].split("#")[0].split("/")):
            errors.append(f"{where}: relative url must not contain '..': '{url}'")


def check_files(doc: dict, errors: list[str]) -> list[str]:
    seen: dict[str, str] = {}
    paths = []
    for i, entry in enumerate(doc.get("files", [])):
        path = entry["path"]
        where = f"files[{i}]"
        check_path(path, where, errors)
        key = path.lower()
        if key in seen:
            errors.append(f"{where}: '{path}' duplicates '{seen[key]}' (case-insensitive)")
        seen[key] = path
        paths.append(path)
        for j, source in enumerate(entry.get("sources", [])):
            if "url" in source:
                check_url(source["url"], f"{where}.sources[{j}]", errors)
    lowered = sorted(p.lower() for p in paths)
    for a, b in zip(lowered, lowered[1:]):
        if b.startswith(a + "/"):
            errors.append(f"files: '{a}' is both a file and a parent folder of '{b}'")
    for field in ("managedDirectories",):
        for p in doc.get(field, []):
            check_path(p, field, errors)
    protected = doc.get("protectedPaths", [])
    for path in paths:
        if hit := matches_any(path, protected):
            errors.append(f"files: '{path}' is inside protectedPaths '{hit}'")
    return paths


def check_server(doc: dict, errors: list[str]) -> None:
    paths = check_files(doc, errors)
    edition = doc["minecraft"]["edition"]
    software = doc.get("software", {}).get("name")
    reserved = SERVER_RESERVED["common"] + SOFTWARE_RESERVED.get(software, [])
    if software != "velocity":  # a proxy has no worlds; its own files are in SOFTWARE_RESERVED
        reserved += SERVER_RESERVED.get(edition, [])
    else:
        reserved += ["eula.txt", "*.jar"]
    for path in paths:
        name = path.rsplit("/", 1)[-1]
        if matches_any(name, SECRET_NAMES) or matches_any(path, SECRET_PATHS):
            errors.append(f"files: '{path}' is a secret file and must not be in a manifest (5.5)")
        elif hit := matches_any(path, reserved):
            errors.append(f"files: '{path}' is a reserved server path ('{hit}')")
    archives = {e["path"].lower() for e in doc.get("files", []) if e.get("type") == "archive"}
    for i, pack in enumerate(doc.get("bedrock", {}).get("packs", [])):
        if pack["path"].lower() not in archives:
            errors.append(f"bedrock.packs[{i}]: no archive entry at '{pack['path']}'")


def check_client(doc: dict, errors: list[str]) -> None:
    paths = check_files(doc, errors)
    for path in paths:
        if hit := matches_any(path, CLIENT_PROTECTED):
            errors.append(f"files: '{path}' is a built-in protected client path ('{hit}')")
    groups = [g["id"] for g in doc.get("optionalGroups", [])]
    if len(groups) != len(set(groups)):
        errors.append("optionalGroups: duplicate id")
    for i, entry in enumerate(doc.get("files", [])):
        if "group" in entry and entry["group"] not in groups:
            errors.append(f"files[{i}]: unknown group '{entry['group']}'")
    addresses = [s["address"].lower() for s in doc.get("serverList", [])]
    if len(addresses) != len(set(addresses)):
        errors.append("serverList: duplicate address")
    opts = doc.get("options", {})
    both = set(opts.get("enforce", {})) & set(opts.get("initial", {}))
    if both:
        errors.append(f"options: {sorted(both)[0]} in both enforce and initial")
    if len(opts.get("enforce", {})) + len(opts.get("initial", {})) > 200:
        errors.append("options: more than 200 keys")
    if opts and doc["minecraft"]["edition"] != "java":
        errors.append("options: Java only")
    if doc.get("serverList") and doc["minecraft"]["edition"] != "java":
        errors.append("serverList: Java only")
    if doc["minecraft"]["edition"] == "bedrock":
        # MANIFEST_V1 6.4: Bedrock client files go under resource_packs/ only.
        for path in paths:
            if not path.lower().startswith("resource_packs/"):
                errors.append(f"files: '{path}' is outside resource_packs/ (Bedrock client)")
        archives = {e["path"].lower() for e in doc.get("files", []) if e.get("type") == "archive"}
        for i, pack in enumerate(doc.get("bedrock", {}).get("packs", [])):
            if pack["path"].lower() not in archives:
                errors.append(f"bedrock.packs[{i}]: no archive entry at '{pack['path']}'")


def check_distribution(doc: dict, errors: list[str]) -> None:
    ids = [s["id"] for s in doc["servers"]]
    if len(ids) != len(set(ids)):
        errors.append("servers: duplicate id")
    for i, server in enumerate(doc["servers"]):
        channels = [c["id"] for c in server["channels"]]
        if len(channels) != len(set(channels)):
            errors.append(f"servers[{i}].channels: duplicate id")
        if "defaultChannel" in server and server["defaultChannel"] not in channels:
            errors.append(f"servers[{i}]: defaultChannel '{server['defaultChannel']}' is not a channel")
        refs = [("icon", server.get("icon")), ("banner", server.get("banner"))]
        refs += [(f"banners[{j}]", b) for j, b in enumerate(server.get("banners", []))]
        refs += [(f"channels[{j}].manifest", c["manifest"]) for j, c in enumerate(server["channels"])]
        for j, channel in enumerate(server["channels"]):
            if "serverManifest" in channel:
                refs.append((f"channels[{j}].serverManifest", channel["serverManifest"]))
            targets = [t["id"] for t in channel.get("targets", [])]
            if len(targets) != len(set(targets)):
                errors.append(f"servers[{i}].channels[{j}].targets: duplicate id")
            if [t.get("role") for t in channel.get("targets", [])].count("proxy") > 1:
                errors.append(f"servers[{i}].channels[{j}].targets: more than one proxy")
            for k, target in enumerate(channel.get("targets", [])):
                refs.append((f"channels[{j}].targets[{k}].serverManifest", target["serverManifest"]))
        for where, ref in refs:
            if ref:
                check_url(ref["url"], f"servers[{i}].{where}", errors)


def check_notices(doc: dict, errors: list[str]) -> None:
    ids = [item["id"] for item in doc["items"]]
    if len(ids) != len(set(ids)):
        errors.append("items: duplicate id")
    for i, item in enumerate(doc["items"]):
        check_url(item["body"], f"items[{i}].body", errors)


SEMANTIC = {
    "dot.server-manifest": check_server,
    "dot.client-manifest": check_client,
    "dot.distribution": check_distribution,
    "dot.notices": check_notices,
}


def shorten(error) -> str:
    """`not` errors repeat the whole instance; say which rule failed instead."""
    if error.validator == "not":
        return f"must not have {error.validator_value}"
    return error.message if len(error.message) <= 200 else error.message[:200] + "..."


def check(path: Path, validators: dict[str, Draft202012Validator]) -> list[str]:
    try:
        doc = json.loads(path.read_text(encoding="utf-8-sig"))
    except (OSError, ValueError) as e:
        return [f"cannot read JSON: {e}"]
    if not isinstance(doc, dict):
        return ["top level is not an object"]
    fmt = doc.get("format")
    if fmt not in validators:
        return [f"unknown format {fmt!r}"]
    if isinstance(doc.get("schemaVersion"), int) and doc["schemaVersion"] > 1:
        return [f"schemaVersion {doc['schemaVersion']} is newer than this checker (1)"]
    errors = [
        f"schema: {'/'.join(map(str, e.absolute_path)) or '(root)'}: {shorten(e)}"
        for e in validators[fmt].iter_errors(doc)
    ]
    if not errors:
        SEMANTIC[fmt](doc, errors)
    return errors


def main(argv: list[str]) -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    validators = load_validators()
    explicit = [Path(a) for a in argv]
    targets = explicit or sorted(EXAMPLE_DIR.rglob("*.json"))
    failed = 0
    for path in targets:
        errors = check(path, validators)
        expect_invalid = not explicit and "invalid" in path.relative_to(EXAMPLE_DIR).parts
        name = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
        if expect_invalid:
            if errors:
                print(f"ok   (rejected) {name}: {errors[0]}")
            else:
                failed += 1
                print(f"FAIL (accepted) {name}: expected rejection")
        elif errors:
            failed += 1
            print(f"FAIL {name}")
            for e in errors:
                print(f"     - {e}")
        else:
            print(f"ok   {name}")
    print(f"\n{len(targets) - failed}/{len(targets)} as expected")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
