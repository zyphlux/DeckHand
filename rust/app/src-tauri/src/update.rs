//! Settings-page commands for the GitHub release check. The host's tray runs the
//! scheduled checks; these read its cache, run a manual check and open the page.
use crate::data_dir;
use deckhand_core::update::{self, Release, UpdateState};
use tauri::AppHandle;

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateView {
    current: String,
    enabled: bool,
    /// Unix milliseconds, ready for `new Date()`.
    checked_at: Option<u64>,
    latest: Option<Release>,
    available: bool,
}

fn view(state: &UpdateState, current: &str) -> UpdateView {
    UpdateView {
        current: current.to_owned(),
        enabled: state.enabled,
        checked_at: state.checked_at.map(|s| s.saturating_mul(1000)),
        available: state.available(current).is_some(),
        latest: state.latest.clone(),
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

/// Opens the cached release, never a URL from the webview.
#[tauri::command]
pub async fn update_open() -> Result<(), String> {
    blocking(|| {
        let dir = data_dir().map_err(|e| e.to_string())?;
        let url = UpdateState::load(&dir)
            .latest
            .map(|r| r.url)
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
            }),
            ..Default::default()
        };
        let value = serde_json::to_value(view(&state, "0.1.0")).unwrap();
        assert_eq!(value["Current"], "0.1.0");
        assert_eq!(value["Enabled"], true);
        assert_eq!(value["CheckedAt"], 1_766_000_000_000u64);
        assert_eq!(value["Available"], true);
        assert_eq!(value["Latest"]["Tag"], "v0.2.0");
        assert_eq!(
            serde_json::to_value(view(&state, "0.2.0")).unwrap()["Available"],
            false
        );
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
        };
        let state = UpdateState::record(dir, Some(latest), 1).unwrap();
        let state = seen(dir, state, "0.1.0");
        assert_eq!(state.notified_tag.as_deref(), Some("v0.2.0"));
        assert_eq!(
            UpdateState::load(dir).notified_tag.as_deref(),
            Some("v0.2.0")
        );
    }
}
