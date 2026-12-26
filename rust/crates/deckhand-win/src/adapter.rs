//! Each device subsystem owns its workers and may be called from different threads.
use crate::{
    audio::{self, Flow},
    bluetooth::{self, BluetoothAudio},
    comms_sync::CommunicationSync,
    display, media,
    metrics::PerformanceSampler,
    power,
};
use deckhand_core::{
    Error, Result,
    command::{DeviceAdapter, Subsystem},
    model::*,
};
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

fn device(e: impl ToString) -> Error {
    Error::Device(e.to_string())
}

// Keep the non-Send playback session and its apartment on one MTA thread.
// Enumeration alone never needs a persistent session.
type Job = Box<dyn FnOnce(&mut BluetoothAudio) + Send>;
struct Playback {
    tx: mpsc::Sender<Job>,
    worker: thread::JoinHandle<()>,
}
impl Playback {
    fn start() -> Result<Self> {
        let (tx, rx) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("deckhand-bluetooth".into())
            .spawn(move || match BluetoothAudio::new() {
                Ok(mut audio) => {
                    let _ = ready.send(Ok(()));
                    for job in rx {
                        job(&mut audio);
                    }
                }
                Err(e) => {
                    let _ = ready.send(Err(device(e)));
                }
            })?;
        started.recv().map_err(device)??;
        Ok(Self { tx, worker })
    }
    fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut BluetoothAudio) -> std::result::Result<T, bluetooth::Error>
        + Send
        + 'static,
    ) -> Result<T> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Box::new(move |audio| {
                let _ = tx.send(job(audio).map_err(device));
            }))
            .map_err(device)?;
        rx.recv().map_err(device)?
    }
    fn close(self) {
        drop(self.tx);
        let _ = self.worker.join();
    }
}

