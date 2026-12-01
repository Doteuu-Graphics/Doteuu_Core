//! Self-update for the Dot programs (Server Engine, Publisher, Launcher).
//!
//! The programs look for new versions in the **GitHub releases of one repository**. Which
//! repository is decided when the program is built (`<PREFIX>_UPDATE_REPO`, falling back to the
//! package's `repository` in Cargo.toml), so a fork that builds its own copy updates from its own
//! repository — public or private. A private repository needs a token with read access to its
//! contents: put in at build time (`<PREFIX>_UPDATE_TOKEN`) or by the user in the update window.
//!
//! This crate has no HTTP client of its own; each program already has one (reqwest or ureq).
//! It says what to ask ([`Source::releases_url`], [`Source::headers`], [`Source::download`]),
//! reads the answer ([`parse_releases`], [`newest`]), picks the file for how the program was
//! installed ([`package_for`], [`pick`]), checks it ([`expected_sha256`], [`sha256_file`]) and
//! hands over to a small helper that waits for the program to quit, installs and starts it
//! again ([`start_install`]).
//!
//! Release files follow the names the release workflows already use:
//! `*_x64-setup.exe` (installer), `*_x64_portable.zip` (portable copy) and an optional
//! `SHA256SUMS.txt`. GitHub also gives every uploaded file a `sha256:` digest; one of the two
//! must be there, or the download is refused.

