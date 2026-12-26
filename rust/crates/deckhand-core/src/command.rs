//! Subsystem-gated, idempotent v1 dispatch and shared state observation.
use crate::{Result, model::*, named, valid_id};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Condvar, Mutex, mpsc},
    time::Duration,
};
use uuid::Uuid;

/// Workflow is always acquired first so the saved steps cannot change during admission.
/// Reserve slow devices before audio, irrespective of the order of steps in the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subsystem {
    Workflow,
    Display,
    Bluetooth,
    System,
    Audio,
}

use Subsystem::*;
const ORDER: [Subsystem; 5] = [Workflow, Display, Bluetooth, System, Audio];
impl Subsystem {
    pub(crate) fn for_command(kind: &str) -> Self {
        match kind {
            "audio.volume.set"
            | "audio.input.volume.set"
            | "audio.mute.set"
            | "audio.input.mute.set"
            | "audio.app.volume.set"
            | "audio.app.mute.set"
            | "audio.input.set"
            | "audio.output.set"
            | "audio.commsync.set" => Audio,
            "display.brightness.set" | "display.sdrWhiteLevel.set" | "display.hdr.set" => Display,
            "bluetooth.connect" | "bluetooth.disconnect" => Bluetooth,
            "power.mode.set" | "system.awake.set" | "system.lock" | "system.display.off"
            | "launch.run" | "media.playpause" | "media.next" | "media.previous" => System,
            "scene.save" | "scene.delete" | "scene.run" | "action.save" | "action.delete"
            | "action.run" | "metrics.get" => Workflow,
            // State reads use all available parts. Validation rejects unknown commands.
            "state.get" | "state.subscribe" => Workflow,
            _ => Workflow,
        }
    }

    fn merge(self, dst: &mut DeviceState, src: DeviceState) {
        match self {
            Audio => {
                dst.audio = src.audio;
                dst.input = src.input;
                dst.apps = src.apps;
                dst.comms_sync = src.comms_sync;
            }
            Display => dst.displays = src.displays,
            Bluetooth => {
                dst.bluetooth = src.bluetooth;
                dst.bluetooth_error = src.bluetooth_error;
                dst.bluetooth_status = src.bluetooth_status;
                dst.connected_bluetooth_id = src.connected_bluetooth_id;
            }
            System => {
                dst.media = src.media;
                dst.power = src.power;
                dst.keep_awake = src.keep_awake;
            }
            Workflow => {
                dst.actions = src.actions;
                dst.scenes = src.scenes;
                dst.workflow_error = src.workflow_error;
            }
        }
    }
}

/// Split adapters transfer each device subsystem to an independent handle.
/// The original owns workflows and metrics. Unsplit adapters retain exclusive access.
pub trait DeviceAdapter: Send {
    fn split(&mut self, _part: Subsystem) -> Option<Box<dyn DeviceAdapter>> {
        None
    }
    fn read_part(&mut self, _part: Subsystem) -> Result<DeviceState> {
        self.read()
    }
    fn scene(&self, _id: &str) -> Result<Option<SavedScene>> {
        Ok(None)
    }
    fn read(&mut self) -> Result<DeviceState>;
    fn execute(&mut self, c: &Command) -> Result<Option<f64>>;
    /// Explicit opt-in to opening validated targets.
    fn launch(&mut self, _target: &str) -> Result<()> {
        Err(crate::Error::Invalid("不支持启动"))
    }
    /// None means the adapter has no dedicated performance source.
    fn sample(&mut self) -> Option<Result<MetricsSnapshot>> {
        None
    }
}

pub(crate) fn numeric(t: &str) -> bool {
    matches!(
        t,
        "audio.volume.set"
            | "audio.input.volume.set"
            | "display.brightness.set"
            | "display.sdrWhiteLevel.set"
    )
}
pub(crate) fn mute(t: &str) -> bool {
    matches!(t, "audio.mute.set" | "audio.input.mute.set")
}
pub(crate) fn needs_target(t: &str) -> bool {
    matches!(
        t,
        "audio.output.set"
            | "audio.input.set"
            | "display.brightness.set"
            | "display.sdrWhiteLevel.set"
            | "action.run"
    )
}

