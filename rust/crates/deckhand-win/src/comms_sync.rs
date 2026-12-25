//! Follow multimedia changes without feeding communications changes back into the listener.
use crate::audio::{self, Event, Flow, Role};
use deckhand_core::model::{AudioSnapshot, AudioSyncSettings, CommsSyncState};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant},
};
use windows::Win32::System::Registry::*;
use windows_core::w;

const FILE: &str = "audio-sync.json";
const FLOWS: [Flow; 2] = [Flow::Output, Flow::Input];
const DELAY: Duration = Duration::from_millis(150);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("未知的同步方向")]
    Direction,
    #[error("无法保存通信设备同步设置")]
    Save(#[source] io::Error),
    #[error("无法启动通信设备同步线程")]
    Spawn(#[source] io::Error),
    #[error("通信设备同步线程已停止")]
    Stopped,
}

fn load(dir: &Path) -> AudioSyncSettings {
    let data = match fs::read(dir.join(FILE)) {
        Ok(data) => data,
        Err(e) => {
            if e.kind() != io::ErrorKind::NotFound {
                eprintln!("comms-sync settings unreadable: {e}");
            }
            return AudioSyncSettings::default();
        }
    };
    match serde_json::from_slice::<AudioSyncSettings>(
        data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&data),
    ) {
        Ok(settings) if settings.version == 1 => settings,
        other => {
            eprintln!("comms-sync using defaults: {other:?}");
            AudioSyncSettings::default()
        }
    }
}

fn save(dir: &Path, settings: &AudioSyncSettings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{FILE}.{}.tmp", uuid::Uuid::new_v4().simple()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = serde_json::to_writer(&mut file, settings)
        .map_err(io::Error::other)
        .and_then(|_| file.flush());
    drop(file);
    if let Err(e) = result.and_then(|_| fs::rename(&tmp, dir.join(FILE))) {
        let _ = fs::remove_file(tmp);
        return Err(e);
    }
    Ok(())
}

/// Check whether the external service is installed, regardless of running state.
pub fn external_service_installed() -> bool {
    let mut key = HKEY::default();
    unsafe {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!(r"SYSTEM\CurrentControlSet\Services\CommunicationDeviceSwitcherService"),
            None,
            KEY_READ,
            &mut key,
        )
        .is_err()
        {
            return false;
        }
        let _ = RegCloseKey(key);
        true
    }
}

fn trigger(event: Event) -> Option<Flow> {
    match event {
        Event::DefaultChanged(flow, Role::Multimedia) => Some(flow),
        _ => None,
    }
}

#[derive(Default)]
struct Debounce {
    pending: [bool; 2],
    deadline: Option<Instant>,
}
impl Debounce {
    fn queue(&mut self, flow: Flow, now: Instant) {
        self.pending[flow as usize] = true;
        self.deadline = Some(now + DELAY);
    }

    fn due(&mut self, now: Instant) -> Option<[bool; 2]> {
        if now < self.deadline? {
            return None;
        }
        self.deadline = None;
        Some(std::mem::take(&mut self.pending))
    }
}

enum Message {
    Changed(Flow),
    Set(Flow, bool, Sender<Result<(), Error>>),
    Status(Sender<(AudioSyncSettings, Option<String>)>),
    Stop,
}

struct Engine {
    dir: PathBuf,
    settings: AudioSyncSettings,
    error: Option<String>,
    write: fn(&str) -> Result<(), audio::Error>,
}

impl Engine {
    fn align(&mut self, flow: Flow, lookup: impl Fn(Role) -> Option<String>) {
        let enabled = match flow {
            Flow::Output => self.settings.output,
            Flow::Input => self.settings.input,
        };
        if !enabled {
            return;
        }
        let Some(target) = lookup(Role::Multimedia) else {
            return;
        };
        if lookup(Role::Communications).as_ref() == Some(&target) {
            return;
        }
        self.error = match (self.write)(&target) {
            Ok(()) => {
                eprintln!("comms-sync {flow:?} -> {target}");
                None
            }
            Err(e) => {
                eprintln!("comms-sync failed: {e}");
                Some(format!("通信设备同步失败：{e}"))
            }
        };
    }

