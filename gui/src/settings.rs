use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub core_path: String,
    #[serde(default)]
    pub account_path: String,
}

fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", "warpscout-gui")
}

pub fn settings_file() -> Option<PathBuf> {
    project_dirs().map(|d| d.config_dir().join("settings.json"))
}

pub fn default_account_path() -> String {
    if let Some(dirs) = project_dirs() {
        return dirs
            .config_dir()
            .join("warpscout-account.json")
            .display()
            .to_string();
    }
    "warpscout-account.json".to_string()
}

impl Settings {
    pub fn load() -> Self {
        let mut settings = settings_file()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default();

        if settings.account_path.trim().is_empty() {
            settings.account_path = default_account_path();
        }
        let _ = crate::core::ensure_account_parent(settings.account_path.trim());
        settings
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(path) = settings_file() else {
            return Err("no config directory available on this system".to_string());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {}", parent.display(), e))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("failed to serialize settings: {}", e))?;
        fs::write(&path, json).map_err(|e| format!("failed to write {}: {}", path.display(), e))
    }
}
