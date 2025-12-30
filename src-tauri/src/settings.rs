use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const SETTINGS_FILE: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub use_12_hour: bool,
    pub show_seconds: bool,
}

impl AppSettings {
    pub fn default() -> Self {
        AppSettings {
            use_12_hour: true,
            show_seconds: false,
        }
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self::default()
    }
}

pub struct SettingsManager {
    config_dir: PathBuf,
}

impl SettingsManager {
    pub fn new() -> Self {
        let config_dir = Self::get_config_dir();
        fs::create_dir_all(&config_dir).ok();

        SettingsManager { config_dir }
    }

    fn get_config_dir() -> PathBuf {
        if let Some(home) = dirs_home() {
            home.join(".config").join("time-app")
        } else {
            PathBuf::from("./config")
        }
    }

    fn get_settings_file(&self) -> PathBuf {
        self.config_dir.join(SETTINGS_FILE)
    }

    pub fn load(&self) -> AppSettings {
        let path = self.get_settings_file();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(settings) = serde_json::from_str(&content) {
                return settings;
            }
        }
        AppSettings::default()
    }

    pub fn save(&self, settings: &AppSettings) -> Result<(), String> {
        let path = self.get_settings_file();
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write settings: {}", e))?;
        Ok(())
    }

    pub fn set_use_12_hour(&self, use_12_hour: bool) -> Result<AppSettings, String> {
        let mut settings = self.load();
        settings.use_12_hour = use_12_hour;
        self.save(&settings)?;
        Ok(settings)
    }

    pub fn set_show_seconds(&self, show_seconds: bool) -> Result<AppSettings, String> {
        let mut settings = self.load();
        settings.show_seconds = show_seconds;
        self.save(&settings)?;
        Ok(settings)
    }
}

fn dirs_home() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE").ok().map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").ok().map(PathBuf::from)
    }
}
