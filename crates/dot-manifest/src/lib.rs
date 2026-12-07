//! Rules of the Dot manifests (`docs/specs/MANIFEST_V1.md`) that every program checks the same way.
//!
//! The Publisher writes manifests; the Server Engine and the Launcher read them and refuse the
//! whole manifest when one rule is broken (§2.4). Keeping the rules in one place means a manifest
//! the Publisher accepts is one the readers accept, and the other way round.
//!
//! What is here: paths (§2.4) and path patterns (§2.5), paths a server manifest may not write
//! (§5.3, plus the Dot Server Engine's own), paths a client manifest may not write (§6.3), secret
//! file names (§5.5) and archive entries (§3.2). Reading the documents themselves stays in each
//! program, which keeps only the fields it uses.
//!
//! Messages are short English sentences; a program that shows them in another language matches
//! on the [`PathProblem`] or [`Reserved`] value instead.

use std::fmt;

/// The largest single file a manifest may list (readers' limit, §2.7)
pub const MAX_FILE: u64 = 2 * 1024 * 1024 * 1024;
/// The most an archive may unpack to when it does not say (§3.2)
pub const MAX_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

const WINDOWS_RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Which §2.4 rule a path breaks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathProblem {
    /// Empty, or longer than 1024 bytes
    Length,
    /// `\`, `:` or a leading `/`
    Form,
    /// An empty, `.` or `..` segment, or one longer than 255 bytes
    Segment,
    /// A segment ending with a space or a dot
    Ending,
    /// A control character or one of `* ? " < > |` (`*` is allowed in patterns)
    Character,
    /// A Windows device name (`nul`, `com1`, also with an extension: `nul.txt`)
    ReservedName,
}

/// A path that breaks §2.4
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathError {
    pub problem: PathProblem,
    pub path: String,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = &self.path;
        match self.problem {
            PathProblem::Length => write!(f, "bad path length: {path:?}"),
            PathProblem::Form => write!(f, "bad path: {path:?}"),
            PathProblem::Segment => write!(f, "bad path segment in {path:?}"),
            PathProblem::Ending => write!(f, "segment ends with a space or dot in {path:?}"),
            PathProblem::Character => write!(f, "bad character in {path:?}"),
            PathProblem::ReservedName => write!(f, "reserved name in {path:?}"),
        }
    }
}

impl std::error::Error for PathError {}

/// §2.4: a relative path under the base folder. `pattern` allows §2.5's `*` (and `**`).
pub fn check_path(path: &str, pattern: bool) -> Result<(), PathError> {
    let fail = |problem| Err(PathError { problem, path: path.to_owned() });
    if path.is_empty() || path.len() > 1024 {
        return fail(PathProblem::Length);
    }
    if path.contains('\\') || path.contains(':') || path.starts_with('/') {
        return fail(PathProblem::Form);
    }
    for seg in path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg.len() > 255 {
            return fail(PathProblem::Segment);
        }
        if seg.ends_with(' ') || seg.ends_with('.') {
            return fail(PathProblem::Ending);
        }
        if seg.chars().any(|c| c.is_control() || "?\"<>|".contains(c) || (!pattern && c == '*')) {
            return fail(PathProblem::Character);
        }
        let stem = seg.split('.').next().unwrap_or("").to_ascii_lowercase();
        if WINDOWS_RESERVED.contains(&stem.as_str()) {
            return fail(PathProblem::ReservedName);
        }
    }
    Ok(())
}

/// §2.5: does `pattern` cover `path`? `*` within a segment, `**` across segments, and a plain
/// folder name covers everything under it. Case is ignored.
pub fn pattern_matches(pattern: &str, path: &str) -> bool {
    fn segs(p: &[&str], s: &[&str]) -> bool {
        match (p.first(), s.first()) {
            (None, None) => true,
            (Some(&"**"), _) => segs(&p[1..], s) || (!s.is_empty() && segs(p, &s[1..])),
            (Some(pp), Some(ss)) => glob(pp, ss) && segs(&p[1..], &s[1..]),
            _ => false,
        }
    }
    fn glob(p: &str, s: &str) -> bool {
        match p.split_once('*') {
            None => p == s,
            Some((head, tail)) => {
                s.starts_with(head) && (head.len()..=s.len()).any(|i| s.is_char_boundary(i) && glob(tail, &s[i..]))
            }
        }
    }
    let pattern = pattern.to_lowercase();
    let path = path.to_lowercase();
    let p: Vec<&str> = pattern.split('/').collect();
    let s: Vec<&str> = path.split('/').collect();
    segs(&p, &s) || (!pattern.contains('*') && path.starts_with(&format!("{pattern}/")))
}

/// §2.4: the first two paths that are the same (ignoring case) or where one is a folder above
/// the other (`mods/a.jar` and `mods/a.jar/b`)
pub fn overlap<S: AsRef<str>>(paths: &[S]) -> Option<(String, String)> {
    let mut lower: Vec<(String, &str)> = paths.iter().map(|p| (p.as_ref().to_lowercase(), p.as_ref())).collect();
    lower.sort();
    lower
        .windows(2)
        .find(|w| w[0].0 == w[1].0 || w[1].0.starts_with(&format!("{}/", w[0].0)))
        .map(|w| (w[0].1.to_owned(), w[1].1.to_owned()))
}

