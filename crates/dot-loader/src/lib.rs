//! Mod loader versions for the Dot programs (Server Engine, Publisher, Launcher).
//!
//! Which Fabric, NeoForge or Forge version goes with a Minecraft version, which one to choose
//! when nobody named one, and where each loader's official files are. All three programs need
//! the same answers: the publisher fills in the loader version of a new project, the server
//! engine installs the server side and the launcher the client side.
//!
//! This crate has no HTTP client of its own; each program already has one (reqwest or ureq).
//! It says what to ask (the `*_URL` constants and the `installer_url` functions) and reads the
//! answers. Nothing here trusts a response: versions that could not be a plain file or path
//! name are dropped ([`is_safe_version`]).
//!
//! The rules:
//! - **Fabric** — Fabric's meta service marks one loader as `stable`; that is the one to choose.
//!   Beta loaders are left out.
//! - **NeoForge** — the version starts with the game version (`1.21.1` → `21.1.x`,
//!   `26.3` → `26.3.0.x`). The newest release is chosen; a beta only when the game version has
//!   no release yet. Alpha and snapshot builds are left out.
//! - **Forge** — `promotions_slim.json` names a `recommended` and a `latest` version per game
//!   version; recommended wins. Only Minecraft 1.17 and later, the first versions whose
//!   installers leave a plain launch setup.

use std::{cmp::Ordering, collections::HashMap};

use serde::Serialize;
use serde_json::Value;

/// One loader version a user can choose
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderVersion {
    pub version: String,
    /// A release (not a beta)
    pub stable: bool,
    /// The one to choose when nobody named a version
    pub recommended: bool,
}

/// A version that is safe to put in a file name, a path or an address: 1–64 characters of
/// letters, digits and `.-_+`, not starting with a dot
pub fn is_safe_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && !v.starts_with('.')
        && v.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_+".contains(&b))
}

