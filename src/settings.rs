//! Paramètres de l'application (parametres.json, même format que la version C#).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    pub theme: String, // "Light" | "Dark"
    pub warn_days: i64,
    pub warn_km: i64,
    pub auto_backup: bool,
    pub backup_folder: Option<String>,
    pub start_with_windows: bool,
    pub check_updates_at_startup: bool,
    pub auto_install_updates: bool,
    pub reminders_enabled: bool,
    pub reminder_hour: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { theme: "Light".into(), warn_days: 30, warn_km: 1000, auto_backup: true, backup_folder: None,
               start_with_windows: false, check_updates_at_startup: true, auto_install_updates: false,
               reminders_enabled: false, reminder_hour: 9 }
    }
}

impl AppSettings {
    pub fn path_for(folder: &Path) -> PathBuf { folder.join("parametres.json") }

    pub fn load(folder: &Path) -> Self {
        std::fs::read_to_string(Self::path_for(folder)).ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        std::fs::write(Self::path_for(folder), serde_json::to_string_pretty(self).unwrap())
    }

    pub fn is_dark(&self) -> bool { self.theme == "Dark" }

    pub fn backup_dir(&self, data_folder: &Path) -> PathBuf {
        match self.backup_folder.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(p) => PathBuf::from(p),
            None => data_folder.join("sauvegardes"),
        }
    }
}