/// §5.3 secret file names: never carried by a manifest (§5.5)
pub const SECRET_NAMES: &[&str] = &["*.pem", "*.key", "*.p12", "*.pfx", "*.jks", ".env", ".env.*", "forwarding.secret"];

/// A file whose name (the last segment of `path`) is a secret file name
pub fn is_secret(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    SECRET_NAMES.iter().any(|p| pattern_matches(p, name))
}

/// Why a Java server manifest may not write a path (§5.3 and the Dot Server Engine's own)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reserved {
    /// Keys, certificates, `.env`, `forwarding.secret` (§5.5)
    Secret,
    /// `server.properties`: ports and visibility are the engine's
    ServerProperties,
    /// `eula.txt`: a person accepts the EULA
    Eula,
    /// `*.jar` at the top, `libraries`, `versions`: server programs come from official sources
    ServerProgram,
    /// Files the engine or the server itself keeps (`dse-*`, `cache`, `.fabric`, `plugins/.paper-remapped`)
    Managed,
    /// `run.bat`, `run.sh`, `user_jvm_args.txt` left by mod loader installers: the engine starts
    /// the server with its own settings
    StartFiles,
    /// `velocity.toml` on a proxy
    ProxySettings,
    /// Worlds and permission lists on a game server
    WorldsAndPermissions,
    /// `config/paper-global.yml` on a game server: it holds the proxy secret
    ProxySecret,
}

impl Reserved {
    pub fn message(self) -> &'static str {
        match self {
            Reserved::Secret => "secret files are never carried by a manifest",
            Reserved::ServerProperties => "server.properties is managed by the engine",
            Reserved::Eula => "the EULA is accepted by a person",
            Reserved::ServerProgram => "server programs come from official sources",
            Reserved::Managed => "managed by the engine or the server itself",
            Reserved::StartFiles => "the engine starts the server with its own settings",
            Reserved::ProxySettings => "proxy settings are managed by the engine",
            Reserved::WorldsAndPermissions => "worlds and permissions are managed by people",
            Reserved::ProxySecret => "paper-global.yml holds the proxy secret and is managed by the engine",
        }
    }
}

impl fmt::Display for Reserved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

/// Worlds and permission lists of a Java game server
const JAVA_WORLD: &[&str] = &[
    "world",
    "world_nether",
    "world_the_end",
    "ops.json",
    "whitelist.json",
    "banned-players.json",
    "banned-ips.json",
    "usercache.json",
];

/// Why a Java server manifest may not write `path`, if it may not. `proxy` is a Velocity server.
pub fn server_reserved(path: &str, proxy: bool) -> Option<Reserved> {
    let any = |list: &[&str]| list.iter().any(|p| pattern_matches(p, path));
    if is_secret(path) {
        return Some(Reserved::Secret);
    }
    if pattern_matches("server.properties", path) {
        return Some(Reserved::ServerProperties);
    }
    if pattern_matches("eula.txt", path) {
        return Some(Reserved::Eula);
    }
    if (!path.contains('/') && pattern_matches("*.jar", path)) || any(&["libraries", "versions"]) {
        return Some(Reserved::ServerProgram);
    }
    if any(&["dse-*", "plugins/.paper-remapped", "cache", ".fabric"]) {
        return Some(Reserved::Managed);
    }
    if any(&["run.bat", "run.sh", "user_jvm_args.txt"]) {
        return Some(Reserved::StartFiles);
    }
    if proxy {
        if pattern_matches("velocity.toml", path) {
            return Some(Reserved::ProxySettings);
        }
    } else {
        if any(JAVA_WORLD) {
            return Some(Reserved::WorldsAndPermissions);
        }
        if pattern_matches("config/paper-global.yml", path) {
            return Some(Reserved::ProxySecret);
        }
    }
    None
}

/// §6.3 paths the Launcher always protects: a client manifest may not write them
pub const CLIENT_PROTECTED: [&str; 5] = ["saves", "screenshots", "logs", "crash-reports", "servers.dat"];

/// A path inside one of [`CLIENT_PROTECTED`]
pub fn client_protected(path: &str) -> bool {
    CLIENT_PROTECTED.iter().any(|p| pattern_matches(p, path))
}