    fn set(&mut self, flow: Flow, enabled: bool) -> Result<(), Error> {
        let mut next = self.settings.clone();
        match flow {
            Flow::Output => next.output = enabled,
            Flow::Input => next.input = enabled,
        }
        save(&self.dir, &next).map_err(Error::Save)?;
        self.settings = next;
        if enabled {
            self.align(flow, |role| audio::default_id(flow, role));
        }
        Ok(())
    }

    fn run(mut self, rx: Receiver<Message>, mut startup: Option<Sender<()>>, changed: impl Fn()) {
        let mut timer = Debounce::default();
        for flow in FLOWS {
            timer.queue(flow, Instant::now());
        }
        loop {
            let now = Instant::now();
            if let Some(pending) = timer.due(now) {
                let previous = self.error.clone();
                for flow in FLOWS {
                    if pending[flow as usize] {
                        self.align(flow, |role| audio::default_id(flow, role));
                    }
                }
                if previous != self.error {
                    changed();
                }
                if let Some(done) = startup.take() {
                    let _ = done.send(());
                }
            }
            let message = match timer.deadline {
                Some(deadline) => match rx.recv_timeout(deadline.saturating_duration_since(now)) {
                    Ok(m) => m,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                None => match rx.recv() {
                    Ok(m) => m,
                    Err(_) => break,
                },
            };
            match message {
                Message::Changed(flow) => timer.queue(flow, Instant::now()),
                Message::Set(flow, enabled, reply) => {
                    let _ = reply.send(self.set(flow, enabled));
                }
                Message::Status(reply) => {
                    let _ = reply.send((self.settings.clone(), self.error.clone()));
                }
                Message::Stop => break,
            }
        }
    }
}

/// A single worker serializes settings changes, startup alignment and notifications.
pub struct CommunicationSync {
    tx: Sender<Message>,
    worker: Option<thread::JoinHandle<()>>,
    _subscription: Option<audio::Subscription>,
}

impl CommunicationSync {
    /// Load settings and schedule startup alignment for enabled flows.
    pub fn new(dir: &Path) -> Result<Self, Error> {
        Self::with_notifications(dir, || {})
    }

    pub fn with_notifications(
        dir: &Path,
        changed: impl Fn() + Send + 'static,
    ) -> Result<Self, Error> {
        Self::start(dir, audio::set_communications, None, changed)
    }

    /// Exercise startup and notification registration with a blocked writer.
    /// A race that would require alignment is reported in the snapshot.
    pub fn read_only(dir: &Path) -> Result<Self, Error> {
        let (done, rx) = mpsc::channel();
        let sync = Self::start(dir, |_| Err(audio::Error::ReadOnly), Some(done), || {})?;
        rx.recv_timeout(Duration::from_secs(5))
            .map_err(|_| Error::Stopped)?;
        Ok(sync)
    }

    fn start(
        dir: &Path,
        write: fn(&str) -> Result<(), audio::Error>,
        startup: Option<Sender<()>>,
        changed: impl Fn() + Send + 'static,
    ) -> Result<Self, Error> {
        let (tx, rx) = mpsc::channel();
        let events = tx.clone();
        let mut engine = Engine {
            dir: dir.into(),
            settings: load(dir),
            error: None,
            write,
        };
        let subscription = audio::watch(move |event| {
            if let Some(flow) = trigger(event) {
                let _ = events.send(Message::Changed(flow));
            }
        })
        .map_err(|e| {
            engine.error = Some(format!("无法监听音频设备变化：{e}"));
            eprintln!("comms-sync: {e}");
        })
        .ok();
        let worker = thread::Builder::new()
            .spawn(move || engine.run(rx, startup, changed))
            .map_err(Error::Spawn)?;
        Ok(Self {
            tx,
            worker: Some(worker),
            _subscription: subscription,
        })
    }

    /// Persist "output" or "input" and align immediately when enabled.
    pub fn set(&self, which: &str, enabled: bool) -> Result<(), Error> {
        let flow = match which {
            "output" => Flow::Output,
            "input" => Flow::Input,
            _ => return Err(Error::Direction),
        };
        let (reply, rx) = mpsc::channel();
        self.tx
            .send(Message::Set(flow, enabled, reply))
            .map_err(|_| Error::Stopped)?;
        rx.recv().map_err(|_| Error::Stopped)?
    }

