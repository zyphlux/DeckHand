use deckhand_core::{
    Error::{Device, Invalid},
    Result,
    model::SavedAction,
    workflow::{parse_shortcut, validate_action},
};
use std::{path::Path, thread, time::Duration};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        Globalization::{CSTR_EQUAL, CompareStringOrdinal},
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
            Threading::*,
        },
        UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::{BOOL, HSTRING, PWSTR},
};

fn inputs(text: &str) -> Result<Vec<INPUT>> {
    let keys = parse_shortcut(text)?;
    Ok(keys
        .iter()
        .chain(keys.iter().rev())
        .enumerate()
        .map(|(i, &key)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(key),
                    dwFlags: if i < keys.len() {
                        Default::default()
                    } else {
                        KEYEVENTF_KEYUP
                    },
                    ..Default::default()
                },
            },
        })
        .collect())
}

fn matches_target(window: HWND, target: &str) -> bool {
    let mut pid = 0;
    let mut path = vec![0u16; 32768];
    let mut len = path.len() as u32;
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut pid));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        result.is_ok()
            && CompareStringOrdinal(&path[..len as usize], &HSTRING::from(target), true)
                == CSTR_EQUAL
    }
}

struct Search<'a> {
    target: &'a str,
    found: Option<HWND>,
}
unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> BOOL {
    // EnumWindows invokes callbacks synchronously while Search is borrowed.
    unsafe {
        let search = &mut *(data.0 as *mut Search<'_>);
        if IsWindowVisible(window).as_bool()
            && GetWindow(window, GW_OWNER).is_err()
            && matches_target(window, search.target)
        {
            search.found = Some(window);
            return false.into();
        }
    }
    true.into()
}

fn launch(target: &str) -> Result<()> {
    let web = target.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
    });
    if !web && !deckhand_core::workflow::picker_target(target) && !Path::new(target).exists() {
        return Err(Invalid("快捷操作目标不存在"));
    }
    open(target)
}
pub(crate) fn open(target: &str) -> Result<()> {
    let file = HSTRING::from(target);
    // Shell extensions can require an STA even when the host uses an MTA.
    thread::Builder::new()
        .spawn(move || unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|_| Invalid("快捷操作初始化失败"))?;
            let code = ShellExecuteW(
                None,
                windows_core::w!("open"),
                &file,
                None,
                None,
                SW_SHOWNORMAL,
            )
            .0 as isize;
            CoUninitialize();
            if code <= 32 {
                Err(Device(format!("快捷操作启动失败：{code}")))
            } else {
                Ok(())
            }
        })
        .map_err(|_| Invalid("快捷操作线程启动失败"))?
        .join()
        .map_err(|_| Invalid("快捷操作执行失败"))?
}

pub fn execute(action: &SavedAction) -> Result<()> {
    validate_action(action)?;
    let target = &action.target;
    if target.contains('\0') {
        return Err(Invalid("快捷操作参数无效"));
    }
    let Some(text) = &action.shortcut else {
        return launch(target);
    };
    let events = inputs(text)?;
    let mut search = Search {
        target,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(visit),
            LPARAM(std::ptr::from_mut(&mut search) as isize),
        );
        let window = search
            .found
            .ok_or(Invalid("目标程序尚未运行或没有可用窗口"))?;
        let _ = ShowWindow(window, SW_RESTORE);
        let _ = SetForegroundWindow(window);
        thread::sleep(Duration::from_millis(80));
        if !matches_target(window, target) || GetForegroundWindow() != window {
            return Err(Invalid("FOCUS_DENIED：无法激活目标窗口，未发送快捷键"));
        }
        let size = size_of::<INPUT>() as i32;
        if SendInput(&events, size) as usize != events.len() {
            SendInput(&events[events.len() / 2..], size);
            return Err(Invalid("快捷键发送未确认，目标可能需要更高权限"));
        }
    }
    Ok(())
}

#[test]
fn chord_releases_in_reverse_order() {
    let events = inputs("Ctrl + Shift + F12").expect("valid");
    let keys: Vec<_> = events
        .iter()
        .map(|e| {
            assert_eq!(e.r#type, INPUT_KEYBOARD);
            let k = unsafe { e.Anonymous.ki };
            (k.wVk.0, k.dwFlags.0)
        })
        .collect();
    assert_eq!(
        keys,
        [(17, 0), (16, 0), (123, 0), (123, 2), (16, 2), (17, 2)]
    );
    assert!(inputs("Ctrl+Ctrl+A").is_err());
}