use std::{
    cmp::Ordering,
    fmt,
    io::{self, Read},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const API: &str = "https://api.github.com";
/// The file that marks a portable copy (next to the executable), same in all three programs
pub const PORTABLE_MARKER: &str = "portable";

// ---------------------------------------------------------------- versions

/// `MAJOR.MINOR.PATCH` with an optional `-pre.release` part (SemVer precedence, no build part)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

impl Version {
    /// `v1.2.3`, `1.2.3`, `1.2.3-beta.2` (a leading `v` and a `+build` part are ignored)
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split('+').next()?;
        let (core, pre) = match text.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (text, None),
        };
        let mut parts = core.split('.');
        let num = |s: Option<&str>| -> Option<u64> {
            let s = s?;
            (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
        };
        let (major, minor, patch) = (num(parts.next())?, num(parts.next())?, num(parts.next())?);
        if parts.next().is_some() {
            return None;
        }
        let pre = match pre {
            None => Vec::new(),
            Some(p) => {
                let ids: Vec<String> = p.split('.').map(str::to_owned).collect();
                if ids.iter().any(|i| i.is_empty() || !i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) {
                    return None;
                }
                ids
            }
        };
        Some(Self { major, minor, patch, pre })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)).then_with(|| {
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                // a release is newer than its pre-releases
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(&other.pre) {
                        let ord = match (a.parse::<u64>(), b.parse::<u64>()) {
                            (Ok(x), Ok(y)) => x.cmp(&y),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => a.cmp(b),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ---------------------------------------------------------------- where to look

/// `owner/name` of a GitHub repository: letters, digits, `-`, `_`, `.`
pub fn is_valid_repo(repo: &str) -> bool {
    let ok = |s: &str| {
        !s.is_empty() && s.len() <= 100 && s != "." && s != ".." && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    matches!(repo.split_once('/'), Some((o, n)) if ok(o) && ok(n))
}

/// The repository a build updates from: `override_repo` (`owner/name` or a GitHub address,
/// from `<PREFIX>_UPDATE_REPO` at build time) or else the package's `repository` address.
pub fn repo_for_build(override_repo: Option<&str>, cargo_repository: &str) -> Option<String> {
    let pick = |s: &str| -> Option<String> {
        let s = s.trim().trim_end_matches('/').trim_end_matches(".git");
        let s = s.strip_prefix("https://github.com/").unwrap_or(s);
        is_valid_repo(s).then(|| s.to_owned())
    };
    override_repo.filter(|s| !s.trim().is_empty()).and_then(pick).or_else(|| pick(cargo_repository))
}

/// Where to look: a repository and, for a private one, a token that can read it
#[derive(Clone)]
pub struct Source {
    pub repo: String,
    pub token: Option<String>,
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // never print the token
        f.debug_struct("Source").field("repo", &self.repo).field("token", &self.token.as_ref().map(|_| "***")).finish()
    }
}

impl Source {
    pub fn new(repo: &str, token: Option<String>) -> Option<Self> {
        is_valid_repo(repo).then(|| Self { repo: repo.to_owned(), token: token.filter(|t| !t.trim().is_empty()) })
    }

    /// The latest releases, newest first (drafts are skipped by [`parse_releases`])
    pub fn releases_url(&self) -> String {
        format!("{API}/repos/{}/releases?per_page=20", self.repo)
    }

    /// The repository's releases page (for "open in the browser")
    pub fn page_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    /// Headers for the GitHub API (User-Agent is required by GitHub)
    pub fn headers(&self, user_agent: &str) -> Vec<(String, String)> {
        let mut h = vec![
            ("Accept".to_owned(), "application/vnd.github+json".to_owned()),
            ("X-GitHub-Api-Version".to_owned(), "2022-11-28".to_owned()),
            ("User-Agent".to_owned(), user_agent.to_owned()),
        ];
        if let Some(t) = &self.token {
            h.push(("Authorization".to_owned(), format!("Bearer {}", t.trim())));
        }
        h
    }

    /// Address and headers to download an asset. With a token the API address is used (it
    /// answers with a redirect to a signed address; HTTP clients drop the Authorization header
    /// when following a redirect to another host). Without one, the public download address.
    pub fn download(&self, asset: &Asset, user_agent: &str) -> (String, Vec<(String, String)>) {
        match &self.token {
            Some(t) => (
                asset.api_url.clone(),
                vec![
                    ("Accept".to_owned(), "application/octet-stream".to_owned()),
                    ("User-Agent".to_owned(), user_agent.to_owned()),
                    ("Authorization".to_owned(), format!("Bearer {}", t.trim())),
                ],
            ),
            None => (asset.download_url.clone(), vec![("User-Agent".to_owned(), user_agent.to_owned())]),
        }
    }
}

/// Why asking GitHub failed, from the HTTP status (the program words it for people)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// 404: no such repository — or a private one asked without a (good) token
    NotFound,
    /// 401: the token is wrong or expired
    BadToken,
    /// 403/429: rate limit or the token cannot read this repository
    Forbidden,
    Other,
}

pub fn problem_for(status: u16) -> Problem {
    match status {
        404 => Problem::NotFound,
        401 => Problem::BadToken,
        403 | 429 => Problem::Forbidden,
        _ => Problem::Other,
    }
}

/// Korean sentence for a [`Problem`] (all three programs speak Korean)
pub fn problem_text(problem: Problem, has_token: bool) -> &'static str {
    match (problem, has_token) {
        (Problem::NotFound, false) => "릴리스를 찾지 못했어요. 비공개 저장소라면 읽기 권한이 있는 토큰이 필요해요.",
        (Problem::NotFound, true) => "릴리스를 찾지 못했어요. 저장소 이름과 토큰이 그 저장소를 읽을 수 있는지 확인해 주세요.",
        (Problem::BadToken, _) => "토큰이 맞지 않거나 만료됐어요.",
        (Problem::Forbidden, false) => "GitHub 요청 한도에 걸렸어요. 잠시 뒤에 다시 확인해 주세요.",
        (Problem::Forbidden, true) => "이 토큰으로는 저장소를 읽을 수 없거나 요청 한도에 걸렸어요.",
        (Problem::Other, _) => "업데이트를 확인하지 못했어요.",
    }
}

// ---------------------------------------------------------------- releases

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub size: u64,
    /// API address (used with a token)
    pub api_url: String,
    /// Public download address
    pub download_url: String,
    /// `sha256:<hex>` that GitHub records for uploaded files
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub tag: String,
    /// Normalised version (`1.2.3`)
    pub version: String,
    pub name: String,
    /// Release notes (Markdown as written on GitHub)
    pub notes: String,
    pub published_at: String,
    pub prerelease: bool,
    pub page_url: String,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn parsed_version(&self) -> Option<Version> {
        Version::parse(&self.version)
    }
}

#[derive(Deserialize)]
struct RawRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<RawAsset>,
}