pub struct WindowsAdapter {
    awake: Option<power::Awake>,
    power_watch: Option<power::Watch>,
    media: Option<media::Worker>,
    comms: Option<CommunicationSync>,
    performance: PerformanceSampler,
    playback: Option<Playback>,
    changed: Arc<dyn Fn() + Send + Sync>,
    status: Arc<Mutex<&'static str>>,
}
impl WindowsAdapter {
    pub fn new(comms: Option<CommunicationSync>) -> Self {
        Self {
            comms,
            awake: None,
            power_watch: None,
            media: None,
            performance: PerformanceSampler::default(),
            playback: None,
            changed: Arc::new(|| {}),
            status: Arc::new(Mutex::new("未建立音频连接")),
        }
    }
    pub fn with_notifications(mut self, changed: impl Fn() + Send + Sync + 'static) -> Self {
        self.changed = Arc::new(changed);
        self
    }
    fn disconnect(&mut self) {
        if let Some(session) = self.playback.take() {
            session.close();
        }
        self.status = Arc::new(Mutex::new("已断开"));
    }
}
impl Drop for WindowsAdapter {
    fn drop(&mut self) {
        self.disconnect();
    }
}
impl DeviceAdapter for WindowsAdapter {
    fn sample(&mut self) -> Option<Result<MetricsSnapshot>> {
        Some(Ok(self.performance.sample()))
    }
    fn split(&mut self, part: Subsystem) -> Option<Box<dyn DeviceAdapter>> {
        let mut handle = Self::new(None);
        handle.changed = self.changed.clone();
        match part {
            Subsystem::Audio => handle.comms = self.comms.take(),
            Subsystem::Bluetooth => {
                handle.playback = self.playback.take();
                handle.status = self.status.clone();
            }
            Subsystem::System => {
                handle.awake = self.awake.take();
                handle.power_watch = self.power_watch.take();
                handle.media = self.media.take();
            }
            Subsystem::Display => (),
            Subsystem::Workflow => return None,
        }
        Some(Box::new(handle))
    }
    fn read(&mut self) -> Result<DeviceState> {
        let mut state = DeviceState::default();
        for part in [
            Subsystem::Audio,
            Subsystem::Display,
            Subsystem::Bluetooth,
            Subsystem::System,
        ] {
            self.read_into(part, &mut state)?;
        }
        Ok(state)
    }
    fn read_part(&mut self, part: Subsystem) -> Result<DeviceState> {
        let mut state = DeviceState::default();
        self.read_into(part, &mut state)?;
        Ok(state)
    }
    fn launch(&mut self, target: &str) -> Result<()> {
        if !deckhand_core::command::runnable(target) {
            return Err(Error::Invalid("启动目标无效"));
        }
        crate::shortcuts::open(target)
    }
    fn execute(&mut self, c: &Command) -> Result<Option<f64>> {
        let id = || {
            c.resource_id
                .as_deref()
                .ok_or(Error::Invalid("设备标识无效"))
        };
        let value = || c.value.ok_or(Error::Invalid("缺少数值"));
        let flow = if c.r#type.starts_with("audio.input.") {
            Flow::Input
        } else {
            Flow::Output
        };
        match c.r#type.as_str() {
            "audio.app.volume.set" | "audio.app.mute.set" => {
                audio::sessions::set(id()?, value()?, c.r#type == "audio.app.mute.set")
                    .map_err(device)?
            }
            "media.playpause" | "media.next" | "media.previous" => {
                if self.media.is_none() {
                    self.media = media::Worker::start(self.changed.clone());
                }
                if !self
                    .media
                    .as_ref()
                    .is_some_and(|m| m.execute(c.r#type.clone()))
                {
                    return Err(Error::Invalid("当前没有可控制的媒体"));
                }
            }
            "display.hdr.set" => display::set_hdr(id()?, value()? == 1.).map_err(device)?,
            "power.mode.set" => power::set(id()?)?,
            "system.awake.set" => {
                if value()? == 0. {
                    self.awake = None
                } else if self.awake.is_none() {
                    self.awake = Some(power::Awake::start()?)
                }
            }
            "system.lock" => unsafe {
                windows::Win32::System::Shutdown::LockWorkStation()
                    .map_err(|_| Error::Invalid("无法锁屏"))?
            },
            "system.display.off" => {
                use windows::Win32::{
                    Foundation::{LPARAM, WPARAM},
                    UI::WindowsAndMessaging::*,
                };
                unsafe {
                    PostMessageW(
                        Some(HWND_BROADCAST),
                        WM_SYSCOMMAND,
                        WPARAM(SC_MONITORPOWER as usize),
                        LPARAM(2),
                    )
                    .map_err(|_| Error::Invalid("无法关闭屏幕"))?
                }
            }
            "audio.volume.set" | "audio.input.volume.set" => {
                audio::set_volume(flow, value()? as f32 / 100.).map_err(device)?;
                return Ok(Some((audio::read(flow).volume * 100.) as f64));
            }
            "audio.input.set" | "audio.output.set" => {
                audio::set_default(flow, id()?).map_err(device)?
            }
            "audio.mute.set" | "audio.input.mute.set" => {
                audio::set_mute(flow, value()? == 1.).map_err(device)?;
                return Ok(c.value);
            }
            "audio.commsync.set" => {
                self.comms
                    .as_ref()
                    .ok_or(Error::Invalid("此实例未启用通信设备同步"))?
                    .set(id()?, value()? == 1.)
                    .map_err(device)?;
                return Ok(c.value);
            }
            "display.brightness.set" => {
                return display::set_hardware_percent(id()?, value()?)
                    .map(Some)
                    .map_err(device);
            }
            "display.sdrWhiteLevel.set" => {
                return display::set_sdr_brightness(id()?, value()?)
                    .map(Some)
                    .map_err(device);
            }
            "bluetooth.disconnect" => self.disconnect(),
            "bluetooth.connect" => {
                let id = id()?.to_owned();
                self.disconnect();
                let session = Playback::start()?;
                let status = self.status.clone();
                let changed = self.changed.clone();
                let result = session.call(move |audio| {
                    audio.connect(&id, move |s| {
                        if let Ok(mut current) = status.lock() {
                            *current = s;
                        }
                        changed();
                    })
                });
                if let Err(e) = result {
                    session.close();
                    return Err(e);
                }
                self.playback = Some(session);
            }
            _ => return Err(Error::Invalid("不支持的动作")),
        }
        Ok(None)
    }
}

impl WindowsAdapter {
    fn read_into(&mut self, part: Subsystem, state: &mut DeviceState) -> Result<()> {
        match part {
            Subsystem::Workflow => (),
            Subsystem::Audio => {
                let audio = audio::read(Flow::Output);
                let input = audio::read(Flow::Input);
                state.comms_sync = self
                    .comms
                    .as_ref()
                    .map(|c| c.snapshot(&audio, Some(&input)));
                state.audio = audio;
                state.input = Some(input);
                state.apps = audio::sessions::read().unwrap_or_default();
            }
            Subsystem::Display => {
                state.displays = display::read().unwrap_or_else(|e| {
                    vec![DisplayItem {
                        id: "unavailable".into(),
                        name: "显示器读取失败".into(),
                        left: 0,
                        top: 0,
                        width: 0,
                        height: 0,
                        hdr_supported: false,
                        brightness_supported: false,
                        minimum: 0,
                        current: 0,
                        maximum: 0,
                        error: Some(e.to_string()),
                        color: ColorState::default(),
                    }]
                });
            }
            Subsystem::Bluetooth => {
                (state.bluetooth, state.bluetooth_error) = match bluetooth::read() {
                    Ok(items) => (items, None),
                    Err(e) => (vec![], Some(e.to_string())),
                };
                state.connected_bluetooth_id = match &self.playback {
                    Some(p) => p.call(|a| a.connected_device_id())?,
                    None => None,
                };

                state.bluetooth_status = self.status.lock().map_err(device)?.to_string();
            }
            Subsystem::System => {
                if self.power_watch.is_none() {
                    self.power_watch = power::Watch::new(self.changed.clone());
                }
                if self.media.is_none() {
                    self.media = media::Worker::start(self.changed.clone());
                }

                state.media = self.media.as_ref().and_then(media::Worker::read);
                state.power = power::read();
                state.keep_awake = self.awake.is_some();
            }
        }
        Ok(())
    }
}
