use crate::tray_format::TrayConfig;
use std::fs;
use std::path::PathBuf;

const TRAY_CONFIG_FILE: &str = "tray_config.json";

pub struct TrayConfigManager {
    config_dir: PathBuf,
}

impl TrayConfigManager {
    pub fn new() -> Self {
        let config_dir = Self::get_config_dir();
        fs::create_dir_all(&config_dir).ok();

        TrayConfigManager { config_dir }
    }

    fn get_config_dir() -> PathBuf {
        if let Some(home) = dirs_home() {
            home.join(".config").join("time-app")
        } else {
            PathBuf::from("./config")
        }
    }

    fn get_config_file(&self) -> PathBuf {
        self.config_dir.join(TRAY_CONFIG_FILE)
    }

    pub fn load(&self) -> TrayConfig {
        let path = self.get_config_file();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(config) = serde_json::from_str(&content) {
                return config;
            }
        }
        TrayConfig::default()
    }

    pub fn save(&self, config: &TrayConfig) -> Result<(), String> {
        let path = self.get_config_file();
        let json = serde_json::to_string_pretty(config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write config: {}", e))?;
        Ok(())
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
