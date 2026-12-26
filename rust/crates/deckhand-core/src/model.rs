//! PascalCase records shared by local IPC and disk. Offset timestamps retain their wire text.
use serde::{Deserialize, Serialize, Serializer, ser::SerializeStruct};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AudioItem {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Default, Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AudioSnapshot {
    pub devices: Vec<AudioItem>,
    #[serde(serialize_with = "volume")]
    pub volume: f32,
    pub muted: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct BluetoothItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ColorState {
    pub mode: String,
    pub hdr_supported: Option<bool>,
    pub sdr_white_nits: Option<f64>,
    pub error: Option<String>,
    pub device_path: Option<String>,
    pub friendly_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct DisplayItem {
    pub id: String,
    pub name: String,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    #[serde(default)]
    pub hdr_supported: bool,
    pub brightness_supported: bool,
    pub minimum: u32,
    pub current: u32,
    pub maximum: u32,
    pub error: Option<String>,
    #[serde(default)]
    pub color: ColorState,
}

#[derive(Default, Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeviceState {
    #[serde(default)]
    pub apps: Vec<AppSession>,
    #[serde(default)]
    pub media: Option<MediaState>,
    #[serde(default)]
    pub power: Option<PowerState>,
    #[serde(default)]
    pub keep_awake: bool,
    pub audio: AudioSnapshot,
    pub displays: Vec<DisplayItem>,
    pub bluetooth: Vec<BluetoothItem>,
    pub bluetooth_error: Option<String>,
    pub bluetooth_status: String,
    pub input: Option<AudioSnapshot>,
    pub connected_bluetooth_id: Option<String>,
    #[serde(default)]
    pub actions: Vec<SavedAction>,
    #[serde(default)]
    pub scenes: Vec<SavedScene>,
    pub workflow_error: Option<String>,
    pub comms_sync: Option<CommsSyncState>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct CommsSyncState {
    pub output: bool,
    pub input: bool,
    pub output_device: Option<String>,
    pub input_device: Option<String>,
    pub external_service: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct StateEnvelope {
    pub epoch: String,
    pub sequence: i64,
    pub observed_at: String,
    pub devices: DeviceState,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Command {
    pub id: String,
    pub r#type: String,
    pub resource_id: Option<String>,
    #[serde(serialize_with = "optional_number")]
    pub value: Option<f64>,
    #[serde(default = "one")]
    pub version: i32,
    pub action: Option<SavedAction>,
    pub scene: Option<SavedScene>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Reply {
    pub id: String,
    pub success: bool,
    pub code: String,
    pub message: String,
    pub state: Option<StateEnvelope>,
    #[serde(serialize_with = "optional_number")]
    pub value: Option<f64>,
    pub metrics: Option<MetricsSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct WindowSettings {
    pub version: i32,
    #[serde(serialize_with = "number")]
    pub left: f64,
    #[serde(serialize_with = "number")]
    pub top: f64,
    #[serde(serialize_with = "number")]
    pub width: f64,
    #[serde(serialize_with = "number")]
    pub height: f64,
    pub page: i32,
    pub touch_paging: bool,
    pub kiosk: bool,
    pub zone: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AudioSyncSettings {
    pub version: i32,
    pub output: bool,
    pub input: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct DisplayReply {
    pub displays: Option<Vec<DisplayItem>>,
    #[serde(serialize_with = "optional_number")]
    pub value: Option<f64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct MetricsSnapshot {
    pub observed_at: String,
    #[serde(serialize_with = "optional_number")]
    pub cpu_percent: Option<f64>,
    pub memory_used: u64,
    pub memory_total: u64,
    #[serde(serialize_with = "optional_number")]
    pub receive_bytes_per_second: Option<f64>,
    #[serde(serialize_with = "optional_number")]
    pub send_bytes_per_second: Option<f64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SavedAction {
    pub id: String,
    pub name: String,
    pub target: String,
    pub shortcut: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SceneStep {
    pub r#type: String,
    pub resource_id: Option<String>,
    #[serde(serialize_with = "optional_number")]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SavedScene {
    pub id: String,
    pub name: String,
    pub steps: Vec<SceneStep>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct WorkflowProfile {
    pub version: i32,
    pub actions: Vec<SavedAction>,
    pub scenes: Vec<SavedScene>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeckWidget {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub target: Option<String>,
    pub text: Option<String>,
    #[serde(default = "mint")]
    pub accent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_label: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_value: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeckPage {
    pub id: String,
    pub name: String,
    pub position: i32,
    pub widgets: Vec<DeckWidget>,
    pub columns: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeckProfile {
    pub version: i32,
    pub home_page_id: String,
    pub columns: i32,
    pub pages: Vec<DeckPage>,
    /// Page shown by the tray flyout. `None` lets the UI show its small default set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flyout_page_id: Option<String>,
}

fn one() -> i32 {
    1
}
fn mint() -> String {
    "mint".into()
}

fn volume<S: Serializer>(v: &f32, s: S) -> Result<S::Ok, S::Error> {
    if v.fract() == 0.0 || !v.is_finite() {
        number(&f64::from(*v), s)
    } else {
        s.serialize_f32(*v)
    }
}

// System.Text.Json emits whole-valued percentages and dimensions without ".0".
fn number<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    if !v.is_finite() {
        return Err(serde::ser::Error::custom("数值无效"));
    }
    if v.fract() == 0. && v.abs() < 1e16 && v.to_bits() != (-0.0_f64).to_bits() {
        s.serialize_i64(*v as i64)
    } else {
        s.serialize_f64(*v)
    }
}
fn optional_number<S: Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(v) => number(v, s),
        None => s.serialize_none(),
    }
}

impl ColorState {
    pub fn sdr_percent(&self) -> Option<f64> {
        self.sdr_white_nits.map(|n| (n - 80.) / 4.)
    }
}
impl Serialize for ColorState {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Level(#[serde(serialize_with = "optional_number")] Option<f64>);
        let mut state = s.serialize_struct("ColorState", 7)?;
        state.serialize_field("Mode", &self.mode)?;
        state.serialize_field("HdrSupported", &self.hdr_supported)?;
        state.serialize_field("SdrWhiteNits", &Level(self.sdr_white_nits))?;
        state.serialize_field("Error", &self.error)?;
        state.serialize_field("DevicePath", &self.device_path)?;
        state.serialize_field("FriendlyName", &self.friendly_name)?;
        state.serialize_field("SdrPercent", &Level(self.sdr_percent()))?;
        state.end()
    }
}
impl Default for ColorState {
    fn default() -> Self {
        Self {
            mode: "Unknown".into(),
            hdr_supported: None,
            sdr_white_nits: None,
            error: Some("未读取色彩状态".into()),
            device_path: None,
            friendly_name: None,
        }
    }
}
impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            version: 1,
            left: 100.,
            top: 100.,
            width: 720.,
            height: 650.,
            page: 0,
            touch_paging: false,
            kiosk: false,
            zone: 0,
        }
    }
}
impl Default for AudioSyncSettings {
    fn default() -> Self {
        Self {
            version: 1,
            output: true,
            input: false,
        }
    }
}
impl Command {
    /// Start a v1 command with a fresh request ID.
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            r#type: kind.into(),
            resource_id: None,
            value: None,
            version: 1,
            action: None,
            scene: None,
        }
    }
}

pub(crate) fn now() -> String {
    let t = time::OffsetDateTime::now_utc();
    let ticks = format!("{:07}", t.nanosecond() / 100);
    let fraction = ticks.trim_end_matches('0');
    let dot = if fraction.is_empty() { "" } else { "." };
    format!(
        "{}T{:02}:{:02}:{:02}{dot}{fraction}+00:00",
        t.date(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppSession {
    pub id: String,
    pub name: String,
    pub process_name: String,
    pub volume: f32,
    pub muted: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub app: String,
    pub playing: bool,
    pub can_previous: bool,
    pub can_next: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PowerState {
    pub mode: String,
    pub on_battery: bool,
}
