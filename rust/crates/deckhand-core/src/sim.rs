//! In-memory test devices with an independently observable write counter.
use crate::{
    Error, Result,
    command::{DeviceAdapter, Subsystem},
    model::*,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Clone)]
pub struct SimulatedAdapter {
    delays: std::collections::HashMap<Subsystem, std::time::Duration>,
    apps: Vec<AppSession>,
    track: u8,
    media: MediaState,
    mode: String,
    awake: bool,
    hdr: bool,
    volume: f64,
    brightness: f64,
    sdr: f64,
    writes: Arc<AtomicUsize>,
}
impl Default for SimulatedAdapter {
    fn default() -> Self {
        Self {
            delays: Default::default(),
            apps: ["Discord", "Music", "Browser"]
                .map(|name| AppSession {
                    id: name.into(),
                    name: name.into(),
                    process_name: format!("{name}.exe"),
                    volume: 80.,
                    muted: false,
                })
                .into(),
            track: 0,
            media: MediaState {
                title: "曲目 1".into(),
                artist: "模拟歌手".into(),
                app: "Music".into(),
                playing: true,
                can_previous: true,
                can_next: true,
            },
            mode: "balanced".into(),
            awake: false,
            hdr: true,
            volume: 30.,
            brightness: 50.,
            sdr: 20.,
            writes: Arc::default(),
        }
    }
}
impl SimulatedAdapter {
    pub fn with_latency(mut self, part: Subsystem, delay: std::time::Duration) -> Self {
        self.delays.insert(part, delay);
        self
    }
    fn start_write(&self, part: Subsystem) {
        self.writes.fetch_add(1, Ordering::SeqCst);
        if let Some(delay) = self.delays.get(&part) {
            std::thread::sleep(*delay);
        }
    }
    /// Retain this handle to observe writes after moving the adapter into a service.
    pub fn write_counter(&self) -> Arc<AtomicUsize> {
        self.writes.clone()
    }
}
impl DeviceAdapter for SimulatedAdapter {
    fn split(&mut self, _: Subsystem) -> Option<Box<dyn DeviceAdapter>> {
        Some(Box::new(self.clone()))
    }
    fn read(&mut self) -> Result<DeviceState> {
        let devices = [
            ("demo-audio", "模拟音箱（测试）"),
            ("demo-headset", "模拟耳机（测试）"),
            ("demo-hdmi", "模拟 HDMI 音频（测试）"),
        ]
        .into_iter()
        .map(|(id, name)| AudioItem {
            id: id.into(),
            name: name.into(),
            is_default: id == "demo-audio",
        })
        .collect();
        let color = ColorState {
            mode: if self.hdr { "HDR" } else { "SDR" }.into(),
            hdr_supported: Some(true),
            sdr_white_nits: self.hdr.then_some(80. + self.sdr * 4.),
            device_path: Some("demo-display".into()),
            friendly_name: None,
            error: None,
        };
        let display = DisplayItem {
            id: "demo-display".into(),
            name: "模拟 HDR 显示器（测试）".into(),
            left: 0,
            top: 0,
            width: 1080,
            height: 960,
            hdr_supported: true,
            brightness_supported: true,
            minimum: 0,
            current: self.brightness as u32,
            maximum: 100,
            error: None,
            color,
        };
        Ok(DeviceState {
            apps: self.apps.clone(),
            media: Some(self.media.clone()),
            power: Some(PowerState {
                mode: self.mode.clone(),
                on_battery: false,
            }),
            keep_awake: self.awake,
            audio: AudioSnapshot {
                devices,
                volume: self.volume as f32 / 100.,
                muted: false,
                error: None,
            },
            displays: vec![display],
            bluetooth: vec![],
            bluetooth_error: None,
            bluetooth_status: "模拟状态".into(),
            input: None,
            connected_bluetooth_id: None,
            actions: vec![],
            scenes: vec![],
            workflow_error: None,
            comms_sync: None,
        })
    }
    fn launch(&mut self, _: &str) -> Result<()> {
        self.start_write(Subsystem::System);
        Ok(())
    }
    fn execute(&mut self, c: &Command) -> Result<Option<f64>> {
        self.start_write(Subsystem::for_command(&c.r#type));
        let id = c.resource_id.as_deref().unwrap_or_default();
        let value = c.value.unwrap_or_default();
        let field = match c.r#type.as_str() {
            "audio.app.volume.set" | "audio.app.mute.set" => {
                let app = self
                    .apps
                    .iter_mut()
                    .find(|a| a.id == id)
                    .ok_or(Error::Invalid("找不到该应用的音频会话"))?;
                if c.r#type == "audio.app.volume.set" {
                    app.volume = value as f32
                } else {
                    app.muted = value == 1.
                }
                return Ok(c.value);
            }
            "media.playpause" => {
                self.media.playing = !self.media.playing;
                return Ok(None);
            }
            "media.next" | "media.previous" => {
                let step = if c.r#type == "media.next" { 1 } else { 2 };
                self.track = (self.track + step) % 3;
                self.media.title = format!("曲目 {}", self.track + 1);
                return Ok(None);
            }
            "display.hdr.set" => {
                if id != "demo-display" {
                    return Err(Error::Invalid("找不到显示器"));
                }
                self.hdr = value == 1.;
                return Ok(c.value);
            }
            "power.mode.set" => {
                self.mode = id.into();
                return Ok(None);
            }
            "system.awake.set" => {
                self.awake = value == 1.;
                return Ok(c.value);
            }
            "system.lock" | "system.display.off" => return Ok(None),
            "audio.volume.set" => &mut self.volume,
            "display.brightness.set" => &mut self.brightness,
            "display.sdrWhiteLevel.set" => &mut self.sdr,
            _ => return Ok(None),
        };
        *field = c.value.ok_or(Error::Invalid("缺少数值"))?;
        Ok(c.value)
    }
}