#[derive(Deserialize)]
struct RawAsset {
    id: u64,
    name: String,
    #[serde(default)]
    size: u64,
    url: String,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

/// Releases with a version tag, newest version first. Drafts (visible with a token) are left out.
pub fn parse_releases(body: &str) -> Result<Vec<Release>, serde_json::Error> {
    let raw: Vec<RawRelease> = serde_json::from_str(body)?;
    let mut out: Vec<(Version, Release)> = raw
        .into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let v = Version::parse(&r.tag_name)?;
            let release = Release {
                version: v.to_string(),
                name: r.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| r.tag_name.clone()),
                tag: r.tag_name,
                notes: r.body.unwrap_or_default(),
                published_at: r.published_at.unwrap_or_default(),
                prerelease: r.prerelease || v.is_prerelease(),
                page_url: r.html_url,
                assets: r
                    .assets
                    .into_iter()
                    .map(|a| Asset {
                        id: a.id,
                        name: a.name,
                        size: a.size,
                        api_url: a.url,
                        download_url: a.browser_download_url,
                        digest: a.digest,
                    })
                    .collect(),
            };
            Some((v, release))
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(out.into_iter().map(|(_, r)| r).collect())
}

/// The newest release above `current` (pre-releases only when asked for)
pub fn newest<'a>(releases: &'a [Release], current: &Version, prerelease: bool) -> Option<&'a Release> {
    releases
        .iter()
        .filter(|r| prerelease || !r.prerelease)
        .filter_map(|r| Some((r.parsed_version()?, r)))
        .filter(|(v, _)| v > current)
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, r)| r)
}

// ---------------------------------------------------------------- which file

/// How this copy of the program was installed, and so which file updates it
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Package {
    /// Windows installer (`*_x64-setup.exe`), run silently
    Installer,
    /// Portable zip (`*_x64_portable.zip`), unpacked over the program's folder
    Portable,
    /// No automatic install here (other systems, development builds): open the release page
    Manual,
}

/// From the running executable: a `portable` file next to it makes it a portable copy.
/// Development (debug) builds never replace themselves.
pub fn package_for(exe: &Path) -> Package {
    if cfg!(debug_assertions) || !cfg!(all(windows, target_arch = "x86_64")) {
        return Package::Manual;
    }
    match exe.parent() {
        Some(dir) if dir.join(PORTABLE_MARKER).is_file() => Package::Portable,
        Some(_) => Package::Installer,
        None => Package::Manual,
    }
}

/// The release file for `package`
pub fn pick(release: &Release, package: Package) -> Option<&Asset> {
    let lower = |a: &Asset| a.name.to_ascii_lowercase();
    match package {
        Package::Installer => release.assets.iter().find(|a| lower(a).ends_with("x64-setup.exe")),
        Package::Portable => release.assets.iter().find(|a| {
            let n = lower(a);
            n.ends_with(".zip") && n.contains("portable")
        }),
        Package::Manual => None,
    }
}

/// A `SHA256SUMS` file among the release files
pub fn sums_asset(release: &Release) -> Option<&Asset> {
    release.assets.iter().find(|a| a.name.to_ascii_lowercase().starts_with("sha256sums"))
}

/// Expected SHA-256 (lowercase hex) of `asset`: GitHub's digest, else its line in SHA256SUMS
/// (`<hex>  <name>` or `<hex> *<name>`). `None` → the file cannot be checked and is not installed.
pub fn expected_sha256(asset: &Asset, sums: Option<&str>) -> Option<String> {
    let is_hex = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    if let Some(d) = asset.digest.as_deref().and_then(|d| d.strip_prefix("sha256:"))
        && is_hex(d)
    {
        return Some(d.to_ascii_lowercase());
    }
    sums?.lines().find_map(|line| {
        let mut it = line.split_whitespace();
        let hash = it.next()?;
        let name = it.next()?.trim_start_matches('*');
        (is_hex(hash) && name == asset.name).then(|| hash.to_ascii_lowercase())
    })
}

/// SHA-256 (lowercase hex) of a file
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Folder for downloaded packages: `<temp>/dot-update/<program>`
pub fn download_dir(program: &str) -> PathBuf {
    std::env::temp_dir().join("dot-update").join(program)
}

/// Safe file name for an asset (GitHub names are plain, but never trust a path)
pub fn file_name(asset: &Asset) -> String {
    let n: String = asset
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || "-_. ".contains(c) { c } else { '_' })
        .collect();
    let n = n.trim_start_matches('.').trim();
    if n.is_empty() { format!("update-{}", asset.id) } else { n.to_owned() }
}

// ---------------------------------------------------------------- install

