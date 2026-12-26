//! Validated saved actions and sequential scenes. Only the caller can launch an action.
use crate::{
    Error::{self, Invalid},
    Result,
    command::{DeviceAdapter, Subsystem, mute, needs_target, numeric},
    fits,
    model::*,
    named, settings, valid_id,
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

// Interpret paths as Windows does, including on non-Windows test hosts.
fn qualified(target: &str) -> bool {
    let sep = |b: &u8| matches!(b, b'/' | b'\\');
    match target.as_bytes() {
        [a, b, ..] if sep(a) && (sep(b) || *b == b'?') => true,
        [drive, b':', slash, ..] => drive.is_ascii_alphabetic() && sep(slash),
        _ => false,
    }
}
/// Non-filesystem picker choices use the same allow-list as launch tiles.
pub fn picker_target(target: &str) -> bool {
    (crate::command::apps_folder_id(target).is_some()
        || target.to_ascii_lowercase().starts_with("ms-settings:"))
        && crate::command::launch_target(target)
}
/// Check the target and shortcut policy without accessing the target.
pub fn validate_action(a: &SavedAction) -> Result<()> {
    if !valid_id(&a.id) || !named(&a.name, 100) || !named(&a.target, 2048) {
        return Err(Invalid("快捷操作参数无效"));
    }
    if let Some(keys) = &a.shortcut
        && (!fits(keys, 100)
            || !qualified(&a.target)
            || !a.target.to_ascii_lowercase().ends_with(".exe"))
    {
        return Err(Invalid("快捷键必须指定本地 exe 程序"));
    }
    let web = a.target.split_once("://").is_some_and(|(scheme, rest)| {
        matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https")
            && !rest.starts_with('/')
            && url::Url::parse(&a.target).is_ok()
    });
    if picker_target(&a.target) {
        return Ok(());
    }
    if !web && !qualified(&a.target) {
        return Err(Invalid("请选择完整本地路径或 http/https 网址"));
    }
    Ok(())
}
/// Check allowed steps and values. Saved action references resolve at execution.
pub fn validate_scene(s: &SavedScene) -> Result<()> {
    if !valid_id(&s.id) || !named(&s.name, 100) || !(1..=12).contains(&s.steps.len()) {
        return Err(Invalid("场景需要名称及 1–12 个动作"));
    }
    for step in &s.steps {
        let t = step.r#type.as_str();
        if numeric(t) {
            if !step.value.is_some_and(|v| (0.0..=100.).contains(&v)) {
                return Err(Invalid("场景数值超出范围"));
            }
        } else if mute(t) {
            if !matches!(step.value, Some(0.0 | 1.0)) {
                return Err(Invalid("静音值无效"));
            }
        } else if !needs_target(t) {
            return Err(Invalid("场景动作不受支持"));
        }
        if needs_target(t)
            && step
                .resource_id
                .as_ref()
                .is_none_or(|id| id.trim().is_empty())
        {
            return Err(Invalid("场景设备/快捷操作缺失"));
        }
    }
    Ok(())
}
/// Parse virtual key codes without injecting input.
pub fn parse_shortcut(text: &str) -> Result<Vec<u16>> {
    let mut keys = vec![];
    for token in text.split('+').map(str::trim) {
        let upper = token.to_ascii_uppercase();
        let code = match upper.as_str() {
            "CTRL" => 0x11,
            "ALT" => 0x12,
            "SHIFT" => 0x10,
            "WIN" => 0x5B,
            "ENTER" => 0x0D,
            "SPACE" => 0x20,
            "ESC" => 0x1B,
            "TAB" => 0x09,
            "DELETE" => 0x2E,
            s if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() => s.as_bytes()[0] as u16,
            s => s
                .strip_prefix('F')
                .and_then(|n| n.trim().parse::<u16>().ok())
                .filter(|n| (1..=24).contains(n))
                .map_or(0, |n| 0x70 + n - 1),
        };
        if code == 0 || keys.contains(&code) {
            return Err(Error::Device(format!("无效或重复快捷键：{token}")));
        }
        keys.push(code);
    }
    let modifier = |k: &u16| matches!(k, 0x10..=0x12 | 0x5B);
    if keys.len() > 5 || keys.last().is_none_or(modifier) {
        return Err(Invalid("快捷键必须以普通按键结束"));
    }
    if !keys.iter().take(keys.len() - 1).all(modifier) {
        return Err(Invalid("请使用修饰键加一个普通按键"));
    }
    Ok(keys)
}

fn load(path: &Path) -> Result<WorkflowProfile> {
    let p = settings::load(path)?.unwrap_or(WorkflowProfile {
        version: 1,
        actions: vec![],
        scenes: vec![],
    });
    if p.version != 1 {
        return Err(Invalid("工作流配置版本无效"));
    }
    for a in &p.actions {
        validate_action(a)?
    }
    for s in &p.scenes {
        validate_scene(s)?
    }
    Ok(p)
}
fn single<T>(mut items: impl Iterator<Item = T>, missing: &'static str) -> Result<T> {
    let item = items.next().ok_or(Invalid(missing))?;
    if items.next().is_some() {
        return Err(Invalid("标识重复"));
    }
    Ok(item)
}

type Launcher = Box<dyn FnMut(&SavedAction) -> Result<()> + Send>;
/// Decorates an adapter with workflows.json and an injected launcher.
pub struct WorkflowAdapter<A> {
    inner: A,
    path: PathBuf,
    profile: WorkflowProfile,
    load_error: Option<String>,
    launch: Launcher,
}
impl<A: DeviceAdapter> WorkflowAdapter<A> {
    pub fn new(
        inner: A,
        dir: impl AsRef<Path>,
        launch: impl FnMut(&SavedAction) -> Result<()> + Send + 'static,
    ) -> Self {
        let path = dir.as_ref().join("workflows.json");
        let (profile, load_error) = match load(&path) {
            Ok(p) => (p, None),
            Err(e) => (
                WorkflowProfile {
                    version: 1,
                    actions: vec![],
                    scenes: vec![],
                },
                Some(e.to_string()),
            ),
        };
        Self {
            inner,
            path,
            profile,
            load_error,
            launch: Box::new(launch),
        }
    }
    fn save(&mut self, next: WorkflowProfile) -> Result<Option<f64>> {
        if self.load_error.is_some() {
            return Err(Invalid("原工作流配置损坏，保留原文件，禁止覆盖"));
        }
        if next.actions.len() > 100 || next.scenes.len() > 100 {
            return Err(Invalid("最多保存 100 个快捷操作和 100 个场景"));
        }
        settings::save(&self.path, serde_json::to_vec(&next)?)?;
        self.profile = next;
        Ok(None)
    }
    fn action(&mut self, id: &str) -> Result<()> {
        let action = single(
            self.profile.actions.iter().filter(|a| a.id == id),
            "快捷操作不存在",
        )?;
        (self.launch)(action)
    }
}

pub(crate) fn run_scene(
    scene: &SavedScene,
    mut execute: impl FnMut(&Command) -> Result<Option<f64>>,
) -> Result<Option<f64>> {
    let start = Instant::now();
    for (i, step) in scene.steps.iter().enumerate() {
        let result = if start.elapsed() > Duration::from_secs(12) {
            Err(Invalid("场景超过执行时间预算"))
        } else {
            execute(&Command {
                resource_id: step.resource_id.clone(),
                value: step.value,
                ..Command::new(&step.r#type)
            })
            .map(|_| ())
        };
        result.map_err(|e| Error::Scene {
            completed: i,
            total: scene.steps.len(),
            step: i + 1,
            source: Box::new(e),
        })?;
    }
    Ok(Some(scene.steps.len() as f64))
}
impl<A: DeviceAdapter> DeviceAdapter for WorkflowAdapter<A> {
    fn split(&mut self, part: Subsystem) -> Option<Box<dyn DeviceAdapter>> {
        self.inner.split(part)
    }
    fn scene(&self, id: &str) -> Result<Option<SavedScene>> {
        single(
            self.profile.scenes.iter().filter(|s| s.id == id),
            "场景不存在",
        )
        .map(|s| Some(s.clone()))
    }
    fn read_part(&mut self, part: Subsystem) -> Result<DeviceState> {
        if part == Subsystem::Workflow {
            return Ok(DeviceState {
                actions: self.profile.actions.clone(),
                scenes: self.profile.scenes.clone(),
                workflow_error: self.load_error.clone(),
                ..Default::default()
            });
        }
        self.inner.read_part(part)
    }
    fn read(&mut self) -> Result<DeviceState> {
        Ok(DeviceState {
            actions: self.profile.actions.clone(),
            scenes: self.profile.scenes.clone(),
            workflow_error: self.load_error.clone(),
            ..self.inner.read()?
        })
    }
    fn sample(&mut self) -> Option<Result<MetricsSnapshot>> {
        self.inner.sample().or_else(|| {
            Some(Ok(MetricsSnapshot {
                observed_at: now(),
                cpu_percent: None,
                memory_used: 0,
                memory_total: 0,
                receive_bytes_per_second: None,
                send_bytes_per_second: None,
                error: Some("不支持监控".into()),
            }))
        })
    }
    fn launch(&mut self, target: &str) -> Result<()> {
        self.inner.launch(target)
    }
    fn execute(&mut self, c: &Command) -> Result<Option<f64>> {
        let id = c.resource_id.as_deref().unwrap_or_default();
        match c.r#type.as_str() {
            "action.run" => {
                self.action(id)?;
                Ok(None)
            }
            "scene.run" => {
                let scene = self.scene(id)?.ok_or(Invalid("场景不存在"))?;
                run_scene(&scene, |step| self.execute(step))
            }
            "action.save" | "action.delete" => {
                let mut next = self.profile.clone();
                if c.r#type == "action.save" {
                    let a = c.action.as_ref().ok_or(Invalid("快捷操作参数无效"))?;
                    validate_action(a)?;
                    next.actions.retain(|item| item.id != a.id);
                    next.actions.push(a.clone());
                } else {
                    next.actions.retain(|item| item.id != id)
                }
                self.save(next)
            }
            "scene.save" | "scene.delete" => {
                let mut next = self.profile.clone();
                if c.r#type == "scene.save" {
                    let s = c
                        .scene
                        .as_ref()
                        .ok_or(Invalid("场景需要名称及 1–12 个动作"))?;
                    validate_scene(s)?;
                    next.scenes.retain(|item| item.id != s.id);
                    next.scenes.push(s.clone());
                } else {
                    next.scenes.retain(|item| item.id != id)
                }
                self.save(next)
            }
            _ => self.inner.execute(c),
        }
    }
}
