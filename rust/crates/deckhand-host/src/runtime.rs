use crate::{current_sid, endpoint, owned, pipe, wide};
use deckhand_core::{
    command::{CommandService, DeviceAdapter},
    model::{Command, Reply, SavedAction},
    settings::migrate_legacy_data,
    sim::SimulatedAdapter,
    workflow::WorkflowAdapter,
};
use deckhand_win::{adapter::WindowsAdapter, comms_sync::CommunicationSync, shortcuts};
use std::{
    env, fs,
    io::{self, Write},
    os::windows::io::AsRawHandle,
    path::{Path, PathBuf},
    ptr::null,
};
use windows_sys::Win32::{Foundation::*, System::Threading::*};

pub(crate) fn log(dir: &Path, line: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let file = dir.join("host.log");
    if file.metadata().is_ok_and(|m| m.len() > 1024 * 1024) {
        fs::rename(&file, dir.join("host.log.1"))?;
    }
    let mut out = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    let t = time::OffsetDateTime::now_utc();
    writeln!(
        out,
        "{}T{:02}:{:02}:{:02}.{:07}+00:00 {line}",
        t.date(),
        t.hour(),
        t.minute(),
        t.second(),
        t.nanosecond() / 100
    )
}

fn dispatch(service: &CommandService<impl DeviceAdapter>, c: Command) -> (Reply, bool) {
    if c.version == 1 && matches!(c.r#type.as_str(), "host.ping" | "host.stop") {
        let stop = c.r#type == "host.stop";
        return (
            Reply {
                id: c.id,
                success: true,
                code: "OK".into(),
                message: if stop {
                    "主机正在退出"
                } else {
                    "主机在线"
                }
                .into(),
                state: None,
                value: None,
                metrics: None,
            },
            stop,
        );
    }
    (service.handle(&c), false)
}

fn run_with_adapter(
    name: &str,
    sid: &str,
    dir: PathBuf,
    hub: std::sync::Arc<crate::push::Hub>,
    adapter: impl DeviceAdapter,
    simulate: bool,
    launch: fn(&SavedAction) -> deckhand_core::Result<()>,
) -> io::Result<()> {
    let adapter = WorkflowAdapter::new(adapter, &dir, launch);
    let writes = hub.clone();
    let logs = dir.clone();
    let service = CommandService::new(adapter)
        .with_write_listener(move |state| writes.written(state))
        .with_log(move |line| {
            let _ = log(&logs, line);
        });
    let stop = pipe::event()?;
    let tray = (!simulate && env::var_os("DECKHAND_TEST_INSTANCE").is_none())
        || env::var_os("DECKHAND_TRAY").is_some_and(|v| v == "1");
    let menu = crate::tray::MenuOwner::default();
    let audio = std::sync::OnceLock::new();
    let first_snapshot = std::sync::Once::new();
    std::thread::scope(|scope| {
        if !simulate || tray {
            let events = hub.clone();
            scope.spawn(|| {
                if let Err(e) = crate::tray::run(&stop, events, &dir, tray, &menu) {
                    let _ = log(&dir, &format!("窗口初始化失败：{e}"));
                }
            });
        }
        let result = pipe::serve(
            name,
            sid,
            &stop,
            hub.clone(),
            |c| {
                // Register before reading the initial snapshot so no changes are lost.
                // Communication sync owns its independent startup watcher.
                if !simulate && c.version == 1 && c.r#type == "state.subscribe" {
                    audio.get_or_init(|| {
                        let events = hub.clone();
                        deckhand_win::audio::watch_with_volume(move |_| events.changed())
                            .map_err(|e| {
                                let _ = log(&dir, &e.to_string());
                            })
                            .ok()
                    });
                }
                let result = dispatch(&service, c);
                if !simulate && result.0.state.is_some() {
                    // First enumeration faults in COM/WinRT activation and device
                    // discovery code. Release cold pages once, never on a timer.
                    first_snapshot.call_once(|| unsafe {
                        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
                    });
                }
                result
            },
            || service.observe(),
        );
        unsafe {
            SetEvent(stop.as_raw_handle());
        }
        menu.cancel();
        result
    })
}

pub fn run(simulate: bool) -> Result<(), Box<dyn std::error::Error>> {
    let suffix = env::var("DECKHAND_TEST_INSTANCE").unwrap_or_default();
    let sid = current_sid()?;
    let name = endpoint(&sid, &suffix)?;
    let mutex_name = wide(&format!(r"Local\{name}"));
    let mutex = unsafe { owned(CreateMutexW(null(), 0, mutex_name.as_ptr()))? };
    match unsafe { WaitForSingleObject(mutex.as_raw_handle(), 0) } {
        WAIT_TIMEOUT => return Ok(()),
        WAIT_OBJECT_0 | WAIT_ABANDONED => (),
        _ => return Err(io::Error::last_os_error().into()),
    }
    let test_dir = env::var_os("DECKHAND_TEST_DATA_DIR")
        .filter(|p| !suffix.is_empty() && !p.is_empty())
        .map(PathBuf::from);
    if simulate && test_dir.is_none() {
        return Err("模拟模式需要测试实例和数据目录".into());
    }
    let dir = match test_dir {
        Some(path) => path,
        None => PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("找不到本地应用数据目录")?)
            .join("DeckHand"),
    };
    migrate_legacy_data(&dir);
    let hub = std::sync::Arc::new(crate::push::Hub::default());
    let result = if simulate {
        run_with_adapter(
            &name,
            &sid,
            dir,
            hub,
            SimulatedAdapter::default(),
            true,
            |_| Ok(()),
        )
    } else {
        let events = hub.clone();
        let sync = if suffix.is_empty() {
            Some(CommunicationSync::with_notifications(&dir, move || {
                events.changed()
            })?)
        } else {
            None
        };
        run_with_adapter(
            &name,
            &sid,
            dir,
            hub.clone(),
            WindowsAdapter::new(sync).with_notifications(move || hub.changed()),
            false,
            shortcuts::execute,
        )
    };
    unsafe {
        ReleaseMutex(mutex.as_raw_handle());
    }
    Ok(result?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let service = CommandService::new(SimulatedAdapter::default());
        for (kind, stop, message) in [
            ("host.ping", false, "主机在线"),
            ("host.stop", true, "主机正在退出"),
        ] {
            let mut c = Command::new(kind);
            let (reply, quit) = dispatch(&service, c.clone());
            assert_eq!(quit, stop);
            assert_eq!(reply.id, c.id);
            assert!(reply.success && reply.message == message && reply.code == "OK");
            c.version = 2;
            let (reply, quit) = dispatch(&service, c);
            assert!(!quit && reply.code == "VERSION_MISMATCH");
        }
    }
    #[test]
    fn rotation() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(dir.join("host.log"), vec![0; 1024 * 1024]).unwrap();
        fs::write(dir.join("host.log.1"), "old").unwrap();
        log(dir, "first").unwrap();
        log(dir, "second").unwrap();
        assert!(
            fs::read(dir.join("host.log.1"))
                .unwrap()
                .ends_with(b"first\n")
        );
        assert!(
            fs::read(dir.join("host.log"))
                .unwrap()
                .ends_with(b"second\n")
        );
    }
}
