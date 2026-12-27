//! Background update check for the tray. The host runs all session long, so it is
//! the one place that can tell the user about a release while no window is open.
use crate::runtime::log;
use deckhand_core::update::{UpdateState, now_secs};
use std::{
    os::windows::io::{AsRawHandle, OwnedHandle},
    path::Path,
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::WAIT_TIMEOUT, System::Threading::WaitForSingleObject,
    UI::WindowsAndMessaging::PostMessageW,
};

/// The installed version. A test keeps it equal to the installer's version.
pub(crate) const CURRENT: &str = env!("CARGO_PKG_VERSION");
// Wait past login, when the network and the rest of the session are still settling.
const FIRST_CHECK: Duration = Duration::from_secs(90);
// The cache decides when a request is due; this only bounds how late that is noticed.
const TICK: Duration = Duration::from_secs(60 * 60);

/// Runs on its own thread so a slow network never stalls the tray. `hwnd` receives
/// `message` whenever a release is waiting to be announced.
pub(crate) fn watch(stop: &OwnedHandle, dir: &Path, hwnd: isize, message: u32) {
    let Ok(stop) = stop.try_clone() else {
        return;
    };
    let owned = dir.to_owned();
    let spawned = thread::Builder::new()
        .name("update-check".into())
        .spawn(move || {
            let dir = owned;
            let mut wait = FIRST_CHECK;
            let mut failing = false;
            loop {
                let ms = wait.as_millis() as u32;
                if unsafe { WaitForSingleObject(stop.as_raw_handle(), ms) } != WAIT_TIMEOUT {
                    return;
                }
                wait = TICK;
                if UpdateState::load(&dir).is_due(now_secs()) {
                    match deckhand_win::update::fetch_latest() {
                        Ok(latest) => {
                            failing = false;
                            if let Err(e) = UpdateState::record(&dir, latest, now_secs()) {
                                let _ = log(&dir, &format!("无法保存更新检查结果：{e}"));
                            }
                        }
                        // Offline machines retry every tick; one log line per outage is enough.
                        Err(e) if !failing => {
                            failing = true;
                            let _ = log(&dir, &format!("检查更新失败：{e}"));
                        }
                        Err(_) => {}
                    }
                }
                if UpdateState::load(&dir).to_notify(CURRENT).is_some() {
                    unsafe {
                        PostMessageW(hwnd as _, message, 0, 0);
                    }
                }
            }
        });
    if let Err(e) = spawned {
        let _ = log(dir, &format!("无法启动更新检查：{e}"));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_version_matches_the_installer() {
        let conf = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../app/src-tauri/tauri.conf.json"
        ))
        .unwrap();
        let conf: serde_json::Value = serde_json::from_str(&conf).unwrap();
        assert_eq!(
            conf["version"].as_str(),
            Some(super::CURRENT),
            "raise [workspace.package] version in rust/Cargo.toml with tauri.conf.json"
        );
    }
}
