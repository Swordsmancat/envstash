use crate::models::{LocalSettings, ScanResult};
use anyhow::Result;
use std::fs;
use std::path::PathBuf;

pub fn app_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("envstash")
}

pub fn settings_file_path() -> PathBuf {
    app_data_dir().join("local-settings.json")
}

pub fn draft_file_path() -> PathBuf {
    app_data_dir().join("draft.json")
}

pub fn backup_root_dir() -> PathBuf {
    app_data_dir().join("backups")
}

pub fn load_draft() -> Option<ScanResult> {
    let path = draft_file_path();
    let content = fs::read_to_string(&path).ok()?;
    serde_json::from_str::<ScanResult>(&content).ok()
}

pub fn save_draft(draft: &ScanResult) -> Result<()> {
    let dir = app_data_dir();
    fs::create_dir_all(&dir)?;
    let json = serde_json::to_string(draft)?;
    fs::write(draft_file_path(), json)?;
    Ok(())
}

pub fn clear_draft() -> Result<()> {
    let path = draft_file_path();
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn load_settings() -> LocalSettings {
    let path = settings_file_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(settings) = serde_json::from_str::<LocalSettings>(&content) {
            return settings;
        }
    }
    LocalSettings::default()
}

pub fn save_settings(settings: &LocalSettings) -> Result<()> {
    let dir = app_data_dir();
    fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(settings)?;
    fs::write(settings_file_path(), json)?;
    Ok(())
}