    /// Resolve communications names against the host's existing snapshots.
    pub fn snapshot(
        &self,
        output: &AudioSnapshot,
        input: Option<&AudioSnapshot>,
    ) -> CommsSyncState {
        let (reply, rx) = mpsc::channel();
        let _ = self.tx.send(Message::Status(reply));
        let (settings, error) = rx.recv().unwrap_or_else(|_| {
            (
                AudioSyncSettings::default(),
                Some(Error::Stopped.to_string()),
            )
        });
        let name = |flow, snapshot: Option<&AudioSnapshot>| {
            audio::default_id(flow, Role::Communications).map(|id| {
                snapshot
                    .and_then(|s| s.devices.iter().find(|d| d.id == id))
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| "未知设备".into())
            })
        };
        CommsSyncState {
            output: settings.output,
            input: settings.input,
            output_device: name(Flow::Output, Some(output)),
            input_device: name(Flow::Input, input),
            external_service: external_service_installed(),
            error,
        }
    }
}

impl Drop for CommunicationSync {
    fn drop(&mut self) {
        let _ = self.tx.send(Message::Stop);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_legacy_defaults_and_atomic_replacement() -> io::Result<()> {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let path = dir.join(FILE);
        let defaults = AudioSyncSettings::default();
        assert!(defaults.output && !defaults.input);
        assert_eq!(load(&dir), defaults);
        save(&dir, &defaults)?;
        assert_eq!(
            fs::read_to_string(&path)?,
            r#"{"Version":1,"Output":true,"Input":false}"#
        );
        fs::write(&path, "\u{feff}{\"Input\":true}")?;
        let mut settings = load(&dir);
        assert!(settings.input && settings.output);
        settings.output = false;
        save(&dir, &settings)?;
        assert_eq!(load(&dir), settings);
        for invalid in [
            "null",
            "{",
            r#"{"Version":2,"Output":false}"#,
            r#"{"Input":1}"#,
        ] {
            fs::write(&path, invalid)?;
            assert_eq!(load(&dir), defaults);
        }
        fs::remove_file(path)?;
        fs::remove_dir(dir)
    }

    #[test]
    fn debounce_extends_deadline_and_merges_flows() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut timer = Debounce::default();
        timer.queue(Flow::Output, at(0));
        timer.queue(Flow::Output, at(100));
        timer.queue(Flow::Input, at(140));
        assert_eq!(timer.due(at(289)), None);
        assert_eq!(timer.due(at(290)), Some([true, true]));
        assert_eq!(timer.due(at(500)), None);
        timer.queue(Flow::Input, at(510));
        assert_eq!(timer.due(at(660)), Some([false, true]));
    }

    #[test]
    fn communications_writes_cannot_retrigger() {
        for flow in FLOWS {
            assert_eq!(
                trigger(Event::DefaultChanged(flow, Role::Multimedia)),
                Some(flow)
            );
            for role in [Role::Communications, Role::Console] {
                assert_eq!(trigger(Event::DefaultChanged(flow, role)), None);
            }
        }
        assert_eq!(trigger(Event::Added), None);
    }

    #[test]
    fn alignment_only_writes_for_enabled_mismatch() {
        let mut engine = Engine {
            dir: PathBuf::new(),
            settings: AudioSyncSettings::default(),
            error: None,
            write: |_| panic!("unexpected write"),
        };
        engine.align(Flow::Input, |_| panic!("disabled"));
        engine.align(Flow::Output, |_| None);
        engine.align(Flow::Output, |_| Some("same".into()));
        let mismatch = |role| match role {
            Role::Multimedia => Some("target".into()),
            Role::Communications => Some("old".into()),
            Role::Console => panic!("unexpected console lookup"),
        };
        engine.write = |_| Err(audio::Error::Offline);
        engine.align(Flow::Output, mismatch);
        assert_eq!(
            engine.error.as_deref(),
            Some("通信设备同步失败：设备已离线")
        );
        engine.write = |id| {
            assert_eq!(id, "target");
            Ok(())
        };
        engine.align(Flow::Output, mismatch);
        assert!(engine.error.is_none());
    }
}