/// Validate syntax without touching files during deck loading.
pub fn launch_target(s: &str) -> bool {
    if !named(s, 2048) || s.trim() != s || s.chars().any(char::is_control) || s.contains('"') {
        return false;
    }
    if let Some(id) = apps_folder_id(s) {
        // Start-menu entries: AUMIDs, known-folder relative paths or absolute paths.
        return !id.is_empty()
            && id.trim() == id
            && !id.contains(['*', '?', '<', '>', '|'])
            && !id.split(['\\', '/']).any(|part| part == "..");
    }
    if std::path::Path::new(s).is_absolute() {
        let path = s.replace('/', "\\");
        return !path.starts_with("\\\\?\\")
            && !path.starts_with("\\\\.\\")
            && !path.contains(['*', '?', '<', '>', '|'])
            && !path.chars().skip(2).any(|c| c == ':');
    }
    let Some((scheme, rest)) = s.split_once(':') else {
        return false;
    };
    if s.contains('\\') || s.chars().any(char::is_whitespace) {
        return false;
    }
    match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => {
            rest.strip_prefix("//").is_some_and(|r| !r.starts_with('/'))
                && url::Url::parse(s).is_ok_and(|u| u.has_host())
        }
        "ms-settings" => !rest.starts_with('/') && url::Url::parse(s).is_ok(),
        _ => false,
    }
}

/// The application id after `shell:AppsFolder\`, matched case-insensitively.
pub fn apps_folder_id(s: &str) -> Option<&str> {
    const PREFIX: &str = "shell:appsfolder\\";
    s.get(..PREFIX.len())
        .filter(|head| head.eq_ignore_ascii_case(PREFIX))
        .map(|_| &s[PREFIX.len()..])
}

/// Recheck file existence at the point of use, including direct adapter calls.
pub fn runnable(s: &str) -> bool {
    let path = std::path::Path::new(s);
    launch_target(s) && (!path.is_absolute() || path.exists())
}

/// Check v1 arguments and the command allow-list before dispatch or transport.
pub fn validate(c: &Command) -> std::result::Result<(), (&'static str, &'static str)> {
    let t = c.r#type.as_str();
    let invalid = |msg| Err(("INVALID_ARGUMENT", msg));
    if c.version != 1 {
        return Err(("VERSION_MISMATCH", "协议版本不兼容"));
    }
    if !valid_id(&c.id) {
        return invalid("命令 ID 无效");
    }
    let id = c.resource_id.as_deref();
    let no_args = id.is_none() && c.value.is_none();
    let flag = matches!(c.value, Some(0.0 | 1.0));
    let valid = match t {
        "launch.run" => {
            return if c.value.is_none() && id.is_some_and(runnable) {
                Ok(())
            } else {
                invalid("启动目标无效")
            };
        }
        "media.playpause" | "media.next" | "media.previous" | "system.lock"
        | "system.display.off" => no_args,
        "system.awake.set" => id.is_none() && flag,
        "audio.app.volume.set" => {
            id.is_some_and(|s| named(s, 2048)) && c.value.is_some_and(|v| (0.0..=100.).contains(&v))
        }
        "audio.app.mute.set" | "display.hdr.set" => id.is_some_and(|s| named(s, 2048)) && flag,
        "power.mode.set" => {
            matches!(id, Some("efficiency" | "balanced" | "performance")) && c.value.is_none()
        }
        _ => return validate_legacy(c),
    };
    if valid {
        Ok(())
    } else {
        invalid("命令参数无效")
    }
}
fn validate_legacy(c: &Command) -> std::result::Result<(), (&'static str, &'static str)> {
    let t = c.r#type.as_str();
    let invalid = |msg| Err(("INVALID_ARGUMENT", msg));
    if numeric(t) && !c.value.is_some_and(|v| (0.0..=100.).contains(&v)) {
        return invalid("数值必须为 0–100");
    }
    if mute(t) && !matches!(c.value, Some(0.0 | 1.0)) {
        return invalid("静音值必须为 0 或 1");
    }
    let target = needs_target(t)
        || matches!(
            t,
            "bluetooth.connect" | "action.delete" | "scene.run" | "scene.delete"
        );
    if target && !c.resource_id.as_ref().is_some_and(|s| named(s, 2048)) {
        return invalid("设备标识无效");
    }
    if t == "audio.commsync.set"
        && (!matches!(c.resource_id.as_deref(), Some("output" | "input"))
            || !matches!(c.value, Some(0.0 | 1.0)))
    {
        return invalid("同步方向必须为 output/input，值为 0 或 1");
    }
    if !(target
        || numeric(t)
        || mute(t)
        || matches!(
            t,
            "state.get"
                | "state.subscribe"
                | "metrics.get"
                | "audio.commsync.set"
                | "bluetooth.disconnect"
                | "action.save"
                | "scene.save"
        ))
    {
        return Err(("NOT_SUPPORTED", "不支持的动作"));
    }
    Ok(())
}

