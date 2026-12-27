//! Update check against GitHub releases: version ordering, release parsing and the
//! shared `update-check.json` cache. Networking lives in `deckhand-win::update`.
//!
//! Users choose a channel: stable builds only, or the beta programme, which also
//! offers pre-releases. The app downloads a release's setup program from this
//! repository's assets, checks its SHA-256 and runs it; see `deckhand-win::update`.
use crate::{Result, settings};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, path::Path};

const FILE: &str = "update-check.json";
pub const API_HOST: &str = "api.github.com";
pub const API_PATH: &str = "/repos/zyphlux/DeckHand/releases?per_page=20";
/// Release links from the API must point here before anything opens them.
pub const RELEASES_PAGE: &str = "https://github.com/zyphlux/DeckHand/releases";
/// Release assets are served from here (GitHub then redirects to its CDN).
pub const DOWNLOAD_PREFIX: &str = "https://github.com/zyphlux/DeckHand/releases/download/";
/// The NSIS bundle's file name ends with this, e.g. `DeckHand_0.1.4_x64-setup.exe`.
pub const INSTALLER_SUFFIX: &str = "_x64-setup.exe";
/// Today's installer is under 2 MB; anything near this is not ours.
pub const INSTALLER_LIMIT: u64 = 256 * 1024 * 1024;
/// Automatic checks stay well under GitHub's 60 unauthenticated requests per hour.
pub const CHECK_INTERVAL_SECS: u64 = 6 * 60 * 60;
const NOTES_LIMIT: usize = 4000;

/// A `MAJOR.MINOR.PATCH[-pre][+build]` version, ordered by SemVer 2.0 precedence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    core: [u64; 3],
    pre: Vec<String>,
}

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split_once('+').map_or(text, |(v, _)| v);
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        let mut parts = core.split('.');
        let mut number = || {
            let part = parts.next()?;
            let ok = !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_digit())
                && (part == "0" || !part.starts_with('0'));
            ok.then(|| part.parse().ok()).flatten()
        };
        let core = [number()?, number()?, number()?];
        if parts.next().is_some() {
            return None;
        }
        let pre = match pre {
            None => Vec::new(),
            Some(pre) => {
                let ids: Vec<String> = pre.split('.').map(str::to_owned).collect();
                let valid = ids.iter().all(|id| {
                    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                });
                if !valid {
                    return None;
                }
                ids
            }
        };
        Some(Self { core, pre })
    }
}

