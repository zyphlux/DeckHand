//! Settings-page commands for GitHub releases. The host's tray runs the scheduled
//! checks; these read its cache, run a manual check, switch the channel and install.
use crate::data_dir;
use deckhand_core::update::{self, Release, UpdateState};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter};

/// Settings listens to this while a download runs.
const PROGRESS_EVENT: &str = "deckhand://update-progress";
// Enough to animate a bar without flooding the webview.
const PROGRESS_EVERY: Duration = Duration::from_millis(100);

/// One install at a time, even if the page is clicked twice or reloaded.
static INSTALLING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateView {
    current: String,
    enabled: bool,
    beta: bool,
    /// Unix milliseconds, ready for `new Date()`.
    checked_at: Option<u64>,
    latest: Option<Release>,
    available: bool,
}

fn view(state: &UpdateState, current: &str) -> UpdateView {
    UpdateView {
        current: current.to_owned(),
        enabled: state.enabled,
        beta: state.beta,
        checked_at: state.checked_at.map(|s| s.saturating_mul(1000)),
        available: state.available(current).is_some(),
        latest: state.channel_latest().cloned(),
    }
}

fn current(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Once Settings has shown a release, the tray has nothing left to announce.
fn seen(dir: &std::path::Path, state: UpdateState, current: &str) -> UpdateState {
    match state.to_notify(current).map(|r| r.tag.clone()) {
        Some(tag) => UpdateState::update(dir, |s| s.notified_tag = Some(tag)).unwrap_or(state),
        None => state,
    }
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|_| "后台任务失败".to_owned())?
}

#[tauri::command]
pub async fn update_status(app: AppHandle) -> Result<UpdateView, String> {
    let current = current(&app);
    blocking(move || {
        let dir = data_dir().map_err(|e| e.to_string())?;
        Ok(view(
            &seen(&dir, UpdateState::load(&dir), &current),
            &current,
        ))
    })
    .await
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateView, String> {
    let current = current(&app);
    blocking(move || {
        let latest = deckhand_win::update::fetch_latest()?;
        let dir = data_dir().map_err(|e| e.to_string())?;
        let state = UpdateState::record(&dir, latest, update::now_secs())
            .map_err(|_| "无法保存更新检查结果".to_owned())?;
        Ok(view(&seen(&dir, state, &current), &current))
    })
    .await
}

#[tauri::command]
pub async fn update_set_enabled(app: AppHandle, enabled: bool) -> Result<UpdateView, String> {
    let current = current(&app);
    blocking(move || {
        let dir = data_dir().map_err(|e| e.to_string())?;
        let state = UpdateState::update(&dir, |s| s.enabled = enabled)
            .map_err(|_| "无法保存更新设置".to_owned())?;
        Ok(view(&state, &current))
    })
    .await
}

#[tauri::command]
pub async fn update_set_beta(app: AppHandle, beta: bool) -> Result<UpdateView, String> {
    let current = current(&app);
    blocking(move || {
        let dir = data_dir().map_err(|e| e.to_string())?;
        let state = UpdateState::update(&dir, |s| s.beta = beta)
            .map_err(|_| "无法保存更新设置".to_owned())?;
        Ok(view(&seen(&dir, state, &current), &current))
    })
    .await
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
struct Progress {
    received: u64,
    total: u64,
}

struct Installing;

impl Installing {
    fn claim() -> Result<Self, String> {
        INSTALLING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Self)
            .map_err(|_| "正在更新中".to_owned())
    }
}

impl Drop for Installing {
    fn drop(&mut self) {
        INSTALLING.store(false, Ordering::Release);
    }
}

/// Downloads the cached release's installer, verifies it and hands over to it.
/// The installer closes this app, upgrades in place and opens it again, so on
/// success the app exits shortly after this returns.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    let current = current(&app);
    let emitter = app.clone();
    blocking(move || {
        let _guard = Installing::claim()?;
        let dir = data_dir().map_err(|e| e.to_string())?;
        let state = UpdateState::load(&dir);
        let release = state
            .available(&current)
            .ok_or_else(|| "已是最新版本".to_owned())?;
        let installer = release
            .installer
            .as_ref()
            .ok_or_else(|| "这个版本不支持自动更新，请前往发布页下载".to_owned())?;
        let mut last = None::<Instant>;
        let path = deckhand_win::update::download_installer(&dir, installer, |received, total| {
            let due = received == total || last.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY);
            if due {
                last = Some(Instant::now());
                let _ = emitter.emit(PROGRESS_EVENT, Progress { received, total });
            }
        })?;
        deckhand_win::update::run_installer(&dir, &path)
    })
    .await?;
    // Let the command's reply reach the page, then step aside for the installer.
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        handle.exit(0);
    });
    Ok(())
}

/// Opens the cached release, never a URL from the webview.
#[tauri::command]
pub async fn update_open() -> Result<(), String> {
    blocking(|| {
        let dir = data_dir().map_err(|e| e.to_string())?;
        let url = UpdateState::load(&dir)
            .channel_latest()
            .map(|r| r.url.clone())
            .unwrap_or_else(|| update::RELEASES_PAGE.to_owned());
        deckhand_win::update::open_release_page(&url)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_payload() {
        let state = UpdateState {
            checked_at: Some(1_766_000_000),
            latest: Some(Release {
                tag: "v0.2.0".into(),
                name: "DeckHand v0.2.0".into(),
                url: "https://github.com/zyphlux/DeckHand/releases/tag/v0.2.0".into(),
                notes: "n".into(),
                prerelease: true,
                published_at: None,
                installer: None,
            }),
            beta: true,
            ..Default::default()
        };
        let value = serde_json::to_value(view(&state, "0.1.0")).unwrap();
        assert_eq!(value["Current"], "0.1.0");
        assert_eq!(value["Enabled"], true);
        assert_eq!(value["Beta"], true);
        assert_eq!(value["CheckedAt"], 1_766_000_000_000u64);
        assert_eq!(value["Available"], true);
        assert_eq!(value["Latest"]["Tag"], "v0.2.0");
        assert_eq!(
            serde_json::to_value(view(&state, "0.2.0")).unwrap()["Available"],
            false
        );
        let stable_only = UpdateState {
            beta: false,
            ..state.clone()
        };
        let value = serde_json::to_value(view(&stable_only, "0.1.0")).unwrap();
        assert_eq!(
            value["Available"], false,
            "a beta is hidden from the stable channel"
        );
        assert_eq!(value["Latest"], serde_json::Value::Null);
        let empty = serde_json::to_value(view(&UpdateState::default(), "0.1.0")).unwrap();
        assert_eq!(empty["Latest"], serde_json::Value::Null);
        assert_eq!(empty["Available"], false);
    }

    #[test]
    fn seen_marks_once() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let latest = Release {
            tag: "v0.2.0".into(),
            name: String::new(),
            url: "https://github.com/zyphlux/DeckHand/releases/tag/v0.2.0".into(),
            notes: String::new(),
            prerelease: false,
            published_at: None,
            installer: None,
        };
        let latest = update::Latest {
            any: Some(latest.clone()),
            stable: Some(latest),
        };
        let state = UpdateState::record(dir, latest, 1).unwrap();
        let state = seen(dir, state, "0.1.0");
        assert_eq!(state.notified_tag.as_deref(), Some("v0.2.0"));
        assert_eq!(
            UpdateState::load(dir).notified_tag.as_deref(),
            Some("v0.2.0")
        );
    }
}