/// §3.2: every entry of an archive passes §2.4, there are no links and it unpacks to at most
/// `limit` bytes. Reads only the ZIP's directory.
pub fn check_zip(bytes: &[u8], limit: u64) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("not a ZIP ({e})"))?;
    let mut total = 0u64;
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i).map_err(|e| e.to_string())?;
        if entry.is_symlink() {
            return Err("link entries are not allowed".into());
        }
        let name = entry.name().map_err(|e| e.to_string())?.trim_end_matches('/').to_owned();
        if name.is_empty() {
            continue;
        }
        check_path(&name, false).map_err(|e| e.to_string())?;
        total = total.saturating_add(entry.size());
        if total > limit {
            return Err("unpacks to more than allowed".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn paths_follow_the_spec() {
        for ok in ["mods/a.jar", "config/x.toml", "a b/c", "résumé/파일.txt", "nulx", "conf"] {
            assert!(check_path(ok, false).is_ok(), "{ok}");
        }
        let bad = [
            ("", PathProblem::Length),
            ("/etc/x", PathProblem::Form),
            ("C:/x", PathProblem::Form),
            ("a\\b", PathProblem::Form),
            ("a//b", PathProblem::Segment),
            ("../x", PathProblem::Segment),
            ("a/./b", PathProblem::Segment),
            ("a /b", PathProblem::Ending),
            ("a./b", PathProblem::Ending),
            ("a?b", PathProblem::Character),
            ("a*b", PathProblem::Character),
            ("a\u{1}b", PathProblem::Character),
            ("NUL.txt", PathProblem::ReservedName),
            ("x/com1", PathProblem::ReservedName),
        ];
        for (path, problem) in bad {
            assert_eq!(check_path(path, false).unwrap_err().problem, problem, "{path:?}");
        }
        assert!(check_path(&"a".repeat(1025), false).is_err() && check_path(&"a".repeat(256), false).is_err());
        assert!(check_path("config/*.json", true).is_ok() && check_path("config/**", true).is_ok());
        assert!(check_path("config/?.json", true).is_err());
        assert_eq!(check_path("../x", false).unwrap_err().to_string(), "bad path segment in \"../x\"");
    }

    #[test]
    fn patterns() {
        assert!(pattern_matches("screenshots", "screenshots/2026/a.png"));
        assert!(pattern_matches("servers.dat", "servers.dat"));
        assert!(pattern_matches("config/*.json", "CONFIG/a.json"));
        assert!(!pattern_matches("config/*.json", "config/sub/a.json"));
        assert!(pattern_matches("config/**", "config/sub/a.json"));
        assert!(pattern_matches("**/*.pem", "a/b/c.pem"));
        assert!(!pattern_matches("saves", "savesx/a"));
        assert!(pattern_matches("*.jar", "Paper.JAR"));
        assert!(pattern_matches("한*", "한글.txt"));
    }

    #[test]
    fn overlaps() {
        assert_eq!(overlap(&["mods/a.jar", "Mods/A.jar"]).map(|p| p.0.to_lowercase()), Some("mods/a.jar".into()));
        assert!(overlap(&["mods/a.jar", "mods/a.jar/b"]).is_some());
        assert!(overlap(&["mods/a.jar", "mods/a.jar2", "config"]).is_none());
        assert!(overlap::<&str>(&[]).is_none());
    }

    #[test]
    fn reserved_and_protected() {
        assert!(is_secret("plugins/floodgate/key.pem") && is_secret(".env.local") && is_secret("forwarding.secret"));
        assert!(!is_secret("config/keys.yml"));
        for (path, why) in [
            ("server.properties", Reserved::ServerProperties),
            ("EULA.txt", Reserved::Eula),
            ("paper.jar", Reserved::ServerProgram),
            ("libraries/x.jar", Reserved::ServerProgram),
            ("dse-state.json", Reserved::Managed),
            (".fabric/remapped", Reserved::Managed),
            ("run.bat", Reserved::StartFiles),
            ("world/level.dat", Reserved::WorldsAndPermissions),
            ("ops.json", Reserved::WorldsAndPermissions),
            ("config/paper-global.yml", Reserved::ProxySecret),
            ("config/server.pem", Reserved::Secret),
        ] {
            assert_eq!(server_reserved(path, false), Some(why), "{path}");
        }
        assert_eq!(server_reserved("velocity.toml", true), Some(Reserved::ProxySettings));
        assert_eq!(server_reserved("forwarding.secret", true), Some(Reserved::Secret));
        assert_eq!(server_reserved("world/level.dat", true), None);
        for ok in ["mods/a.jar", "plugins/x.jar", "config/x.toml", "defaultconfigs/a.toml"] {
            assert_eq!(server_reserved(ok, false), None, "{ok}");
        }
        assert!(client_protected("saves/w/level.dat") && client_protected("Servers.dat") && !client_protected("mods/a.jar"));
    }

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut out);
        for (name, bytes) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored))
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        out.into_inner()
    }

    #[test]
    fn archives() {
        let ok = zip_of(&[("pack/manifest.json", b"{}"), ("pack/a.png", b"12345")]);
        assert!(check_zip(&ok, 100).is_ok());
        assert_eq!(check_zip(&ok, 6).unwrap_err(), "unpacks to more than allowed");
        assert!(check_zip(&zip_of(&[("../evil", b"x")]), 100).is_err());
        assert!(check_zip(&zip_of(&[("a\\b", b"x")]), 100).is_err());
        assert!(check_zip(b"not a zip", 100).unwrap_err().starts_with("not a ZIP"));
    }
}
