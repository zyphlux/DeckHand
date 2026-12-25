//! In-memory test devices with an independently observable write counter.
use crate::{Error, Result, command::DeviceAdapter, model::*};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

pub struct SimulatedAdapter {
    volume: f64,
    brightness: f64,
    sdr: f64,
    writes: Arc<AtomicUsize>,
}
impl Default for SimulatedAdapter {
    fn default() -> Self {
        Self {
            volume: 30.,
            brightness: 50.,
            sdr: 20.,
            writes: Arc::default(),
        }
    }
}
impl SimulatedAdapter {
    /// Retain this handle to observe writes after moving the adapter into a service.
    pub fn write_counter(&self) -> Arc<AtomicUsize> {
        self.writes.clone()
    }
}
impl DeviceAdapter for SimulatedAdapter {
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
            mode: "HDR".into(),
            hdr_supported: Some(true),
            sdr_white_nits: Some(80. + self.sdr * 4.),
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
            brightness_supported: true,
            minimum: 0,
            current: self.brightness as u32,
            maximum: 100,
            error: None,
            color,
        };
        Ok(DeviceState {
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
    fn execute(&mut self, c: &Command) -> Result<Option<f64>> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        let field = match c.r#type.as_str() {
            "audio.volume.set" => &mut self.volume,
            "display.brightness.set" => &mut self.brightness,
            "display.sdrWhiteLevel.set" => &mut self.sdr,
            _ => return Ok(None),
        };
        *field = c.value.ok_or(Error::Invalid("缺少数值"))?;
        Ok(c.value)
    }
}