/// PowerShell for the helper: wait for the program (`pid`) to quit, install, start it again.
/// Errors go to `<temp>/dot-update/<program>/update.log`, and the old program is started anyway.
pub fn helper_script(package: Package, file: &Path, exe: &Path, pid: u32, log: &Path) -> Option<String> {
    let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "''"));
    let dir = exe.parent()?;
    let install = match package {
        Package::Installer => format!(
            "$p = Start-Process -FilePath {file} -ArgumentList '/S' -Wait -PassThru\n\
             if ($p.ExitCode -ne 0) {{ throw \"installer exit code $($p.ExitCode)\" }}\n\
             Start-Process -FilePath {exe}\n",
            file = q(file),
            exe = q(exe),
        ),
        Package::Portable => format!(
            "$stage = Join-Path ([IO.Path]::GetTempPath()) ('dot-update-' + [guid]::NewGuid())\n\
             Expand-Archive -LiteralPath {file} -DestinationPath $stage -Force\n\
             $src = $stage\n\
             $top = @(Get-ChildItem -LiteralPath $stage)\n\
             if ($top.Count -eq 1 -and $top[0].PSIsContainer) {{ $src = $top[0].FullName }}\n\
             # keep the data folder; everything else comes from the new copy\n\
             Get-ChildItem -LiteralPath $src | Where-Object {{ $_.Name -ne 'data' }} | Copy-Item -Destination {dir} -Recurse -Force\n\
             $new = Get-ChildItem -LiteralPath $src -Filter *.exe | Select-Object -First 1\n\
             Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue\n\
             if ($new) {{ Start-Process -FilePath (Join-Path {dir} $new.Name) }} else {{ Start-Process -FilePath {exe} }}\n",
            file = q(file),
            dir = q(dir),
            exe = q(exe),
        ),
        Package::Manual => return None,
    };
    Some(format!(
        "$ErrorActionPreference = 'Stop'\n\
         try {{\n\
         Wait-Process -Id {pid} -Timeout 600 -ErrorAction SilentlyContinue\n\
         Start-Sleep -Milliseconds 500\n\
         {install}\
         Remove-Item -LiteralPath {file} -Force -ErrorAction SilentlyContinue\n\
         }} catch {{\n\
         Add-Content -LiteralPath {log} -Value (\"$(Get-Date -Format o) $_\")\n\
         Start-Process -FilePath {exe}\n\
         }}\n",
        file = q(file),
        log = q(log),
        exe = q(exe),
    ))
}

/// Start the helper (hidden, detached). The caller then quits the program normally
/// (servers saved, files closed); the helper waits for that, installs and starts the new version.
pub fn start_install(package: Package, file: &Path, exe: &Path, log: &Path) -> io::Result<()> {
    let script = helper_script(package, file, exe, std::process::id(), log)
        .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, "no automatic install for this copy"))?;
    spawn_powershell(&script)
}

#[cfg(windows)]
fn spawn_powershell(script: &str) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    let encoded = base64_utf16le(script);
    let run = |flags: u32| {
        std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-EncodedCommand"])
            .arg(&encoded)
            .creation_flags(flags)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|_| ())
    };
    // leave a job object the program may be in (so the helper outlives the program);
    // a job that forbids that refuses the flag, then start it inside
    run(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB)
        .or_else(|_| run(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP))
}

#[cfg(not(windows))]
fn spawn_powershell(_script: &str) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "automatic install is Windows only"))
}