fn compare_ident(a: &str, b: &str) -> Ordering {
    let numeric = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    match (numeric(a), numeric(b)) {
        (true, true) => (a.len(), a).cmp(&(b.len(), b)),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(&other.pre) {
                        let order = compare_ident(a, b);
                        if order != Ordering::Equal {
                            return order;
                        }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The setup program attached to a release, which the app downloads and runs itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Installer {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// Lowercase hex SHA-256 from the API's asset digest.
    pub sha256: Option<String>,
    /// The release's `.sha256` file, read when the API gives no digest.
    pub checksum_url: Option<String>,
}

impl Installer {
    fn trusted(&self) -> bool {
        safe_file_name(&self.name)
            && self.name.ends_with(INSTALLER_SUFFIX)
            && trusted_download_url(&self.url)
            && self.url.ends_with(&format!("/{}", self.name))
            && (1..=INSTALLER_LIMIT).contains(&self.size)
            && self
                .sha256
                .as_deref()
                .is_none_or(|h| parse_sha256(h).is_some())
            && self
                .checksum_url
                .as_deref()
                .is_none_or(trusted_download_url)
            && (self.sha256.is_some() || self.checksum_url.is_some())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub url: String,
    pub notes: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
    /// None when the release has no usable setup program; Settings then links the page.
    #[serde(default)]
    pub installer: Option<Installer>,
}

impl Release {
    pub fn version(&self) -> Option<Version> {
        Version::parse(&self.tag)
    }

    pub fn is_newer_than(&self, current: &str) -> bool {
        match (self.version(), Version::parse(current)) {
            (Some(latest), Some(current)) => latest > current,
            _ => false,
        }
    }

    /// Beta builds are GitHub pre-releases or carry a SemVer pre-release tag.
    pub fn is_beta(&self) -> bool {
        self.prerelease || self.version().is_none_or(|v| !v.pre.is_empty())
    }

    fn trusted(&self) -> bool {
        trusted_release_url(&self.url) && self.installer.as_ref().is_none_or(Installer::trusted)
    }
}

/// A link is only trusted when it stays under this repository's release pages.
pub fn trusted_release_url(url: &str) -> bool {
    url.strip_prefix(RELEASES_PAGE)
        .is_some_and(|rest| rest.starts_with('/') && safe_path(rest))
}

/// Downloads must come from this repository's release assets: `.../download/<tag>/<file>`.
pub fn trusted_download_url(url: &str) -> bool {
    url.strip_prefix(DOWNLOAD_PREFIX).is_some_and(|rest| {
        safe_path(rest)
            && matches!(rest.split_once('/'), Some((tag, file)) if !tag.is_empty() && safe_file_name(file))
    })
}

fn safe_path(rest: &str) -> bool {
    rest.len() <= 200
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'-' | b'_' | b'+'))
        && !rest.contains("..")
}

/// A bare file name that is safe to create inside the updates folder.
pub fn safe_file_name(name: &str) -> bool {
    (1..=120).contains(&name.len())
        && !name.starts_with('.')
        && !name.contains("..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'))
}

/// Accepts a 64-digit hex SHA-256, optionally prefixed `sha256:`, and lowercases it.
pub fn parse_sha256(text: &str) -> Option<String> {
    let hex = text.trim();
    let hex = hex.strip_prefix("sha256:").unwrap_or(hex);
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

/// Reads a `sha256sum`-style file: the first word is the hash.
pub fn parse_checksum_file(text: &str) -> Option<String> {
    text.split_whitespace().next().and_then(parse_sha256)
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    digest: Option<String>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

fn installer(assets: &[GitHubAsset]) -> Option<Installer> {
    let setup = assets.iter().find(|a| a.name.ends_with(INSTALLER_SUFFIX))?;
    let sidecar = format!("{}.sha256", setup.name);
    let found = Installer {
        name: setup.name.clone(),
        url: setup.browser_download_url.clone(),
        size: setup.size,
        sha256: setup.digest.as_deref().and_then(parse_sha256),
        checksum_url: assets
            .iter()
            .find(|a| a.name == sidecar)
            .map(|a| a.browser_download_url.clone()),
    };
    found.trusted().then_some(found)
}

impl GitHubRelease {
    fn into_release(self) -> Release {
        let notes = self.body.unwrap_or_default().replace("\r\n", "\n");
        let notes = match notes.char_indices().nth(NOTES_LIMIT) {
            Some((cut, _)) => format!("{}…", &notes[..cut]),
            None => notes,
        };
        Release {
            installer: installer(&self.assets),
            name: self
                .name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| self.tag_name.clone()),
            tag: self.tag_name,
            url: self.html_url,
            notes,
            prerelease: self.prerelease,
            published_at: self.published_at,
        }
    }
}

/// The newest release on each channel. Beta testers get `any`, which can be stable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Latest {
    pub any: Option<Release>,
    pub stable: Option<Release>,
}

/// Picks the highest-versioned published release overall and among stable builds.
pub fn parse_releases(json: &[u8]) -> Result<Latest> {
    let releases: Vec<GitHubRelease> = serde_json::from_slice(json)?;
    let mut ranked: Vec<(Version, Release)> = releases
        .into_iter()
        .filter(|r| !r.draft && trusted_release_url(&r.html_url))
        .filter_map(|r| Version::parse(&r.tag_name).map(|v| (v, r.into_release())))
        .collect();
    ranked.sort_by(|(a, _), (b, _)| b.cmp(a));
    Ok(Latest {
        stable: ranked
            .iter()
            .find(|(_, r)| !r.is_beta())
            .map(|(_, r)| r.clone()),
        any: ranked.into_iter().next().map(|(_, r)| r),
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct UpdateState {
    pub version: u32,
    /// Automatic checks. A manual check from Settings works either way.
    pub enabled: bool,
    /// Beta programme: offer pre-releases as well as stable builds.
    pub beta: bool,
    /// Unix seconds of the last successful check.
    pub checked_at: Option<u64>,
    /// The newest release of any kind.
    pub latest: Option<Release>,
    /// The newest stable release.
    pub latest_stable: Option<Release>,
    /// The tag the tray has already announced, so each release notifies once.
    pub notified_tag: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            beta: false,
            checked_at: None,
            latest: None,
            latest_stable: None,
            notified_tag: None,
        }
    }
}

impl UpdateState {
    pub fn load(dir: &Path) -> Self {
        match settings::load::<Self>(&dir.join(FILE)) {
            Ok(Some(state))
                if state.version == 1
                    && [&state.latest, &state.latest_stable]
                        .into_iter()
                        .flatten()
                        .all(Release::trusted) =>
            {
                state
            }
            Ok(None) => Self::default(),
            Ok(Some(_)) => Self::default(),
            Err(error) => {
                eprintln!("Failed to load {FILE}: {error}");
                Self::default()
            }
        }
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        settings::save(&dir.join(FILE), serde_json::to_vec_pretty(self)?)
    }

    pub fn is_due(&self, now: u64) -> bool {
        self.enabled
            && self
                .checked_at
                .is_none_or(|t| now < t || now - t >= CHECK_INTERVAL_SECS)
    }

    /// The newest release on the user's channel.
    pub fn channel_latest(&self) -> Option<&Release> {
        if self.beta {
            self.latest.as_ref()
        } else {
            self.latest_stable.as_ref()
        }
    }

    pub fn available(&self, current: &str) -> Option<&Release> {
        self.channel_latest().filter(|r| r.is_newer_than(current))
    }

    /// A release the tray should announce now, at most once per tag.
    pub fn to_notify(&self, current: &str) -> Option<&Release> {
        self.available(current)
            .filter(|r| self.enabled && self.notified_tag.as_deref() != Some(r.tag.as_str()))
    }

    /// Re-reads the file before writing so a concurrent toggle in another process survives.
    pub fn record(dir: &Path, latest: Latest, now: u64) -> Result<Self> {
        let mut state = Self::load(dir);
        state.checked_at = Some(now);
        state.latest = latest.any;
        state.latest_stable = latest.stable;
        state.save(dir)?;
        Ok(state)
    }

    pub fn update(dir: &Path, change: impl FnOnce(&mut Self)) -> Result<Self> {
        let mut state = Self::load(dir);
        change(&mut state);
        state.save(dir)?;
        Ok(state)
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn semver_precedence() {
        let ordered = [
            "0.1.0-alpha",
            "0.1.0-alpha.1",
            "0.1.0-alpha.beta",
            "0.1.0-beta",
            "0.1.0-beta.2",
            "0.1.0-beta.11",
            "0.1.0-rc.1",
            "0.1.0",
            "v0.1.1",
            "0.2.0",
            "0.10.0",
            "1.0.0",
        ];
        for pair in ordered.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
        assert_eq!(v("V1.2.3+build.5"), v("1.2.3"));
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.2.x",
            "1.2.3-",
            "1.2.3-a..b",
            "v",
        ] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
    }

    const PAGE: &str = "https://github.com/zyphlux/DeckHand/releases/tag/";
    const DL: &str = "https://github.com/zyphlux/DeckHand/releases/download/";
    const HASH: &str = "5ac9c2831b706045d0c2fd0faeee0fc64ac9ac265c849568f8c220c5f0df3dc1";

    fn release(tag: &str, url: &str, draft: bool, pre: bool) -> serde_json::Value {
        json!({"tag_name":tag,"name":format!("DeckHand {tag}"),"html_url":url,"body":"notes\r\nline",
               "draft":draft,"prerelease":pre,"published_at":"2026-12-25T10:52:04Z","assets":[]})
    }

    fn asset(tag: &str, name: &str, digest: Option<&str>) -> serde_json::Value {
        json!({"name":name,"browser_download_url":format!("{DL}{tag}/{name}"),"size":1748001,"digest":digest})
    }

    fn sample(tag: &str, pre: bool) -> Release {
        Release {
            tag: tag.into(),
            name: format!("DeckHand {tag}"),
            url: format!("{PAGE}{tag}"),
            notes: String::new(),
            prerelease: pre,
            published_at: None,
            installer: None,
        }
    }

    #[test]
    fn picks_highest_release_per_channel() {
        let body = json!([
            release("v0.1.0", &format!("{PAGE}v0.1.0"), false, false),
            release("v0.1.5", &format!("{PAGE}v0.1.5"), false, false),
            release("v0.3.0", &format!("{PAGE}v0.3.0"), true, false),
            release(
                "v0.2.0-beta.1",
                &format!("{PAGE}v0.2.0-beta.1"),
                false,
                true
            ),
            // A SemVer pre-release tag is beta even if the GitHub flag was forgotten.
            release("v0.1.9-rc.1", &format!("{PAGE}v0.1.9-rc.1"), false, false),
            release("nightly", &format!("{PAGE}nightly"), false, false),
            release(
                "v9.0.0",
                "https://evil.example/DeckHand/releases/tag/v9.0.0",
                false,
                false
            ),
            release(
                "v8.0.0",
                "https://github.com/zyphlux/DeckHand/releases/../../x",
                false,
                false
            ),
        ]);
        let latest = parse_releases(body.to_string().as_bytes()).unwrap();
        let any = latest.any.unwrap();
        assert_eq!(any.tag, "v0.2.0-beta.1");
        assert_eq!(any.notes, "notes\nline");
        assert!(any.prerelease && any.is_beta());
        assert!(any.is_newer_than("0.1.0"));
        assert!(!any.is_newer_than("0.2.0"));
        let stable = latest.stable.unwrap();
        assert_eq!(stable.tag, "v0.1.5");
        assert!(!stable.is_beta());

        let none = parse_releases(b"[]").unwrap();
        assert_eq!(none, Latest::default());
        let only_beta = json!([release("v0.1.4", &format!("{PAGE}v0.1.4"), false, true)]);
        let only_beta = parse_releases(only_beta.to_string().as_bytes()).unwrap();
        assert!(only_beta.any.is_some() && only_beta.stable.is_none());
        assert!(parse_releases(b"{\"message\":\"rate limited\"}").is_err());
    }

    #[test]
    fn finds_the_installer_and_its_hash() {
        let tag = "v0.1.4";
        let mut r = release(tag, &format!("{PAGE}{tag}"), false, true);
        r["assets"] = json!([
            asset(tag, "DeckHand_0.1.4_x64-setup.exe.sha256", None),
            asset(
                tag,
                "DeckHand_0.1.4_x64-setup.exe",
                Some(&format!("sha256:{}", HASH.to_uppercase()))
            ),
        ]);
        let any = parse_releases(json!([r.clone()]).to_string().as_bytes())
            .unwrap()
            .any
            .unwrap();
        let installer = any.installer.unwrap();
        assert_eq!(installer.name, "DeckHand_0.1.4_x64-setup.exe");
        assert_eq!(
            installer.url,
            format!("{DL}{tag}/DeckHand_0.1.4_x64-setup.exe")
        );
        assert_eq!(installer.size, 1748001);
        assert_eq!(installer.sha256.as_deref(), Some(HASH));
        assert_eq!(
            installer.checksum_url.as_deref(),
            Some(format!("{DL}{tag}/DeckHand_0.1.4_x64-setup.exe.sha256").as_str())
        );

        // No digest: the .sha256 file is enough.
        r["assets"][1]["digest"] = json!(null);
        let any = parse_releases(json!([r.clone()]).to_string().as_bytes())
            .unwrap()
            .any
            .unwrap();
        assert!(any.installer.unwrap().sha256.is_none());

        // No way to verify, a foreign host, or an absurd size: no installer.
        let mut unverifiable = r.clone();
        unverifiable["assets"] = json!([asset(tag, "DeckHand_0.1.4_x64-setup.exe", None)]);
        let mut foreign = r.clone();
        foreign["assets"][1]["browser_download_url"] =
            json!("https://evil.example/DeckHand_0.1.4_x64-setup.exe");
        let mut huge = r.clone();
        huge["assets"][1]["size"] = json!(INSTALLER_LIMIT + 1);
        let mut renamed = r;
        renamed["assets"][1]["browser_download_url"] =
            json!(format!("{DL}{tag}/other_x64-setup.exe"));
        for bad in [unverifiable, foreign, huge, renamed] {
            let any = parse_releases(json!([bad]).to_string().as_bytes())
                .unwrap()
                .any
                .unwrap();
            assert!(any.installer.is_none());
        }
    }

    #[test]
    fn checksums() {
        assert_eq!(parse_sha256(HASH).as_deref(), Some(HASH));
        assert_eq!(
            parse_sha256(&format!("sha256:{HASH}")).as_deref(),
            Some(HASH)
        );
        assert!(parse_sha256(&HASH[1..]).is_none());
        assert!(parse_sha256(&format!("{}g", &HASH[1..])).is_none());
        assert_eq!(
            parse_checksum_file(&format!("{HASH}  DeckHand_0.1.4_x64-setup.exe\n")).as_deref(),
            Some(HASH)
        );
        assert!(parse_checksum_file("").is_none());
    }

    #[test]
    fn long_notes_are_cut_on_a_char_boundary() {
        let mut r = release("v1.0.0", &format!("{PAGE}v1.0.0"), false, false);
        r["body"] = json!("界".repeat(NOTES_LIMIT + 10));
        r["name"] = json!(" ");
        let best = parse_releases(json!([r]).to_string().as_bytes())
            .unwrap()
            .any
            .unwrap();
        assert_eq!(best.notes.chars().count(), NOTES_LIMIT + 1);
        assert_eq!(best.name, "v1.0.0");
    }

    #[test]
    fn cache_round_trip_and_schedule() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let state = UpdateState::load(dir);
        assert_eq!(state, UpdateState::default());
        assert!(!state.beta);
        assert!(state.is_due(1000));

        let stable = sample("v0.2.0", false);
        let latest = Latest {
            any: Some(stable.clone()),
            stable: Some(stable.clone()),
        };
        let state = UpdateState::record(dir, latest, 1000).unwrap();
        assert!(!state.is_due(1000 + CHECK_INTERVAL_SECS - 1));
        assert!(state.is_due(1000 + CHECK_INTERVAL_SECS));
        assert!(state.is_due(999), "a clock moved backwards re-checks");
        assert_eq!(state.to_notify("0.1.0"), Some(&stable));
        assert_eq!(state.to_notify("0.2.0"), None);

        let state = UpdateState::update(dir, |s| s.notified_tag = Some("v0.2.0".into())).unwrap();
        assert_eq!(state.to_notify("0.1.0"), None);
        assert_eq!(state.available("0.1.0"), Some(&stable));
        let state = UpdateState::update(dir, |s| s.enabled = false).unwrap();
        assert!(!state.is_due(u64::MAX));
        assert_eq!(UpdateState::load(dir), state);

        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join(FILE)).unwrap()).unwrap();
        assert_eq!(stored["Enabled"], json!(false));
        assert_eq!(stored["Beta"], json!(false));
        assert_eq!(stored["Latest"]["Tag"], json!("v0.2.0"));
        assert_eq!(stored["LatestStable"]["Tag"], json!("v0.2.0"));
        assert_eq!(stored["NotifiedTag"], json!("v0.2.0"));
    }

    #[test]
    fn channels() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let beta = sample("v0.3.0-beta.1", true);
        let stable = sample("v0.2.0", false);
        let latest = Latest {
            any: Some(beta.clone()),
            stable: Some(stable.clone()),
        };
        let state = UpdateState::record(dir, latest, 1).unwrap();
        assert_eq!(state.available("0.1.0"), Some(&stable));
        assert_eq!(state.available("0.2.0"), None, "stable users skip betas");

        let state = UpdateState::update(dir, |s| s.beta = true).unwrap();
        assert_eq!(state.available("0.2.0"), Some(&beta));
        assert_eq!(state.to_notify("0.1.0"), Some(&beta));
        assert_eq!(UpdateState::load(dir).channel_latest(), Some(&beta));

        // A cache from 0.1.4 and earlier has neither Beta nor LatestStable.
        std::fs::write(
            dir.join(FILE),
            format!(
                r#"{{"Version":1,"Enabled":true,"CheckedAt":5,"Latest":{}}}"#,
                serde_json::to_string(&beta).unwrap()
            ),
        )
        .unwrap();
        let old = UpdateState::load(dir);
        assert_eq!(old.latest, Some(beta));
        assert!(!old.beta && old.latest_stable.is_none());
        assert_eq!(old.available("0.1.0"), None);
    }

    #[test]
    fn untrusted_cache_is_ignored() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE);
        let evil_installer = r#"{"Version":1,"Latest":{"Tag":"v9.0.0","Name":"x","Url":"https://github.com/zyphlux/DeckHand/releases/tag/v9.0.0","Notes":"","Prerelease":false,"PublishedAt":null,"Installer":{"Name":"x_x64-setup.exe","Url":"https://evil.example/x_x64-setup.exe","Size":1,"Sha256":null,"ChecksumUrl":null}}}"#;
        for bad in [
            r#"{"Version":1,"Latest":{"Tag":"v9.0.0","Name":"x","Url":"https://evil.example/","Notes":"","Prerelease":false,"PublishedAt":null}}"#,
            r#"{"Version":1,"LatestStable":{"Tag":"v9.0.0","Name":"x","Url":"https://evil.example/","Notes":"","Prerelease":false,"PublishedAt":null}}"#,
            evil_installer,
            r#"{"Version":2}"#,
            "{",
        ] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(UpdateState::load(temp.path()), UpdateState::default());
        }
        std::fs::write(&file, r#"{"Version":1,"Enabled":false,"Beta":true}"#).unwrap();
        let state = UpdateState::load(temp.path());
        assert!(!state.enabled && state.beta);
    }

    #[test]
    fn release_urls() {
        for ok in [
            "https://github.com/zyphlux/DeckHand/releases/tag/v0.1.0",
            "https://github.com/zyphlux/DeckHand/releases/tag/v0.2.0-beta.1",
        ] {
            assert!(trusted_release_url(ok), "{ok}");
        }
        for bad in [
            "https://github.com/zyphlux/DeckHand/releases",
            "https://github.com/zyphlux/DeckHand/releasesx/tag/v1",
            "https://github.com/zyphlux/DeckHand/releases/tag/v1?x=1",
            "https://github.com/zyphlux/DeckHand/releases/tag/../../evil",
            "http://github.com/zyphlux/DeckHand/releases/tag/v1",
            "https://github.com.evil/zyphlux/DeckHand/releases/tag/v1",
        ] {
            assert!(!trusted_release_url(bad), "{bad}");
        }
        assert!(trusted_download_url(&format!(
            "{DL}v0.1.4/DeckHand_0.1.4_x64-setup.exe"
        )));
        for bad in [
            format!("{DL}DeckHand_0.1.4_x64-setup.exe"),
            format!("{DL}v0.1.4/sub/DeckHand.exe"),
            format!("{DL}v0.1.4/../x.exe"),
            format!("{DL}/x.exe"),
            format!("{DL}v0.1.4/.hidden"),
            "https://github.com/other/DeckHand/releases/download/v1/x.exe".to_owned(),
        ] {
            assert!(!trusted_download_url(&bad), "{bad}");
        }
    }
}
