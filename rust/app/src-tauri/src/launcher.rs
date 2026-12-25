//! Launcher helpers for the launch-tile editor: installed apps, icons and file pickers.
//!
//! All of this is read-only discovery inside the UI process. Starting a target still goes
//! through the host's `launch.run`, which re-validates it.
use base64::{Engine, engine::general_purpose::STANDARD};
use deckhand_win::apps::{self, InstalledApp, Pick, SystemTool};
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

/// Enumerating All apps takes a few hundred ms, so keep it until the user asks to refresh.
static APPS: Mutex<Option<Vec<InstalledApp>>> = Mutex::new(None);
static ICONS: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
const ICON_CACHE_LIMIT: usize = 1024;

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|_| "后台任务失败".to_owned())?
}

#[tauri::command]
pub async fn apps_list(refresh: bool) -> Result<Vec<InstalledApp>, String> {
    blocking(move || {
        if !refresh
            && let Some(apps) = APPS.lock().map_err(|_| "应用列表不可用")?.clone()
        {
            return Ok(apps);
        }
        let apps = apps::list().map_err(|e| e.to_string())?;
        *APPS.lock().map_err(|_| "应用列表不可用")? = Some(apps.clone());
        Ok(apps)
    })
    .await
}

#[tauri::command]
pub async fn system_tools() -> Result<Vec<SystemTool>, String> {
    blocking(|| Ok(apps::system_tools())).await
}

/// A PNG data URL of the target's shell icon, or None when it has no usable icon.
#[tauri::command]
pub async fn app_icon(target: String) -> Result<Option<String>, String> {
    if target.len() > 4096 {
        return Ok(None);
    }
    blocking(move || {
        let cache = ICONS.get_or_init(Default::default);
        if let Some(hit) = cache.lock().map_err(|_| "图标缓存不可用")?.get(&target) {
            return Ok(hit.clone());
        }
        let icon = apps::icon_png(&target, 64)
            .ok()
            .map(|png| format!("data:image/png;base64,{}", STANDARD.encode(png)));
        let mut map = cache.lock().map_err(|_| "图标缓存不可用")?;
        if map.len() >= ICON_CACHE_LIMIT {
            map.clear();
        }
        map.insert(target, icon.clone());
        Ok(icon)
    })
    .await
}

/// Open the system file or folder picker, owned by the calling window.
#[tauri::command]
pub async fn pick_launch_target(
    window: tauri::WebviewWindow,
    folder: bool,
    title: String,
) -> Result<Option<String>, String> {
    let title: String = title.chars().take(80).filter(|c| !c.is_control()).collect();
    let owner = window.hwnd().ok().map(|h| h.0 as isize);
    let kind = if folder { Pick::Folder } else { Pick::File };
    blocking(move || apps::pick(kind, owner, &title).map_err(|e| e.to_string())).await
}
