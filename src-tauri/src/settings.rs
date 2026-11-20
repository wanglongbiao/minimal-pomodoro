use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::i18n::{self, Lang};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LanguageSetting {
    System,
    Zh,
    En,
}

impl Default for LanguageSetting {
    fn default() -> Self {
        Self::System
    }
}

impl LanguageSetting {
    pub fn resolve(self) -> Lang {
        match self {
            Self::System => i18n::detect(),
            Self::Zh => Lang::Zh,
            Self::En => Lang::En,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub work_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub long_break_interval: u32,
    pub auto_switch: bool,
    pub primary_shortcut: String,
    pub skip_shortcut: String,
    pub language: LanguageSetting,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            work_minutes: 30,
            short_break_minutes: 5,
            long_break_minutes: 15,
            long_break_interval: 4,
            auto_switch: true,
            primary_shortcut: "Ctrl+Alt+P".to_string(),
            skip_shortcut: "Ctrl+Alt+Shift+P".to_string(),
            language: LanguageSetting::System,
        }
    }
}

impl Settings {
    pub fn validate(&self, lang: Lang) -> Result<(), String> {
        if !(1..=180).contains(&self.work_minutes) {
            return Err(lang.err_work_range().to_string());
        }
        if !(1..=60).contains(&self.short_break_minutes) {
            return Err(lang.err_short_break_range().to_string());
        }
        if !(1..=120).contains(&self.long_break_minutes) {
            return Err(lang.err_long_break_range().to_string());
        }
        if !(1..=12).contains(&self.long_break_interval) {
            return Err(lang.err_interval_range().to_string());
        }
        if self.primary_shortcut.trim().is_empty() || self.skip_shortcut.trim().is_empty() {
            return Err(lang.err_shortcuts_empty().to_string());
        }
        if self
            .primary_shortcut
            .eq_ignore_ascii_case(&self.skip_shortcut)
        {
            return Err(lang.err_shortcuts_same().to_string());
        }
        Ok(())
    }
}

pub fn parse_or_default(text: &str) -> Settings {
    serde_json::from_str(text).unwrap_or_default()
}

fn config_path(app: &AppHandle, lang: Lang) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| lang.err_config_dir(&e.to_string()))?;
    Ok(dir.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    let Ok(path) = config_path(app, crate::i18n::current()) else {
        return Settings::default();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    parse_or_default(&text)
}

pub fn save(app: &AppHandle, settings: &Settings, lang: Lang) -> Result<(), String> {
    let path = config_path(app, lang)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| lang.err_create_config_dir(&e.to_string()))?;
    }
    let text = serde_json::to_string_pretty(settings)
        .map_err(|e| lang.err_serialize_settings(&e.to_string()))?;
    fs::write(path, text).map_err(|e| lang.err_save_settings(&e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_product_requirements() {
        let s = Settings::default();
        assert_eq!(s.work_minutes, 30);
        assert_eq!(s.short_break_minutes, 5);
        assert_eq!(s.long_break_minutes, 15);
        assert_eq!(s.long_break_interval, 4);
        assert!(s.auto_switch);
        assert_eq!(s.primary_shortcut, "Ctrl+Alt+P");
        assert_eq!(s.skip_shortcut, "Ctrl+Alt+Shift+P");
        assert_eq!(s.language, LanguageSetting::System);
    }

    #[test]
    fn language_setting_resolves() {
        assert_eq!(LanguageSetting::Zh.resolve(), Lang::Zh);
        assert_eq!(LanguageSetting::En.resolve(), Lang::En);
        assert_eq!(LanguageSetting::System.resolve(), i18n::detect());
    }

    #[test]
    fn json_roundtrip() {
        let mut s = Settings::default();
        s.work_minutes = 25;
        s.auto_switch = false;
        s.language = LanguageSetting::En;
        let text = serde_json::to_string(&s).unwrap();
        assert_eq!(parse_or_default(&text), s);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let s = parse_or_default(r#"{"workMinutes": 25}"#);
        assert_eq!(s.work_minutes, 25);
        assert_eq!(s.short_break_minutes, Settings::default().short_break_minutes);
        assert_eq!(s.primary_shortcut, Settings::default().primary_shortcut);
        assert_eq!(s.language, LanguageSetting::System);
    }

    #[test]
    fn corrupt_json_falls_back_to_defaults() {
        assert_eq!(parse_or_default("not json"), Settings::default());
    }

    #[test]
    fn validates_duration_ranges() {
        let mut s = Settings::default();
        s.work_minutes = 0;
        assert!(s.validate(Lang::Zh).is_err());
        s.work_minutes = 30;
        s.long_break_interval = 0;
        assert!(s.validate(Lang::Zh).is_err());
        s.long_break_interval = 4;
        assert!(s.validate(Lang::Zh).is_ok());
    }

    #[test]
    fn rejects_identical_shortcuts() {
        let mut s = Settings::default();
        s.skip_shortcut = s.primary_shortcut.clone();
        assert!(s.validate(Lang::Zh).is_err());
    }
}
