use crate::{Error, Result, settings};
use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "ui-settings.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UiSettings {
    pub version: u32,
    pub language: Option<String>,
    pub theme: Option<String>,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            version: 1,
            language: None,
            theme: None,
        }
    }
}

impl UiSettings {
    fn validate(&self) -> Result<()> {
        if self.version != 1
            || !matches!(self.language.as_deref(), None | Some("zh-CN" | "en"))
            || !matches!(self.theme.as_deref(), None | Some("dark" | "light"))
        {
            return Err(Error::Invalid("界面设置无效"));
        }
        Ok(())
    }

    pub fn load(dir: &Path) -> Self {
        let loaded = settings::load::<Self>(&dir.join(FILE)).and_then(|value| {
            let value = value.unwrap_or_default();
            value.validate()?;
            Ok(value)
        });
        loaded.unwrap_or_else(|error| {
            eprintln!("Failed to load {FILE}: {error}");
            Self::default()
        })
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        self.validate()?;
        settings::save(&dir.join(FILE), serde_json::to_vec_pretty(self)?)
    }
}

pub fn effective_language(settings: &UiSettings, system_ui_language: &str) -> &'static str {
    let system_is_chinese = system_ui_language
        .get(..2)
        .is_some_and(|s| s.eq_ignore_ascii_case("zh"));
    match settings.language.as_deref() {
        Some("zh-CN") => "zh-CN",
        None if system_is_chinese => "zh-CN",
        _ => "en",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::fs;

    #[test]
    fn defaults_and_atomic_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("new");
        let defaults = UiSettings::default();
        assert_eq!(UiSettings::load(&dir), defaults);
        assert!(!dir.exists());
        assert_eq!(
            serde_json::to_value(&defaults).unwrap(),
            json!({"Version":1,"Language":null,"Theme":null})
        );
        for (language, theme) in [("zh-CN", "dark"), ("en", "light")] {
            let value = UiSettings {
                version: 1,
                language: Some(language.into()),
                theme: Some(theme.into()),
            };
            value.save(&dir).unwrap();
            assert_eq!(UiSettings::load(&dir), value);
            let stored: Value = serde_json::from_slice(&fs::read(dir.join(FILE)).unwrap()).unwrap();
            assert_eq!(
                stored,
                json!({"Version":1,"Language":language,"Theme":theme})
            );
        }
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }

    #[test]
    fn invalid_preferences_never_replace_a_file() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE);
        for bad in [
            r#"{"Version":2,"Language":"en"}"#,
            r#"{"Version":1,"Language":"fr","Theme":"dark"}"#,
            r#"{"Version":1,"Theme":"auto","Language":"en"}"#,
            "{",
            "null",
        ] {
            fs::write(&file, bad).unwrap();
            assert_eq!(UiSettings::load(temp.path()), UiSettings::default());
            if let Ok(value) = serde_json::from_str::<UiSettings>(bad) {
                assert!(value.save(temp.path()).is_err());
            }
            assert_eq!(fs::read_to_string(&file).unwrap(), bad);
        }
    }

    #[test]
    fn language_follows_windows_unless_overridden() {
        let mut value = UiSettings::default();
        for system in ["zh", "zh-TW", "ZH-Hans"] {
            assert_eq!(effective_language(&value, system), "zh-CN");
        }
        for system in ["", "fr-FR", "en-US"] {
            assert_eq!(effective_language(&value, system), "en");
        }
        value.language = Some("en".into());
        assert_eq!(effective_language(&value, "zh-CN"), "en");
        value.language = Some("zh-CN".into());
        assert_eq!(effective_language(&value, "en-US"), "zh-CN");
    }
}
