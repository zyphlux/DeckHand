use crate::{
    push::Hub,
    runtime::log,
    tray_menu::{self, Item, separator},
    wide,
};
use deckhand_core::ui_settings::{UiSettings, effective_language};
use std::{
    env, io,
    os::windows::io::{AsRawHandle, OwnedHandle},
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicPtr, Ordering},
    },
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};

const CLICK: u32 = WM_APP + 1;
const DEVICES_CHANGED: u32 = WM_APP + 2;
const RECREATE: u32 = WM_APP + 3;
// Explorer delivers the tray callback as a sent message, which bypasses the
// queue. The window proc re-posts it here so the loop can act on it.
const CLICK_QUEUED: u32 = WM_APP + 4;
// Posted by the update watcher after a check finds a release to announce.
const UPDATE_FOUND: u32 = WM_APP + 5;

const ICON: &[u8] = include_bytes!("deckhand.ico");

/// Picks the image in an ICO file that best fits `want` pixels: the smallest
/// one at least that large, else the largest. Returns its raw bytes (PNG or
/// DIB), which is what `CreateIconFromResourceEx` takes.
fn ico_image(ico: &[u8], want: u32) -> Option<&[u8]> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(ico.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(ico.get(at..at + 4)?.try_into().ok()?));
    if u16_at(0)? != 0 || u16_at(2)? != 1 {
        return None;
    }
    let mut best: Option<(u32, usize, usize)> = None;
    for i in 0..u16_at(4)? as usize {
        let entry = 6 + 16 * i;
        // A stored width of 0 means 256.
        let size = match *ico.get(entry)? {
            0 => 256,
            w => w as u32,
        };
        let len = u32_at(entry + 8)? as usize;
        let offset = u32_at(entry + 12)? as usize;
        let better = match best {
            None => true,
            Some((b, ..)) if b < want => size > b,
            Some((b, ..)) => size >= want && size < b,
        };
        if better {
            best = Some((size, offset, len));
        }
    }
    let (_, offset, len) = best?;
    ico.get(offset..offset.checked_add(len)?)
}

