//! Window layouts, shared JSON persistence and one-time legacy migration.
use crate::{Error, Result, model::WindowSettings};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub(crate) fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(data) => Ok(Some(serde_json::from_slice(
            data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data),
        )?)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
pub(crate) fn save(path: &Path, data: Vec<u8>) -> Result<()> {
    publish(path, data, true)
}

/// A hard link publishes the complete temporary file atomically without replacing a winner.
pub(crate) fn publish(path: &Path, data: Vec<u8>, replace: bool) -> Result<()> {
    let dir = path.parent().ok_or(Error::Invalid("无效配置路径"))?;
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{}.tmp", Uuid::new_v4().simple()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = file.write_all(&data);
    drop(file);
    let result = result.and_then(|_| {
        if replace {
            fs::rename(&tmp, path)
        } else {
            fs::hard_link(&tmp, path)
        }
    });
    if !replace || result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(Into::into)
}

/// Copy only top-level JSON into a new DeckHand directory. Migration is best effort.
pub fn migrate_legacy_data(target: &Path) -> &Path {
    let Some(parent) = target.parent() else {
        return target;
    };
    let legacy = parent.join("DeskControl");
    if target.exists() || !legacy.is_dir() {
        return target;
    }
    let stage = parent.join(format!("DeckHand.migrating-{}", Uuid::new_v4().simple()));
    if fs::create_dir(&stage).is_err() {
        return target;
    }
    let migrate = || -> std::io::Result<()> {
        for entry in fs::read_dir(legacy)? {
            let entry = entry?;
            if entry.file_type()?.is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|v| v.eq_ignore_ascii_case("json"))
            {
                fs::copy(entry.path(), stage.join(entry.file_name()))?;
            }
        }
        fs::rename(&stage, target)
    };
    if migrate().is_err() {
        let _ = fs::remove_dir_all(stage);
    }
    target
}

fn validate(s: &WindowSettings) -> Result<()> {
    if s.version != 1
        || !s.left.is_finite()
        || !s.top.is_finite()
        || !(380.0..=16000.).contains(&s.width)
        || !(360.0..=16000.).contains(&s.height)
        || !(0..=5).contains(&s.page)
        || !(0..=5).contains(&s.zone)
    {
        return Err(Error::Invalid("窗口配置无效或版本不兼容"));
    }
    Ok(())
}

/// One independent layout. Use "main" for window.json.
pub struct ConfigurationStore {
    path: Option<PathBuf>,
    load_error: Option<Error>,
}
impl ConfigurationStore {
    pub fn new(dir: impl AsRef<Path>, key: &str) -> Self {
        let path = if key == "main" {
            Some(dir.as_ref().join("window.json"))
        } else if key.len() <= 40 && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
            Some(dir.as_ref().join(format!("window-{key}.json")))
        } else {
            None
        };
        Self {
            path,
            load_error: None,
        }
    }
    fn path(&self) -> Result<&Path> {
        self.path.as_deref().ok_or(Error::Invalid("无效窗口标识"))
    }
    pub fn load_error(&self) -> Option<&Error> {
        self.load_error.as_ref()
    }
    /// Custom defaults apply only to missing files.
    pub fn load(&mut self, defaults: Option<WindowSettings>) -> WindowSettings {
        match self.path().and_then(load).and_then(|value| match value {
            Some(s) => {
                validate(&s)?;
                Ok(s)
            }
            None => Ok(defaults.unwrap_or_default()),
        }) {
            Ok(s) => s,
            Err(e) => {
                self.load_error = Some(e);
                WindowSettings::default()
            }
        }
    }
    pub fn save(&self, s: &WindowSettings) -> Result<()> {
        if self.load_error.is_some() {
            return Err(Error::Invalid(
                "原配置损坏或版本不兼容，已保留原文件；请先备份并移开该文件",
            ));
        }
        validate(s)?;
        save(self.path()?, serde_json::to_vec(s)?)
    }
}
