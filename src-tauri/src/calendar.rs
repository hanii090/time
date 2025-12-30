use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

/// Represents a calendar event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub description: String,
    pub start_time: String,  // ISO 8601
    pub end_time: String,    // ISO 8601
    pub timezone: String,
    pub is_all_day: bool,
    pub calendar_id: String,
    pub calendar_name: String,
}

/// Calendar event with additional UI metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEventDisplay {
    pub id: String,
    pub title: String,
    pub description: String,
    pub start_time: String,
    pub end_time: String,
    pub timezone: String,
    pub is_all_day: bool,
    pub calendar_id: String,
    pub calendar_name: String,
    pub duration_minutes: i32,
    pub progress_percent: f32,  // 0-100, for ongoing events
    pub is_ongoing: bool,
    pub is_upcoming: bool,
    pub meeting_link: Option<String>,
}

/// Supported calendar sources
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CalendarSource {
    MicrosoftOutlook,
    GoogleCalendar,
    LocalIcs,
}

/// Calendar integration settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarSettings {
    pub enabled: bool,
    pub sources: Vec<CalendarSourceConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarSourceConfig {
    pub id: String,
    pub source_type: String,  // "microsoft", "google", "local_ics"
    pub name: String,
    pub is_active: bool,
    pub last_sync: Option<String>,  // ISO 8601
}

/// OAuth token structure (encrypted at rest)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: String,  // ISO 8601
    pub token_type: String,
}

/// Calendar cache entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarCache {
    pub events: Vec<CalendarEvent>,
    pub last_sync: String,  // ISO 8601
    pub calendar_id: String,
}

impl CalendarSettings {
    pub fn default() -> Self {
        CalendarSettings {
            enabled: false,
            sources: Vec::new(),
        }
    }
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self::default()
    }
}

/// Encryption utilities for storing tokens safely
pub struct TokenEncryption;

impl TokenEncryption {
    /// Simple encryption using base64 + a basic XOR with a derived key
    /// For production, use a more robust solution
    pub fn encrypt(data: &str, key: &[u8]) -> Result<String, String> {
        let key_hash = Self::derive_key(key);
        let bytes = data.as_bytes();
        
        let encrypted: Vec<u8> = bytes
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ key_hash[i % key_hash.len()])
            .collect();
        
        Ok(base64::encode(&encrypted))
    }

    pub fn decrypt(encrypted_data: &str, key: &[u8]) -> Result<String, String> {
        let key_hash = Self::derive_key(key);
        let bytes = base64::decode(encrypted_data)
            .map_err(|e| format!("Failed to decode: {}", e))?;
        
        let decrypted: Vec<u8> = bytes
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ key_hash[i % key_hash.len()])
            .collect();
        
        String::from_utf8(decrypted)
            .map_err(|e| format!("Failed to decode string: {}", e))
    }

    fn derive_key(seed: &[u8]) -> Vec<u8> {
        use ring::digest;
        let digest = digest::digest(&digest::SHA256, seed);
        digest.as_ref().to_vec()
    }
}

/// Settings manager for calendar configuration
pub struct CalendarSettingsManager {
    config_dir: PathBuf,
}

impl CalendarSettingsManager {
    pub fn new() -> Self {
        let config_dir = Self::get_config_dir();
        fs::create_dir_all(&config_dir).ok();

        CalendarSettingsManager { config_dir }
    }

    fn get_config_dir() -> PathBuf {
        if let Some(home) = dirs::home_dir() {
            home.join(".config").join("time-app")
        } else {
            PathBuf::from("./config")
        }
    }

    fn get_settings_file(&self) -> PathBuf {
        self.config_dir.join("calendar_settings.json")
    }

    pub fn load(&self) -> CalendarSettings {
        let path = self.get_settings_file();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(settings) = serde_json::from_str(&content) {
                return settings;
            }
        }
        CalendarSettings::default()
    }

    pub fn save(&self, settings: &CalendarSettings) -> Result<(), String> {
        let path = self.get_settings_file();
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize: {}", e))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write: {}", e))?;
        Ok(())
    }

    pub fn add_source(&self, source: CalendarSourceConfig) -> Result<CalendarSettings, String> {
        let mut settings = self.load();
        settings.sources.push(source);
        self.save(&settings)?;
        Ok(settings)
    }

    pub fn remove_source(&self, source_id: &str) -> Result<CalendarSettings, String> {
        let mut settings = self.load();
        settings.sources.retain(|s| s.id != source_id);
        self.save(&settings)?;
        Ok(settings)
    }

    pub fn toggle_source(&self, source_id: &str, is_active: bool) -> Result<CalendarSettings, String> {
        let mut settings = self.load();
        if let Some(source) = settings.sources.iter_mut().find(|s| s.id == source_id) {
            source.is_active = is_active;
        }
        self.save(&settings)?;
        Ok(settings)
    }

    pub fn update_last_sync(&self, source_id: &str) -> Result<(), String> {
        let mut settings = self.load();
        if let Some(source) = settings.sources.iter_mut().find(|s| s.id == source_id) {
            source.last_sync = Some(Utc::now().to_rfc3339());
        }
        self.save(&settings)?;
        Ok(())
    }
}