type OnWrite = Box<dyn Fn(&StateEnvelope) + Send>;
type Logger = Box<dyn FnMut(&str) + Send>;

#[derive(Default)]
struct Session {
    devices: DeviceState,
    pending: HashMap<String, (Command, Vec<mpsc::Sender<Reply>>)>,
    on_write: Option<OnWrite>,
    sequence: i64,
    completed: VecDeque<(Command, Reply)>,
}
/// A separate admission lock lets waiters time out while the adapter is blocked.
#[derive(Default)]
struct Gate {
    busy: Mutex<bool>,
    ready: Condvar,
}
struct Permit<'a>(&'a Gate);
impl Gate {
    fn enter(&self, wait: Duration) -> Option<Permit<'_>> {
        let (mut busy, _) = self
            .ready
            .wait_timeout_while(self.busy.lock().ok()?, wait, |busy| *busy)
            .ok()?;
        if *busy {
            return None;
        }
        *busy = true;
        Some(Permit(self))
    }
}
impl Drop for Permit<'_> {
    fn drop(&mut self) {
        if let Ok(mut busy) = self.0.busy.lock() {
            *busy = false;
            self.0.ready.notify_one()
        }
    }
}

/// One service owns one epoch and its last 256 completed requests, including failures.
pub struct CommandService<A> {
    epoch: String,
    session: Mutex<Session>,
    log: Option<Mutex<Logger>>,
    primary: Mutex<A>,
    devices: HashMap<Subsystem, Mutex<Box<dyn DeviceAdapter>>>,
    gates: HashMap<Subsystem, Gate>,
}
const WAIT: Duration = Duration::from_secs(2);
const POISON: crate::Error = crate::Error::Invalid("主机状态异常");

impl<A: DeviceAdapter> CommandService<A> {
    pub fn new(mut adapter: A) -> Self {
        let devices = ORDER
            .into_iter()
            .skip(1)
            .filter_map(|part| adapter.split(part).map(|a| (part, Mutex::new(a))))
            .collect();
        let service = Self {
            epoch: Uuid::new_v4().simple().to_string(),
            session: Mutex::default(),
            log: None,
            primary: Mutex::new(adapter),
            devices,
            gates: ORDER.into_iter().map(|p| (p, Gate::default())).collect(),
        };
        // Seed the last-known fields before independent writes can race the first read.
        if !service.devices.is_empty() {
            for part in ORDER {
                let _ = service.refresh(part);
            }
        }
        service
    }
    /// Log completed commands once, excluding replays and validation failures.
    pub fn with_log(mut self, log: impl FnMut(&str) + Send + 'static) -> Self {
        self.log = Some(Mutex::new(Box::new(log)));
        self
    }

    /// Called in sequence order, before releasing the adapter. Must not block on clients.
    pub fn with_write_listener(
        mut self,
        listener: impl Fn(&StateEnvelope) + Send + 'static,
    ) -> Self {
        if let Ok(session) = self.session.get_mut() {
            session.on_write = Some(Box::new(listener));
        }
        self
    }

    fn access<T>(
        &self,
        part: Subsystem,
        f: impl FnOnce(&mut dyn DeviceAdapter) -> Result<T>,
    ) -> Result<T> {
        if let Some(handle) = self.devices.get(&part) {
            f(handle.lock().map_err(|_| POISON)?.as_mut())
        } else {
            f(&mut *self.primary.lock().map_err(|_| POISON)?)
        }
    }