/// A plain release version: dot-separated numbers only (`26.3`, `1.21.1`, `0.20.1`).
/// `-rc`, `-pre`, `-beta` and snapshots are not.
pub fn is_release(v: &str) -> bool {
    !v.is_empty() && v.len() <= 64 && v.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Numbers of the part before `-` or `+` (`21.1.268-beta` → `[21, 1, 268]`); `None` when a part
/// is not a number
fn numbers(v: &str) -> Option<Vec<u64>> {
    v.split(['-', '+']).next()?.split('.').map(|p| p.parse().ok()).collect()
}

/// Compares two versions by their numbers (`1.21.10` > `1.21.9`); with the same numbers a
/// release comes after a pre-release (`21.0.1` > `21.0.1-beta`)
pub fn compare(a: &str, b: &str) -> Ordering {
    let n = |v: &str| numbers(v).unwrap_or_else(|| v.split('.').map(|p| p.parse().unwrap_or(0)).collect());
    n(a).cmp(&n(b)).then_with(|| (!a.contains('-')).cmp(&!b.contains('-')))
}

/// The hash in a checksum file next to a download (`<hex>` or `<hex>  <file name>`), lowercase.
/// `hex_len` is 40 for `.sha1` and 64 for `.sha256`.
pub fn checksum_file(text: &str, hex_len: usize) -> Option<String> {
    let h = text.split_whitespace().next()?;
    (h.len() == hex_len && h.bytes().all(|b| b.is_ascii_hexdigit())).then(|| h.to_ascii_lowercase())
}

/// Sorts newest first, drops repeats and marks the first release as recommended when none is
fn finish(mut list: Vec<LoaderVersion>) -> Vec<LoaderVersion> {
    list.sort_by(|a, b| compare(&b.version, &a.version));
    list.dedup_by(|a, b| a.version == b.version);
    if !list.iter().any(|l| l.recommended) {
        let pick = list.iter().position(|l| l.stable).unwrap_or(0);
        if let Some(l) = list.get_mut(pick) {
            l.recommended = true;
        }
    }
    list
}

/// Fabric (meta.fabricmc.net, maven.fabricmc.net)
pub mod fabric {
    use super::*;

    /// Fabric's meta service; add `/game`, `/loader`, `/loader/<game>` or `/installer`
    pub const META_URL: &str = "https://meta.fabricmc.net/v2/versions";
    /// Fabric's Maven (loader and installer jars)
    pub const MAVEN_URL: &str = "https://maven.fabricmc.net/";
    pub const HOST: &str = "maven.fabricmc.net";

    /// The loader list for a game version
    pub fn loaders_url(game: &str) -> String {
        format!("{META_URL}/loader/{game}")
    }

    /// Game versions Fabric supports (`/game`): releases only, newest first as Fabric lists them
    pub fn games(json: &Value) -> Option<Vec<String>> {
        Some(
            json.as_array()?
                .iter()
                .filter(|g| g["stable"].as_bool() == Some(true))
                .filter_map(|g| g["version"].as_str())
                .filter(|v| is_release(v))
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Loader versions (`/loader` or `/loader/<game>`), newest first, betas left out. The one
    /// Fabric marks `stable` is recommended (else the newest).
    pub fn loaders(json: &Value) -> Option<Vec<LoaderVersion>> {
        let list = json
            .as_array()?
            .iter()
            // the per-game list is `{loader: {...}}`, the full list `{...}`
            .map(|e| if e["loader"].is_object() { &e["loader"] } else { e })
            .filter_map(|l| Some((l["version"].as_str()?, l["stable"].as_bool() == Some(true))))
            .filter(|(v, _)| is_release(v))
            .map(|(v, flagged)| LoaderVersion { version: v.to_owned(), stable: true, recommended: flagged })
            .collect();
        Some(finish(list))
    }

    /// The loader to use when nobody named one
    pub fn pick(json: &Value) -> Option<String> {
        loaders(json)?.into_iter().find(|l| l.recommended).map(|l| l.version)
    }

    /// The newest stable installer (`/installer`): its version and address on Fabric's Maven
    pub fn installer(json: &Value) -> Option<(String, String)> {
        let (v, url) = json
            .as_array()?
            .iter()
            .filter(|i| i["stable"].as_bool() == Some(true))
            .filter_map(|i| Some((i["version"].as_str()?, i["url"].as_str()?)))
            .filter(|(v, _)| is_safe_version(v))
            .max_by(|a, b| compare(a.0, b.0))?;
        (url.starts_with(&format!("https://{HOST}/")) && url.ends_with(".jar")).then(|| (v.to_owned(), url.to_owned()))
    }
}

/// NeoForge (maven.neoforged.net)
pub mod neoforge {
    use super::*;

    /// Every published NeoForge version (`{versions: [...]}`)
    pub const VERSIONS_URL: &str = "https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/neoforge";
    /// The NeoForge artifacts on its Maven
    pub const MAVEN_URL: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge";
    pub const HOST: &str = "maven.neoforged.net";

    /// How a game version starts its NeoForge versions: `1.21.1` → `21.1.`, `1.21` → `21.0.`,
    /// `26.3` → `26.3.0.`, `26.3.1` → `26.3.1.`
    pub fn prefix(game: &str) -> Option<String> {
        if !is_release(game) {
            return None;
        }
        match game.split('.').collect::<Vec<_>>().as_slice() {
            ["1", minor] => Some(format!("{minor}.0.")),
            ["1", minor, patch] => Some(format!("{minor}.{patch}.")),
            [year, drop] => Some(format!("{year}.{drop}.0.")),
            [year, drop, hotfix] => Some(format!("{year}.{drop}.{hotfix}.")),
            _ => None,
        }
    }

    /// The game version of a NeoForge version (`21.1.268` → `1.21.1`, `26.3.0.119` → `26.3`)
    pub fn game_of(version: &str) -> Option<String> {
        match numbers(version)?.as_slice() {
            // before 2026: <minor>.<patch>.<build>
            [minor, patch, _] if (20..25).contains(minor) => {
                Some(if *patch == 0 { format!("1.{minor}") } else { format!("1.{minor}.{patch}") })
            }
            // from 26.1: <year>.<drop>.<hotfix>.<build>
            [year, drop, hotfix, _] if *year >= 25 => {
                Some(if *hotfix == 0 { format!("{year}.{drop}") } else { format!("{year}.{drop}.{hotfix}") })
            }
            _ => None,
        }
    }

    /// Not an alpha or a snapshot (betas stay: early in a game version there are only betas)
    fn usable(v: &str) -> bool {
        is_safe_version(v) && !v.contains("alpha") && !v.contains("snapshot") && !v.contains('+')
    }

    /// The versions in a [`VERSIONS_URL`] answer that belong to a known game version
    pub fn versions(json: &Value) -> Option<Vec<String>> {
        Some(
            json["versions"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .filter(|v| usable(v) && game_of(v).is_some())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// The versions for one game version, newest first; the newest release is recommended
    /// (the newest beta when there is no release)
    pub fn loaders(all: &[String], game: &str) -> Vec<LoaderVersion> {
        let Some(prefix) = prefix(game) else { return Vec::new() };
        let list = all
            .iter()
            .filter(|v| usable(v) && v.starts_with(&prefix) && game_of(v).as_deref() == Some(game))
            .map(|v| LoaderVersion { version: v.clone(), stable: !v.contains('-'), recommended: false })
            .collect();
        finish(list)
    }

    /// The version to use for a game version when nobody named one
    pub fn pick(json: &Value, game: &str) -> Option<String> {
        loaders(&versions(json)?, game).into_iter().find(|l| l.recommended).map(|l| l.version)
    }

    /// The official installer
    pub fn installer_url(loader: &str) -> String {
        format!("{MAVEN_URL}/{loader}/neoforge-{loader}-installer.jar")
    }

    /// The id of the client version the installer leaves in `versions/`
    pub fn client_id(loader: &str) -> String {
        format!("neoforge-{loader}")
    }
}

/// Minecraft Forge (files.minecraftforge.net, maven.minecraftforge.net)
pub mod forge {
    use super::*;

    /// Recommended and latest version per game version
    pub const PROMOTIONS_URL: &str = "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
    /// The Forge artifacts on its Maven
    pub const MAVEN_URL: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";
    /// Every published version (`<version>game-forge</version>`)
    pub const METADATA_URL: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";
    pub const HOST: &str = "maven.minecraftforge.net";
    /// The first game version supported (its installers leave a plain launch setup)
    pub const MIN_GAME: &str = "1.17";

    /// A game version the Dot programs install Forge for (a release, 1.17 or later)
    pub fn supported(game: &str) -> bool {
        is_release(game) && compare(game, MIN_GAME) != Ordering::Less
    }

    /// `(recommended, latest)` of one game version
    pub type Promotion = (Option<String>, Option<String>);

    /// A [`PROMOTIONS_URL`] answer by game version
    pub fn promotions(json: &Value) -> Option<HashMap<String, Promotion>> {
        let mut out: HashMap<String, Promotion> = HashMap::new();
        for (key, value) in json["promos"].as_object()? {
            let (Some((game, kind)), Some(v)) = (key.rsplit_once('-'), value.as_str()) else { continue };
            if !is_release(game) || !is_release(v) {
                continue;
            }
            let entry = out.entry(game.to_owned()).or_default();
            match kind {
                "recommended" => entry.0 = Some(v.to_owned()),
                "latest" => entry.1 = Some(v.to_owned()),
                _ => {}
            }
        }
        Some(out)
    }

    /// `(game, forge)` pairs in a [`METADATA_URL`] answer, plain releases only (old forms such
    /// as `1.7.10-10.13.4.1614-1.7.10` are left out)
    pub fn metadata(xml: &str) -> Vec<(String, String)> {
        xml.split("<version>")
            .skip(1)
            .filter_map(|s| s.split("</version>").next())
            .filter_map(|v| {
                let (game, forge) = v.trim().split_once('-')?;
                (is_release(game) && is_release(forge)).then(|| (game.to_owned(), forge.to_owned()))
            })
            .collect()
    }

    /// The versions for one game version, newest first; recommended (else latest) is recommended
    pub fn loaders(all: &[(String, String)], promotion: Option<&Promotion>, game: &str) -> Vec<LoaderVersion> {
        let pick = promotion.and_then(|(r, l)| r.clone().or_else(|| l.clone()));
        let list = all
            .iter()
            .filter(|(g, _)| g == game)
            .map(|(_, f)| LoaderVersion { version: f.clone(), stable: true, recommended: pick.as_deref() == Some(f) })
            .collect();
        finish(list)
    }

    /// The version to use for a supported game version when nobody named one
    pub fn pick(promotions_json: &Value, game: &str) -> Option<String> {
        if !supported(game) {
            return None;
        }
        let (recommended, latest) = promotions(promotions_json)?.remove(game)?;
        recommended.or(latest)
    }

    /// A Forge version as written by people: `26.3-66.1.9` and `66.1.9` mean the same
    pub fn without_game<'a>(version: &'a str, game: &str) -> &'a str {
        version.strip_prefix(game).and_then(|r| r.strip_prefix('-')).unwrap_or(version)
    }

    /// The official installer
    pub fn installer_url(game: &str, loader: &str) -> String {
        format!("{MAVEN_URL}/{game}-{loader}/forge-{game}-{loader}-installer.jar")
    }

    /// The id of the client version the installer leaves in `versions/`
    pub fn client_id(game: &str, loader: &str) -> String {
        format!("{game}-forge-{loader}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn versions() {
        assert!(is_release("26.3") && is_release("1.21.10") && !is_release("26.4-rc-1") && !is_release("1..2"));
        assert!(is_safe_version("26.3.0.1-beta") && !is_safe_version("../x") && !is_safe_version(".1") && !is_safe_version("a/b"));
        assert_eq!(compare("1.21.10", "1.21.9"), Ordering::Greater);
        assert_eq!(compare("21.0.1", "21.0.1-beta"), Ordering::Greater);
        assert_eq!(compare("26.3.0.2", "26.3.0.119"), Ordering::Less);
        let h = "61e035bf7bf70153e127440ce34de47c9036f0a2d0c65d1529454bd35ceefe4f";
        assert_eq!(checksum_file(&format!("{h}  fabric-installer.jar\n"), 64).as_deref(), Some(h));
        assert_eq!(checksum_file(&h.to_uppercase(), 64).as_deref(), Some(h));
        assert_eq!(checksum_file("<html>", 64), None);
        assert_eq!(checksum_file(&h[..40], 40).as_deref(), Some(&h[..40]));
    }

    #[test]
    fn fabric_lists() {
        let games = fabric::games(&json!([{"version":"26.4-rc-1","stable":false},{"version":"26.3","stable":true},
            {"version":"1.21.11","stable":true}]))
        .unwrap();
        assert_eq!(games, ["26.3", "1.21.11"]);
        let list = json!([
            {"loader":{"version":"0.20.1","stable":true}},{"loader":{"version":"0.20.0","stable":false}},
            {"loader":{"version":"0.20.2-beta.1","stable":false}},{"loader":{"version":"0.19.2","stable":false}}]);
        let loaders = fabric::loaders(&list).unwrap();
        assert_eq!(loaders.iter().map(|l| l.version.as_str()).collect::<Vec<_>>(), ["0.20.1", "0.20.0", "0.19.2"]);
        assert!(loaders[0].recommended && !loaders[1].recommended);
        assert_eq!(fabric::pick(&list).as_deref(), Some("0.20.1"));
        // nothing flagged: the newest
        assert_eq!(fabric::pick(&json!([{"version":"0.19.2"},{"version":"0.20.0"}])).as_deref(), Some("0.20.0"));
        assert!(fabric::pick(&json!([])).is_none());
        assert!(fabric::loaders(&json!({})).is_none());

        let (v, url) = fabric::installer(&json!([
            {"url":"https://maven.fabricmc.net/net/fabricmc/fabric-installer/1.1.2/fabric-installer-1.1.2.jar","version":"1.1.2","stable":true},
            {"url":"https://maven.fabricmc.net/net/fabricmc/fabric-installer/1.2.0/fabric-installer-1.2.0.jar","version":"1.2.0","stable":false}]))
        .unwrap();
        assert_eq!(v, "1.1.2");
        assert!(url.ends_with("fabric-installer-1.1.2.jar"));
        assert!(fabric::installer(&json!([{"url":"https://example.com/x.jar","version":"1.0.0","stable":true}])).is_none());
    }

    #[test]
    fn neoforge_versions_map_to_games() {
        assert_eq!(neoforge::prefix("1.21.1").as_deref(), Some("21.1."));
        assert_eq!(neoforge::prefix("1.21").as_deref(), Some("21.0."));
        assert_eq!(neoforge::prefix("26.3").as_deref(), Some("26.3.0."));
        assert_eq!(neoforge::prefix("26.1.2").as_deref(), Some("26.1.2."));
        assert_eq!(neoforge::prefix("26.3-rc-1"), None);
        assert_eq!(neoforge::game_of("21.1.268").as_deref(), Some("1.21.1"));
        assert_eq!(neoforge::game_of("21.0.0-beta").as_deref(), Some("1.21"));
        assert_eq!(neoforge::game_of("26.3.0.119").as_deref(), Some("26.3"));
        assert_eq!(neoforge::game_of("26.1.2.130").as_deref(), Some("26.1.2"));
        assert_eq!(neoforge::game_of("0.25w14craftmine.3-beta"), None);

        let json = json!({"isSnapshot":false,"versions":["0.25w14craftmine.3-beta","21.1.1","21.1.268","26.1.0.0-alpha.1+snapshot-1",
            "26.3.0.0-beta","26.3.0.1-beta","26.3.0.2","26.3.0.119","26.3.0.121+snapshot","26.3.1.0-beta","21.1.270-beta"]});
        let all = neoforge::versions(&json).unwrap();
        assert!(!all.iter().any(|v| v.contains("alpha") || v.contains("craftmine") || v.contains('+')));
        let l = neoforge::loaders(&all, "26.3");
        assert_eq!(l.iter().map(|l| l.version.as_str()).collect::<Vec<_>>(), ["26.3.0.119", "26.3.0.2", "26.3.0.1-beta", "26.3.0.0-beta"]);
        assert!(l[0].recommended && l[0].stable && !l[2].stable);
        // only betas: the newest beta
        let l = neoforge::loaders(&all, "26.3.1");
        assert!(l.len() == 1 && l[0].recommended && !l[0].stable);
        assert!(neoforge::loaders(&all, "1.20.1").is_empty());
        // a newer beta does not beat a release
        assert_eq!(neoforge::pick(&json, "1.21.1").as_deref(), Some("21.1.268"));
        assert_eq!(neoforge::pick(&json, "26.3").as_deref(), Some("26.3.0.119"));
        assert!(neoforge::pick(&json, "1.20.1").is_none());
        assert_eq!(
            neoforge::installer_url("26.3.0.119"),
            "https://maven.neoforged.net/releases/net/neoforged/neoforge/26.3.0.119/neoforge-26.3.0.119-installer.jar"
        );
        assert_eq!(neoforge::client_id("26.3.0.119"), "neoforge-26.3.0.119");
    }

    #[test]
    fn forge_lists_and_promotions() {
        let xml = "<metadata><versioning><versions><version>1.21-51.0.33</version><version>26.3-66.1.9</version>\
                   <version>26.3-66.1.10</version><version>26.3-66.1.8</version>\
                   <version>1.7.10-10.13.4.1614-1.7.10</version></versions></versioning></metadata>";
        let all = forge::metadata(xml);
        assert_eq!(all.len(), 4);
        let json = json!({"homepage":"x","promos":{
            "26.3-latest":"66.1.10","26.3-recommended":"66.1.9","1.21-latest":"51.0.33","1.16.5-recommended":"36.2.34"}});
        let promos = forge::promotions(&json).unwrap();
        let l = forge::loaders(&all, promos.get("26.3"), "26.3");
        assert_eq!(l.iter().map(|l| l.version.as_str()).collect::<Vec<_>>(), ["66.1.10", "66.1.9", "66.1.8"]);
        assert!(l[1].recommended && !l[0].recommended);
        assert!(forge::loaders(&all, promos.get("1.21"), "1.21")[0].recommended);
        assert!(forge::supported("1.17") && forge::supported("26.3") && !forge::supported("1.16.5") && !forge::supported("26.4-rc-1"));
        assert_eq!(forge::pick(&json, "26.3").as_deref(), Some("66.1.9"));
        assert_eq!(forge::pick(&json, "1.21").as_deref(), Some("51.0.33"));
        assert!(forge::pick(&json, "1.16.5").is_none() && forge::pick(&json, "1.20").is_none());
        assert_eq!(forge::without_game("26.3-66.1.9", "26.3"), "66.1.9");
        assert_eq!(forge::without_game("66.1.9", "26.3"), "66.1.9");
        assert_eq!(
            forge::installer_url("26.3", "66.1.9"),
            "https://maven.minecraftforge.net/net/minecraftforge/forge/26.3-66.1.9/forge-26.3-66.1.9-installer.jar"
        );
        assert_eq!(forge::client_id("26.3", "66.1.9"), "26.3-forge-66.1.9");
    }
}