#[derive(Debug, PartialEq)]
enum Action {
    Open(&'static str),
    Exit,
}
/// The UI window argument that opens Settings at the update section.
const UPDATE_WINDOW: &str = "update";
// Stable command ids; 1-3 predate the larger menu.
const ID_MAIN: u32 = 1;
const ID_DEVICES: u32 = 2;
const ID_EXIT: u32 = 3;
const ID_PANEL: u32 = 4;
const ID_AUTOMATE: u32 = 5;
const ID_SETTINGS: u32 = 6;
const ID_UPDATE: u32 = 7;
fn action(id: u32) -> Option<Action> {
    match id {
        ID_MAIN => Some(Action::Open("main")),
        ID_DEVICES => Some(Action::Open("studio")),
        ID_EXIT => Some(Action::Exit),
        ID_PANEL => Some(Action::Open("flyout")),
        ID_AUTOMATE => Some(Action::Open("automate")),
        ID_SETTINGS => Some(Action::Open("settings")),
        ID_UPDATE => Some(Action::Open(UPDATE_WINDOW)),
        _ => None,
    }
}
fn resolve(host: &Path, fallback: Option<PathBuf>) -> Option<PathBuf> {
    let sibling = host.with_file_name("deckhand-app.exe");
    if sibling.is_file() {
        Some(sibling)
    } else {
        fallback
            .filter(|p| p.is_file())
            .and_then(|p| p.canonicalize().ok())
    }
}
fn launch(dir: &Path, window: &str) {
    let app = env::current_exe()
        .ok()
        .and_then(|host| resolve(&host, env::var_os("DECKHAND_APP_EXE").map(Into::into)));
    if let Some(app) = app {
        if let Err(e) = Command::new(app).args(["--window", window]).spawn() {
            let _ = log(dir, &format!("启动界面失败：{e}"));
        }
    } else {
        let _ = log(dir, "找不到 deckhand-app.exe");
    }
}
struct Labels {
    flyout: &'static str,
    panel: &'static str,
    devices: &'static str,
    automate: &'static str,
    settings: &'static str,
    update: &'static str,
    quit: &'static str,
    tip: &'static str,
    update_title: &'static str,
    update_body: &'static str,
}

fn labels(dir: &Path, system: &str) -> Labels {
    match effective_language(&UiSettings::load(dir), system) {
        "zh-CN" => Labels {
            flyout: "快捷面板",
            panel: "打开 DeckHand",
            devices: "设备",
            automate: "自动化",
            settings: "设置",
            update: "更新到 {tag}",
            quit: "退出 DeckHand",
            tip: "DeckHand 快捷面板",
            update_title: "DeckHand 有新版本",
            update_body: "{tag} 已发布，点击查看更新内容。",
        },
        _ => Labels {
            flyout: "Quick panel",
            panel: "Open DeckHand",
            devices: "Devices",
            automate: "Automate",
            settings: "Settings",
            update: "Update to {tag}",
            quit: "Quit DeckHand",
            tip: "DeckHand Quick Panel",
            update_title: "DeckHand update available",
            update_body: "{tag} is out. Click to see what's new.",
        },
    }
}

fn refresh_tip(icon: &mut NOTIFYICONDATAW, dir: &Path) -> Labels {
    let labels = labels(dir, &deckhand_win::user_ui_language());
    let tip = wide(labels.tip);
    icon.szTip[..tip.len()].copy_from_slice(&tip);
    labels
}

fn copy_wide(target: &mut [u16], text: &str) {
    let text: Vec<u16> = text.encode_utf16().take(target.len() - 1).collect();
    target[..text.len()].copy_from_slice(&text);
    target[text.len()] = 0;
}

/// Shows a one-time balloon for a newer release, then remembers its tag.
fn announce_update(icon: &mut NOTIFYICONDATAW, dir: &Path) {
    let state = deckhand_core::update::UpdateState::load(dir);
    let Some(release) = state.to_notify(crate::update::CURRENT) else {
        return;
    };
    let tag = release.tag.clone();
    let labels = refresh_tip(icon, dir);
    copy_wide(&mut icon.szInfoTitle, labels.update_title);
    copy_wide(&mut icon.szInfo, &labels.update_body.replace("{tag}", &tag));
    icon.dwInfoFlags = NIIF_INFO;
    icon.uFlags |= NIF_INFO;
    let shown = unsafe { Shell_NotifyIconW(NIM_MODIFY, icon) } != 0;
    // Later tooltip refreshes must not replay the balloon.
    icon.uFlags &= !NIF_INFO;
    if shown
        && let Err(e) =
            deckhand_core::update::UpdateState::update(dir, |s| s.notified_tag = Some(tag))
    {
        let _ = log(dir, &format!("无法保存更新提醒状态：{e}"));
    }
}

/// Menu rows, grouped as: open, go to a view, pending update, quit.
fn menu_items(labels: &Labels, update_tag: Option<&str>) -> Vec<Item> {
    let item = |id, label: &str, glyph| Item {
        id,
        label: label.into(),
        glyph,
    };
    // Segoe Fluent Icons code points.
    let mut items = vec![
        item(ID_PANEL, labels.flyout, '\u{E9E9}'),
        item(ID_MAIN, labels.panel, '\u{E8A7}'),
        separator(),
        item(ID_DEVICES, labels.devices, '\u{E772}'),
        item(ID_AUTOMATE, labels.automate, '\u{E945}'),
        item(ID_SETTINGS, labels.settings, '\u{E713}'),
    ];
    if let Some(tag) = update_tag {
        items.push(separator());
        items.push(item(
            ID_UPDATE,
            &labels.update.replace("{tag}", tag),
            '\u{E896}',
        ));
    }
    items.push(separator());
    items.push(item(ID_EXIT, labels.quit, '\u{E7E8}'));
    items
}

fn menu(hwnd: HWND, dir: &Path, labels: Labels) -> Option<Action> {
    let state = deckhand_core::update::UpdateState::load(dir);
    let update_tag = state
        .available(crate::update::CURRENT)
        .map(|r| r.tag.as_str());
    let items = menu_items(&labels, update_tag);
    // Bold default = what a left click does.
    action(tray_menu::show(
        hwnd,
        &items,
        ID_PANEL,
        tray_menu::is_dark(dir),
    ))
}

// Message-only windows miss broadcasts. A hidden top-level peer forwards them
// into the same queue, including synchronous sends during the menu's modal loop.
thread_local! {static TASKBAR:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == CLICK {
            PostMessageW(hwnd, CLICK_QUEUED, w, l);
            return 0;
        }
        // AC/DC transitions need a refresh even when the overlay stays the same.
        if msg == WM_POWERBROADCAST && w == PBT_APMPOWERSTATUSCHANGE as usize {
            PostMessageW(hwnd, DEVICES_CHANGED, 0, 0);
            return 1;
        }
        if msg == WM_DISPLAYCHANGE || (msg != 0 && TASKBAR.get() == msg) {
            PostMessageW(
                hwnd,
                if msg == WM_DISPLAYCHANGE {
                    DEVICES_CHANGED
                } else {
                    RECREATE
                },
                0,
                0,
            );
            return 0;
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}
// TrackPopupMenu has its own message pump and cannot wait on the pipe stop event.
#[derive(Default)]
pub struct MenuOwner(AtomicPtr<std::ffi::c_void>);
impl MenuOwner {
    pub fn cancel(&self) {
        let owner = self.0.load(Ordering::Acquire);
        if !owner.is_null() {
            unsafe {
                PostMessageW(owner, WM_CANCELMODE, 0, 0);
            }
        }
    }
}

pub fn run(
    stop: &OwnedHandle,
    hub: Arc<Hub>,
    dir: &Path,
    enabled: bool,
    owner: &MenuOwner,
) -> io::Result<()> {
    // Before any window exists: awareness is fixed per window at creation.
    tray_menu::use_per_monitor_dpi();
    unsafe {
        let name = wide("DeckHand.Host.Events");
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        TASKBAR.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        let create = |parent| {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                name.as_ptr(),
                null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                parent,
                null_mut(),
                instance,
                null(),
            )
        };
        let receiver = create(null_mut());
        let hwnd = create(HWND_MESSAGE);
        if receiver.is_null() || hwnd.is_null() {
            return Err(io::Error::last_os_error());
        }
        owner.0.store(receiver, Ordering::Release);
        if enabled {
            crate::update::watch(stop, dir, hwnd as isize, UPDATE_FOUND);
        }
        let mut icon = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: CLICK,
            ..Default::default()
        };
        if enabled {
            refresh_tip(&mut icon, dir);
            // The ICO holds several sizes; the tray wants the small-icon size
            // for the current DPI, and a pixel-drawn image beats a scaled one.
            let want = GetSystemMetrics(SM_CXSMICON).max(16) as u32;
            if let Some(data) = ico_image(ICON, want) {
                icon.hIcon = CreateIconFromResourceEx(
                    data.as_ptr(),
                    data.len() as u32,
                    1,
                    0x30000,
                    want as i32,
                    want as i32,
                    LR_DEFAULTCOLOR,
                );
            }
            if icon.hIcon.is_null() || Shell_NotifyIconW(NIM_ADD, &icon) == 0 {
                let _ = log(dir, "无法添加托盘图标");
            }
        }
        let handle = stop.as_raw_handle();
        while MsgWaitForMultipleObjects(1, &handle, 0, INFINITE, QS_ALLINPUT) == WAIT_OBJECT_0 + 1 {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                match msg.message {
                    DEVICES_CHANGED => hub.changed(),
                    UPDATE_FOUND if enabled => announce_update(&mut icon, dir),
                    RECREATE if enabled => {
                        refresh_tip(&mut icon, dir);
                        Shell_NotifyIconW(NIM_ADD, &icon);
                    }
                    CLICK | CLICK_QUEUED if enabled && msg.hwnd == hwnd => {
                        let choice = match msg.lParam as u32 {
                            WM_LBUTTONUP => Some(Action::Open("flyout")),
                            NIN_BALLOONUSERCLICK => Some(Action::Open(UPDATE_WINDOW)),
                            WM_RBUTTONUP if WaitForSingleObject(handle, 0) == WAIT_TIMEOUT => {
                                let labels = refresh_tip(&mut icon, dir);
                                Shell_NotifyIconW(NIM_MODIFY, &icon);
                                menu(receiver, dir, labels)
                            }
                            _ => None,
                        };
                        match choice {
                            Some(Action::Open(window)) => launch(dir, window),
                            Some(Action::Exit) => {
                                SetEvent(handle);
                            }
                            None => {}
                        }
                    }
                    _ => {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
        }
        if enabled {
            Shell_NotifyIconW(NIM_DELETE, &icon);
            DestroyIcon(icon.hIcon);
        }
        owner.0.store(null_mut(), Ordering::Release);
        DestroyWindow(hwnd);
        DestroyWindow(receiver);
        UnregisterClassW(name.as_ptr(), instance);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_reloads_language_and_tooltip() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let zh = labels(dir, "zh-HK");
        assert_eq!(
            zh.update_body.replace("{tag}", "v0.2.0"),
            "v0.2.0 已发布，点击查看更新内容。"
        );
        assert_eq!(
            (zh.panel, zh.devices, zh.quit, zh.tip),
            (
                "打开 DeckHand",
                "设备",
                "退出 DeckHand",
                "DeckHand 快捷面板"
            )
        );
        UiSettings {
            language: Some("en".into()),
            ..Default::default()
        }
        .save(dir)
        .unwrap();
        let en = labels(dir, "zh-HK");
        assert_eq!(
            (en.panel, en.devices, en.quit, en.tip),
            (
                "Open DeckHand",
                "Devices",
                "Quit DeckHand",
                "DeckHand Quick Panel"
            )
        );
    }
    #[test]
    fn ico_picks_the_smallest_image_that_fits() {
        let png = |data: &[u8]| data.starts_with(b"\x89PNG");
        for want in [16, 20, 24, 32, 40, 48] {
            let image = ico_image(ICON, want).unwrap();
            assert!(png(image), "{want}px entry is not a PNG");
            let width = u32::from_be_bytes(image[16..20].try_into().unwrap());
            assert_eq!(width, want);
        }
        let big = ico_image(ICON, 512).unwrap();
        assert_eq!(u32::from_be_bytes(big[16..20].try_into().unwrap()), 256);
        let between = ico_image(ICON, 28).unwrap();
        assert_eq!(u32::from_be_bytes(between[16..20].try_into().unwrap()), 32);
        assert_eq!(ico_image(&ICON[..10], 16), None);
        assert_eq!(ico_image(b"not an icon at all", 16), None);
    }

    #[test]
    fn wide_copy_truncates_and_terminates() {
        let mut buf = [1u16; 4];
        copy_wide(&mut buf, "abcdef");
        assert_eq!(buf, [b'a' as u16, b'b' as u16, b'c' as u16, 0]);
        copy_wide(&mut buf, "");
        assert_eq!(buf[0], 0);
    }

    #[test]
    fn menu_actions() {
        assert_eq!(action(0), None);
        assert_eq!(action(1), Some(Action::Open("main")));
        assert_eq!(action(2), Some(Action::Open("studio")));
        assert_eq!(action(3), Some(Action::Exit));
        assert_eq!(action(4), Some(Action::Open("flyout")));
        assert_eq!(action(5), Some(Action::Open("automate")));
        assert_eq!(action(6), Some(Action::Open("settings")));
        assert_eq!(action(7), Some(Action::Open(UPDATE_WINDOW)));
        assert_eq!(action(8), None);
    }

    #[test]
    fn menu_layout() {
        let temp = tempfile::tempdir().unwrap();
        let zh = labels(temp.path(), "zh-CN");
        let rows = |tag| {
            menu_items(&zh, tag)
                .into_iter()
                .map(|i| (i.id, i.label))
                .collect::<Vec<_>>()
        };
        let base = [
            (4, "快捷面板"),
            (1, "打开 DeckHand"),
            (0, ""),
            (2, "设备"),
            (5, "自动化"),
            (6, "设置"),
        ];
        let owned = |rows: &[(u32, &str)]| {
            rows.iter()
                .map(|(id, l)| (*id, l.to_string()))
                .collect::<Vec<_>>()
        };
        let mut plain = owned(&base);
        plain.extend(owned(&[(0, ""), (3, "退出 DeckHand")]));
        assert_eq!(rows(None), plain);
        let mut update = owned(&base);
        update.extend(owned(&[
            (0, ""),
            (7, "更新到 v0.2.0"),
            (0, ""),
            (3, "退出 DeckHand"),
        ]));
        assert_eq!(rows(Some("v0.2.0")), update);
        assert!(
            menu_items(&zh, None)
                .iter()
                .all(|i| i.id == 0 || i.glyph > '\u{E000}')
        );
    }
    #[test]
    fn app_path() {
        let temp = tempfile::tempdir().unwrap();
        let host = temp.path().join("host.exe");
        let other = temp.path().join("custom.exe");
        let app = temp.path().join("deckhand-app.exe");
        assert_eq!(resolve(&host, Some(other.clone())), None);
        std::fs::write(&other, []).unwrap();
        assert_eq!(
            resolve(&host, Some(other.clone())),
            Some(other.canonicalize().unwrap())
        );
        std::fs::write(&app, []).unwrap();
        assert_eq!(resolve(&host, Some(other)), Some(app));
    }
}
