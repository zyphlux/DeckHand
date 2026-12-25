//! Device calls are serialized by CommandService, but may arrive on different threads.
use crate::{
    audio::{self, Flow},
    bluetooth::{self, BluetoothAudio},
    comms_sync::CommunicationSync,
    display,
    metrics::PerformanceSampler,
};
use deckhand_core::{Error, Result, command::DeviceAdapter, model::*};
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
    fn read(&mut self) -> Result<DeviceState> {
        let audio = audio::read(Flow::Output);
        let displays = display::read().unwrap_or_else(|e| {
            vec![DisplayItem {
                id: "unavailable".into(),
                name: "显示器读取失败".into(),
                left: 0,
                top: 0,
                width: 0,
                height: 0,
                brightness_supported: false,
                minimum: 0,
                current: 0,
                maximum: 0,
                error: Some(e.to_string()),
                color: ColorState::default(),
            }]
        });
        let (bluetooth, bluetooth_error) = match bluetooth::read() {
            Ok(items) => (items, None),
            Err(e) => (vec![], Some(e.to_string())),
        };
        let input = audio::read(Flow::Input);
        let connected_bluetooth_id = match &self.playback {
            Some(p) => p.call(|a| a.connected_device_id())?,
            None => None,
        };
        let comms_sync = self
            .comms
            .as_ref()
            .map(|c| c.snapshot(&audio, Some(&input)));
        Ok(DeviceState {
            audio,
            displays,
            bluetooth,
            bluetooth_error,
            bluetooth_status: self.status.lock().map_err(device)?.to_string(),
            input: Some(input),
            connected_bluetooth_id,
            comms_sync,
            actions: vec![],
            scenes: vec![],
            workflow_error: None,
        })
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