/// Token manager for secure storage
pub struct TokenManager {
    config_dir: PathBuf,
}

impl TokenManager {
    pub fn new() -> Self {
        let config_dir = Self::get_config_dir();
        fs::create_dir_all(&config_dir).ok();

        TokenManager { config_dir }
    }

    fn get_config_dir() -> PathBuf {
        if let Some(home) = dirs::home_dir() {
            home.join(".config").join("time-app").join("tokens")
        } else {
            PathBuf::from("./config/tokens")
        }
    }

    fn get_token_file(&self, source_id: &str) -> PathBuf {
        self.config_dir.join(format!("{}.token", source_id))
    }

    pub fn get_master_key(&self) -> Vec<u8> {
        // Derive from machine-specific identifier
        #[cfg(target_os = "windows")]
        {
            // Use Windows registry SID or hostname as base
            let hostname = hostname::get()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            hostname.as_bytes().to_vec()
        }
        #[cfg(not(target_os = "windows"))]
        {
            let hostname = hostname::get()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            hostname.as_bytes().to_vec()
        }
    }

    pub fn save_token(&self, source_id: &str, token: &OAuthToken) -> Result<(), String> {
        let json = serde_json::to_string(token)
            .map_err(|e| format!("Failed to serialize token: {}", e))?;
        
        let key = self.get_master_key();
        let encrypted = TokenEncryption::encrypt(&json, &key)?;
        
        let path = self.get_token_file(source_id);
        fs::write(&path, encrypted).map_err(|e| format!("Failed to write token: {}", e))?;
        Ok(())
    }

    pub fn load_token(&self, source_id: &str) -> Result<Option<OAuthToken>, String> {
        let path = self.get_token_file(source_id);
        if !path.exists() {
            return Ok(None);
        }

        let encrypted = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read token: {}", e))?;
        
        let key = self.get_master_key();
        let decrypted = TokenEncryption::decrypt(&encrypted, &key)?;
        
        let token = serde_json::from_str(&decrypted)
            .map_err(|e| format!("Failed to deserialize token: {}", e))?;
        Ok(Some(token))
    }

    pub fn delete_token(&self, source_id: &str) -> Result<(), String> {
        let path = self.get_token_file(source_id);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("Failed to delete token: {}", e))?;
        }
        Ok(())
    }
}

/// Event cache manager
pub struct EventCacheManager {
    cache_dir: PathBuf,
}

impl EventCacheManager {
    pub fn new() -> Self {
        let cache_dir = Self::get_cache_dir();
        fs::create_dir_all(&cache_dir).ok();

        EventCacheManager { cache_dir }
    }

    fn get_cache_dir() -> PathBuf {
        if let Some(home) = dirs::home_dir() {
            home.join(".config").join("time-app").join("cache")
        } else {
            PathBuf::from("./config/cache")
        }
    }

    fn get_cache_file(&self, calendar_id: &str) -> PathBuf {
        self.cache_dir.join(format!("{}.cache.json", calendar_id))
    }

    pub fn save_events(&self, calendar_id: &str, events: &[CalendarEvent]) -> Result<(), String> {
        let cache = CalendarCache {
            events: events.to_vec(),
            last_sync: Utc::now().to_rfc3339(),
            calendar_id: calendar_id.to_string(),
        };

        let json = serde_json::to_string_pretty(&cache)
            .map_err(|e| format!("Failed to serialize cache: {}", e))?;
        
        let path = self.get_cache_file(calendar_id);
        fs::write(&path, json).map_err(|e| format!("Failed to write cache: {}", e))?;
        Ok(())
    }

    pub fn load_events(&self, calendar_id: &str) -> Result<Option<CalendarCache>, String> {
        let path = self.get_cache_file(calendar_id);
        if !path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read cache: {}", e))?;
        
        let cache = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to deserialize cache: {}", e))?;
        Ok(Some(cache))
    }

    pub fn clear_cache(&self, calendar_id: &str) -> Result<(), String> {
        let path = self.get_cache_file(calendar_id);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("Failed to delete cache: {}", e))?;
        }
        Ok(())
    }
}