    fn read_part(&self, part: Subsystem) -> Result<DeviceState> {
        self.access(part, |a| {
            if self.devices.is_empty() {
                a.read()
            } else {
                a.read_part(part)
            }
        })
    }

    fn merge(&self, devices: &mut DeviceState, part: Subsystem, state: DeviceState) {
        if self.devices.is_empty() {
            *devices = state;
        } else {
            part.merge(devices, state);
        }
    }

    fn refresh(&self, part: Subsystem) -> Result<()> {
        let state = self.read_part(part)?;
        let mut s = self.session.lock().map_err(|_| POISON)?;
        self.merge(&mut s.devices, part, state);
        Ok(())
    }

    fn snapshot(
        &self,
        write: bool,
        updates: Vec<(Subsystem, DeviceState)>,
    ) -> Result<StateEnvelope> {
        let mut s = self.session.lock().map_err(|_| POISON)?;
        // Publish all fields of a scene together, even if another writer finishes mid-readback.
        for (part, state) in updates {
            self.merge(&mut s.devices, part, state);
        }
        s.sequence += 1;
        let state = StateEnvelope {
            epoch: self.epoch.clone(),
            sequence: s.sequence,
            observed_at: now(),
            devices: s.devices.clone(),
        };
        if write && let Some(callback) = &s.on_write {
            callback(&state);
        }
        Ok(state)
    }

    // Never queue behind a write. Merge each free part while its permit is held,
    // then release it before reading the next. Busy fields retain their last observation.
    fn refresh_available(&self) -> Result<()> {
        for part in ORDER {
            if (part == Workflow || self.devices.contains_key(&part))
                && let Some(_permit) = self.gates[&part].enter(Duration::ZERO)
            {
                self.refresh(part)?;
            }
        }
        Ok(())
    }

    pub fn observe(&self) -> Option<StateEnvelope> {
        self.refresh_available().ok()?;
        self.snapshot(false, vec![]).ok()
    }

