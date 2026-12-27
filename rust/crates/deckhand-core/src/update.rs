//! Update check against GitHub releases: version ordering, release parsing and the
//! shared `update-check.json` cache. Networking lives in `deckhand-win::update`.
//!
//! Only the host's tray and the settings page read this. Nothing here downloads or
//! runs an installer; the user opens the release page themselves.
use crate::{Result, settings};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, path::Path};

const FILE: &str = "update-check.json";
pub const API_HOST: &str = "api.github.com";
pub const API_PATH: &str = "/repos/zyphlux/DeckHand/releases?per_page=20";
/// Release links from the API must point here before anything opens them.
pub const RELEASES_PAGE: &str = "https://github.com/zyphlux/DeckHand/releases";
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub url: String,
    pub notes: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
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
}

/// A link is only trusted when it stays under this repository's release pages.
pub fn trusted_release_url(url: &str) -> bool {
    url.strip_prefix(RELEASES_PAGE).is_some_and(|rest| {
        rest.starts_with('/')
            && rest.len() <= 200
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'-' | b'_' | b'+'))
            && !rest.contains("..")
    })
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
}

/// Picks the highest-versioned published release from a `/releases` response.
/// Pre-releases count: DeckHand currently ships only previews.
pub fn parse_releases(json: &[u8]) -> Result<Option<Release>> {
    let releases: Vec<GitHubRelease> = serde_json::from_slice(json)?;
    let best = releases
        .into_iter()
        .filter(|r| !r.draft && trusted_release_url(&r.html_url))
        .filter_map(|r| Version::parse(&r.tag_name).map(|v| (v, r)))
        .max_by(|(a, _), (b, _)| a.cmp(b));
    Ok(best.map(|(_, r)| {
        let notes = r.body.unwrap_or_default().replace("\r\n", "\n");
        let notes = match notes.char_indices().nth(NOTES_LIMIT) {
            Some((cut, _)) => format!("{}…", &notes[..cut]),
            None => notes,
        };
        Release {
            name: r
                .name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| r.tag_name.clone()),
            tag: r.tag_name,
            url: r.html_url,
            notes,
            prerelease: r.prerelease,
            published_at: r.published_at,
        }
    }))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct UpdateState {
    pub version: u32,
    /// Automatic checks. A manual check from Settings works either way.
    pub enabled: bool,
    /// Unix seconds of the last successful check.
    pub checked_at: Option<u64>,
    pub latest: Option<Release>,
    /// The tag the tray has already announced, so each release notifies once.
    pub notified_tag: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            checked_at: None,
            latest: None,
            notified_tag: None,
        }
    }
}

impl UpdateState {
    pub fn load(dir: &Path) -> Self {
        match settings::load::<Self>(&dir.join(FILE)) {
            Ok(Some(state))
                if state.version == 1
                    && state
                        .latest
                        .as_ref()
                        .is_none_or(|r| trusted_release_url(&r.url)) =>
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

    pub fn available(&self, current: &str) -> Option<&Release> {
        self.latest.as_ref().filter(|r| r.is_newer_than(current))
    }

    /// A release the tray should announce now, at most once per tag.
    pub fn to_notify(&self, current: &str) -> Option<&Release> {
        self.available(current)
            .filter(|r| self.enabled && self.notified_tag.as_deref() != Some(r.tag.as_str()))
    }

    /// Re-reads the file before writing so a concurrent toggle in another process survives.
    pub fn record(dir: &Path, latest: Option<Release>, now: u64) -> Result<Self> {
        let mut state = Self::load(dir);
        state.checked_at = Some(now);
        state.latest = latest;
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

    fn release(tag: &str, url: &str, draft: bool, pre: bool) -> serde_json::Value {
        json!({"tag_name":tag,"name":format!("DeckHand {tag}"),"html_url":url,"body":"notes\r\nline",
               "draft":draft,"prerelease":pre,"published_at":"2026-12-25T10:52:04Z","assets":[]})
    }

    #[test]
    fn picks_highest_published_release() {
        let base = "https://github.com/zyphlux/DeckHand/releases/tag/";
        let body = json!([
            release("v0.1.0", &format!("{base}v0.1.0"), false, true),
            release("v0.3.0", &format!("{base}v0.3.0"), true, false),
            release(
                "v0.2.0-beta.1",
                &format!("{base}v0.2.0-beta.1"),
                false,
                true
            ),
            release("nightly", &format!("{base}nightly"), false, false),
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
        let best = parse_releases(body.to_string().as_bytes())
            .unwrap()
            .unwrap();
        assert_eq!(best.tag, "v0.2.0-beta.1");
        assert_eq!(best.notes, "notes\nline");
        assert!(best.prerelease);
        assert!(best.is_newer_than("0.1.0"));
        assert!(!best.is_newer_than("0.2.0"));
        assert!(parse_releases(b"[]").unwrap().is_none());
        assert!(parse_releases(b"{\"message\":\"rate limited\"}").is_err());
    }

    #[test]
    fn long_notes_are_cut_on_a_char_boundary() {
        let mut r = release(
            "v1.0.0",
            "https://github.com/zyphlux/DeckHand/releases/tag/v1.0.0",
            false,
            false,
        );
        r["body"] = json!("界".repeat(NOTES_LIMIT + 10));
        r["name"] = json!(" ");
        let best = parse_releases(json!([r]).to_string().as_bytes())
            .unwrap()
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
        assert!(state.is_due(1000));

        let latest = Release {
            tag: "v0.2.0".into(),
            name: "DeckHand v0.2.0".into(),
            url: "https://github.com/zyphlux/DeckHand/releases/tag/v0.2.0".into(),
            notes: String::new(),
            prerelease: false,
            published_at: None,
        };
        let state = UpdateState::record(dir, Some(latest.clone()), 1000).unwrap();
        assert!(!state.is_due(1000 + CHECK_INTERVAL_SECS - 1));
        assert!(state.is_due(1000 + CHECK_INTERVAL_SECS));
        assert!(state.is_due(999), "a clock moved backwards re-checks");
        assert_eq!(state.to_notify("0.1.0"), Some(&latest));
        assert_eq!(state.to_notify("0.2.0"), None);

        let state = UpdateState::update(dir, |s| s.notified_tag = Some("v0.2.0".into())).unwrap();
        assert_eq!(state.to_notify("0.1.0"), None);
        assert_eq!(state.available("0.1.0"), Some(&latest));
        let state = UpdateState::update(dir, |s| s.enabled = false).unwrap();
        assert!(!state.is_due(u64::MAX));
        assert_eq!(UpdateState::load(dir), state);

        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join(FILE)).unwrap()).unwrap();
        assert_eq!(stored["Enabled"], json!(false));
        assert_eq!(stored["Latest"]["Tag"], json!("v0.2.0"));
        assert_eq!(stored["NotifiedTag"], json!("v0.2.0"));
    }

    #[test]
    fn untrusted_cache_is_ignored() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE);
        for bad in [
            r#"{"Version":1,"Latest":{"Tag":"v9.0.0","Name":"x","Url":"https://evil.example/","Notes":"","Prerelease":false,"PublishedAt":null}}"#,
            r#"{"Version":2}"#,
            "{",
        ] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(UpdateState::load(temp.path()), UpdateState::default());
        }
        std::fs::write(&file, r#"{"Version":1,"Enabled":false}"#).unwrap();
        assert!(!UpdateState::load(temp.path()).enabled);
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
    }
}