/// `-EncodedCommand` takes Base64 of UTF-16LE (no quoting problems with paths)
fn base64_utf16le(text: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_like_semver() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("v0.1.10") > v("0.1.9"));
        assert!(v("1.0.0") > v("1.0.0-rc.1"));
        assert!(v("1.0.0-beta.11") > v("1.0.0-beta.2"));
        assert!(v("1.0.0-beta") > v("1.0.0-alpha.1"));
        assert_eq!(v("1.2.3+abc").to_string(), "1.2.3");
        assert!(Version::parse("1.2").is_none());
        assert!(Version::parse("latest").is_none());
    }

    #[test]
    fn repo_comes_from_the_build_or_the_package() {
        let pkg = "https://github.com/Doteuu-Graphics/Doteuu_Launcher";
        assert_eq!(repo_for_build(None, pkg).as_deref(), Some("Doteuu-Graphics/Doteuu_Launcher"));
        assert_eq!(repo_for_build(Some("someone/my-launcher"), pkg).as_deref(), Some("someone/my-launcher"));
        assert_eq!(repo_for_build(Some("https://github.com/someone/x.git"), pkg).as_deref(), Some("someone/x"));
        assert_eq!(repo_for_build(Some(" "), pkg).as_deref(), Some("Doteuu-Graphics/Doteuu_Launcher"));
        assert!(!is_valid_repo("a/b/c") && !is_valid_repo("../x") && !is_valid_repo("a/b?x=1"));
    }

    const RELEASES: &str = r#"[
      {"tag_name":"v0.3.0","name":"","body":"draft","draft":true,"prerelease":false,"html_url":"h3","assets":[]},
      {"tag_name":"v0.2.1-beta.1","body":"b","draft":false,"prerelease":true,"html_url":"h21","assets":[]},
      {"tag_name":"v0.2.0","name":"Dot 0.2.0","body":"notes","draft":false,"prerelease":false,"published_at":"2026-12-01T00:00:00Z","html_url":"h2",
       "assets":[
        {"id":1,"name":"DotLauncher_0.2.0_x64-setup.exe","size":10,"url":"https://api.github.com/a/1","browser_download_url":"https://github.com/d/1","digest":"sha256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"},
        {"id":2,"name":"DotLauncher_0.2.0_x64_portable.zip","size":20,"url":"https://api.github.com/a/2","browser_download_url":"https://github.com/d/2"},
        {"id":3,"name":"SHA256SUMS.txt","size":1,"url":"https://api.github.com/a/3","browser_download_url":"https://github.com/d/3"}]},
      {"tag_name":"nightly","draft":false,"prerelease":false,"html_url":"n","assets":[]},
      {"tag_name":"v0.1.1","draft":false,"prerelease":false,"html_url":"h11","assets":[]}
    ]"#;

    #[test]
    fn finds_the_newest_release_and_its_files() {
        let releases = parse_releases(RELEASES).unwrap();
        assert_eq!(releases.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v0.2.1-beta.1", "v0.2.0", "v0.1.1"]);
        let current = Version::parse("0.1.1").unwrap();
        let stable = newest(&releases, &current, false).unwrap();
        assert_eq!(stable.version, "0.2.0");
        assert_eq!(newest(&releases, &current, true).unwrap().version, "0.2.1-beta.1");
        assert!(newest(&releases, &Version::parse("0.2.0").unwrap(), false).is_none());

        let setup = pick(stable, Package::Installer).unwrap();
        assert_eq!(expected_sha256(setup, None).unwrap(), "a".repeat(64));
        let zip = pick(stable, Package::Portable).unwrap();
        assert_eq!(expected_sha256(zip, None), None);
        let sums = format!("{}  DotLauncher_0.2.0_x64_portable.zip\n{} *other.zip\n", "B".repeat(64), "c".repeat(64));
        assert_eq!(expected_sha256(zip, Some(&sums)).unwrap(), "b".repeat(64));
        assert_eq!(sums_asset(stable).unwrap().id, 3);
    }

    #[test]
    fn tokens_go_to_the_api_and_stay_out_of_debug() {
        let releases = parse_releases(RELEASES).unwrap();
        let asset = &releases[1].assets[0];
        let public = Source::new("o/r", None).unwrap();
        assert_eq!(public.download(asset, "ua").0, "https://github.com/d/1");
        assert!(!public.headers("ua").iter().any(|(k, _)| k == "Authorization"));
        let private = Source::new("o/r", Some("secret-token".into())).unwrap();
        let (url, headers) = private.download(asset, "ua");
        assert_eq!(url, "https://api.github.com/a/1");
        assert!(headers.contains(&("Accept".into(), "application/octet-stream".into())));
        assert!(!format!("{private:?}").contains("secret-token"));
    }

    #[test]
    fn checks_files_and_writes_the_helper() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("x.bin");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(sha256_file(&f).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");

        let exe = Path::new(r"C:\Apps\Dot's\dot.exe");
        let s = helper_script(Package::Portable, Path::new(r"C:\t\p.zip"), exe, 42, Path::new(r"C:\t\log")).unwrap();
        assert!(s.contains("Wait-Process -Id 42") && s.contains(r"'C:\Apps\Dot''s'") && s.contains("-ne 'data'"));
        assert!(helper_script(Package::Manual, &f, exe, 1, &f).is_none());
        assert_eq!(base64_utf16le("A"), "QQA=");
        assert_eq!(file_name(&Asset { id: 9, name: "../a b?.exe".into(), size: 0, api_url: String::new(), download_url: String::new(), digest: None }), "_a b_.exe");
    }
}