    pub fn handle(&self, c: &Command) -> Reply {
        let failure = |code: &str, msg: &str| Reply {
            id: c.id.clone(),
            success: false,
            code: code.into(),
            message: msg.into(),
            state: None,
            value: None,
            metrics: None,
        };
        if let Err((code, msg)) = validate(c) {
            return failure(code, msg);
        }
        let busy = || failure("BUSY", "主机忙，请稍后重试");
        let conflict = || failure("ID_CONFLICT", "相同 ID 不得提交不同命令");
        let same = |prev: &Command| {
            prev == c && serde_json::to_vec(prev).ok() == serde_json::to_vec(c).ok()
        };
        let Ok(mut s) = self.session.lock() else {
            return failure("UNKNOWN", "结果未确认：主机状态异常");
        };
        if let Some((prev, reply)) = s.completed.iter().find(|(prev, _)| prev.id == c.id) {
            return if same(prev) {
                reply.clone()
            } else {
                conflict()
            };
        }
        if let Some((prev, waiters)) = s.pending.get_mut(&c.id) {
            if !same(prev) {
                return conflict();
            }
            let (tx, rx) = mpsc::channel();
            waiters.push(tx);
            drop(s);
            return rx.recv_timeout(WAIT).unwrap_or_else(|_| busy());
        }
        s.pending.insert(c.id.clone(), (c.clone(), vec![]));
        drop(s);

        let reply = match self.dispatch(c) {
            Ok(Some(reply)) => reply,
            Ok(None) => busy(),
            Err(e) => failure("UNKNOWN", &format!("结果未确认：{e}")),
        };
        if let Ok(mut s) = self.session.lock() {
            if let Some((_, waiters)) = s.pending.remove(&c.id) {
                for tx in waiters {
                    let _ = tx.send(reply.clone());
                }
            }
            if reply.code != "BUSY" {
                s.completed.push_back((c.clone(), reply.clone()));
                if s.completed.len() > 256 {
                    s.completed.pop_front();
                }
            }
        }
        if reply.code != "BUSY"
            && let Some(log) = &self.log
            && let Ok(mut log) = log.lock()
        {
            log(&format!("{} {} {}", c.id, c.r#type, reply.code));
        }
        reply
    }

    // None is an admission timeout, which must remain retryable.
    fn dispatch(&self, c: &Command) -> Result<Option<Reply>> {
        let mut reply = Reply {
            id: c.id.clone(),
            success: true,
            code: "OK".into(),
            message: "已完成".into(),
            state: None,
            value: None,
            metrics: None,
        };
        let kind = c.r#type.as_str();
        let read = matches!(kind, "state.get" | "state.subscribe");
        if read && !self.devices.is_empty() {
            self.refresh_available()?;
            reply.state = Some(self.snapshot(false, vec![])?);
            return Ok(Some(reply));
        }
        let part = if self.devices.is_empty() {
            Workflow
        } else {
            Subsystem::for_command(kind)
        };
        let Some(_first) = self.gates[&part].enter(WAIT) else {
            return Ok(None);
        };
        if kind == "metrics.get"
            && let Some(metrics) = self.primary.lock().map_err(|_| POISON)?.sample()
        {
            reply.metrics = Some(metrics?);
            reply.message = "监控采样".into();
            return Ok(Some(reply));
        }
        let scene = if kind == "scene.run" {
            self.primary
                .lock()
                .map_err(|_| POISON)?
                .scene(c.resource_id.as_deref().unwrap_or_default())?
        } else {
            None
        };
        let mut permits = Vec::new();
        if part == Workflow && !self.devices.is_empty() {
            for group in ORDER.into_iter().skip(1) {
                let needs = |t: &str| {
                    if t == "action.run" {
                        group == System
                    } else {
                        Subsystem::for_command(t) == group
                    }
                };
                if needs(kind)
                    || scene
                        .as_ref()
                        .is_some_and(|s| s.steps.iter().any(|step| needs(&step.r#type)))
                {
                    let Some(permit) = self.gates[&group].enter(WAIT) else {
                        return Ok(None);
                    };
                    permits.push((group, permit));
                }
            }
        }
        let result = if read {
            Ok(None)
        } else if let Some(scene) = scene {
            crate::workflow::run_scene(&scene, |step| {
                self.access(Subsystem::for_command(&step.r#type), |a| a.execute(step))
            })
        } else if kind == "launch.run" {
            self.access(part, |a| {
                a.launch(
                    c.resource_id
                        .as_deref()
                        .ok_or(crate::Error::Invalid("启动目标无效"))?,
                )
            })?;
            Ok(None)
        } else {
            self.access(part, |a| a.execute(c))
        };
        match result {
            Ok(value) => reply.value = value,
            Err(ref e @ crate::Error::Scene { completed, .. }) => {
                reply.success = false;
                reply.code = "UNKNOWN".into();
                reply.message = format!("结果未确认：{e}");
                reply.value = Some(completed as f64);
            }
            Err(e) => return Err(e),
        }
        let mut updates = Vec::new();
        for group in std::iter::once(part).chain(permits.iter().map(|(p, _)| *p)) {
            match self.read_part(group) {
                Ok(state) => updates.push((group, state)),
                Err(e) if reply.success => return Err(e),
                // Preserve the original step error and other successful readbacks.
                Err(_) => (),
            }
        }
        reply.state = Some(self.snapshot(!read, updates)?);
        Ok(Some(reply))
    }
}

type Listener = Box<dyn FnMut(&StateEnvelope) + Send>;
/// Client-side state shared by views. Apply replies in arrival order.
#[derive(Default)]
pub struct SharedState {
    current: Option<StateEnvelope>,
    listeners: Vec<(Uuid, Listener)>,
}
impl SharedState {
    pub fn current(&self) -> Option<&StateEnvelope> {
        self.current.as_ref()
    }
    pub fn subscribe(&mut self, f: impl FnMut(&StateEnvelope) + Send + 'static) -> Uuid {
        let id = Uuid::new_v4();
        self.listeners.push((id, Box::new(f)));
        id
    }
    pub fn unsubscribe(&mut self, id: Uuid) {
        self.listeners.retain(|(key, _)| *key != id)
    }
    pub fn apply(&mut self, reply: &Reply) {
        if reply.success
            && let Some(next) = &reply.state
            && self
                .current
                .as_ref()
                .is_none_or(|old| old.epoch != next.epoch || old.sequence < next.sequence)
        {
            self.current = Some(next.clone());
            for (_, f) in &mut self.listeners {
                f(next)
            }
        }
    }
}
