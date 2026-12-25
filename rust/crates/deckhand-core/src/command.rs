//! Serialized, idempotent v1 dispatch and shared state observation.
use crate::{Result, model::*, named, valid_id};
use std::{
    collections::VecDeque,
    sync::{Condvar, Mutex},
    time::Duration,
};
use uuid::Uuid;

/// The service grants exclusive access for each execute/read pair.
pub trait DeviceAdapter: Send {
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

struct Session<A> {
    adapter: A,
    log: Option<Logger>,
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
    // Background reads also participate in admission so client waits stay bounded.
    fn enter_background(&self) -> Option<Permit<'_>> {
        let mut busy = self
            .ready
            .wait_while(self.busy.lock().ok()?, |busy| *busy)
            .ok()?;
        *busy = true;
        Some(Permit(self))
    }
    fn enter(&self) -> Option<Permit<'_>> {
        let (mut busy, _) = self
            .ready
            .wait_timeout_while(self.busy.lock().ok()?, Duration::from_secs(2), |busy| *busy)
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
    session: Mutex<Session<A>>,
    gate: Gate,
}
impl<A: DeviceAdapter> CommandService<A> {
    pub fn new(adapter: A) -> Self {
        Self {
            epoch: Uuid::new_v4().simple().to_string(),
            session: Mutex::new(Session {
                adapter,
                log: None,
                on_write: None,
                sequence: 0,
                completed: VecDeque::new(),
            }),
            gate: Gate::default(),
        }
    }
    /// Log completed commands once, excluding replays and validation failures.
    pub fn with_log(mut self, log: impl FnMut(&str) + Send + 'static) -> Self {
        if let Ok(session) = self.session.get_mut() {
            session.log = Some(Box::new(log));
        }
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

    /// Internal device notifications must not evict client IDs from the replay cache.
    pub fn observe(&self) -> Option<StateEnvelope> {
        let _permit = self.gate.enter_background()?;
        let mut session = self.session.lock().ok()?;
        self.dispatch(&mut session, &Command::new("state.get"))
            .ok()?
            .state
    }

    /// Validate before waiting up to two seconds for exclusive adapter access.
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
        let Some(_permit) = self.gate.enter() else {
            return failure("BUSY", "主机忙，请稍后重试");
        };
        let Ok(mut session) = self.session.lock() else {
            return failure("UNKNOWN", "结果未确认：主机状态异常");
        };
        if let Some((prev, reply)) = session.completed.iter().find(|(prev, _)| prev.id == c.id) {
            return if prev == c && serde_json::to_vec(prev).ok() == serde_json::to_vec(c).ok() {
                reply.clone()
            } else {
                failure("ID_CONFLICT", "相同 ID 不得提交不同命令")
            };
        }
        let reply = self
            .dispatch(&mut session, c)
            .unwrap_or_else(|e| failure("UNKNOWN", &format!("结果未确认：{e}")));
        session.completed.push_back((c.clone(), reply.clone()));
        if session.completed.len() > 256 {
            session.completed.pop_front();
        }
        if let Some(log) = &mut session.log {
            log(&format!("{} {} {}", c.id, c.r#type, reply.code));
        }
        reply
    }
    fn dispatch(&self, s: &mut Session<A>, c: &Command) -> Result<Reply> {
        let mut reply = Reply {
            id: c.id.clone(),
            success: true,
            code: "OK".into(),
            message: "已完成".into(),
            state: None,
            value: None,
            metrics: None,
        };
        if c.r#type == "metrics.get"
            && let Some(metrics) = s.adapter.sample()
        {
            reply.metrics = Some(metrics?);
            reply.message = "监控采样".into();
            return Ok(reply);
        }
        let write = !matches!(c.r#type.as_str(), "state.get" | "state.subscribe");
        if c.r#type == "launch.run" {
            s.adapter.launch(
                c.resource_id
                    .as_deref()
                    .ok_or(crate::Error::Invalid("启动目标无效"))?,
            )?
        } else if write {
            reply.value = s.adapter.execute(c)?
        }
        // An observation failure cannot tell us whether a write took effect.
        let devices = s.adapter.read()?;
        s.sequence += 1;
        reply.state = Some(StateEnvelope {
            epoch: self.epoch.clone(),
            sequence: s.sequence,
            observed_at: now(),
            devices,
        });
        if write && let (Some(callback), Some(state)) = (&s.on_write, &reply.state) {
            callback(state);
        }
        Ok(reply)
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
