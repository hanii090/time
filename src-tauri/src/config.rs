// src-tauri/src/config.rs - Centralized configuration management

use std::env;

/// OAuth Configuration - Read from environment variables
pub struct OAuthConfig {
    pub redirect_uri: String,
    pub microsoft_scopes: String,
    pub google_scopes: String,
    pub code_expiration_seconds: i64,
}

impl OAuthConfig {
    pub fn new() -> Self {
        Self {
            redirect_uri: env::var("OAUTH_REDIRECT_URI")
                .unwrap_or_else(|_| "http://localhost:3000/callback".to_string()),
            microsoft_scopes: env::var("MICROSOFT_OAUTH_SCOPES")
                .unwrap_or_else(|_| "Calendars.Read offline_access".to_string()),
            google_scopes: env::var("GOOGLE_OAUTH_SCOPES")
                .unwrap_or_else(|_| "https://www.googleapis.com/auth/calendar.readonly".to_string()),
            code_expiration_seconds: env::var("OAUTH_CODE_EXPIRATION_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3600), // 1 hour default
        }
    }
}

/// Calendar Sync Configuration
pub struct CalendarSyncConfig {
    pub background_refresh_interval_minutes: u64,
    pub notification_check_interval_seconds: u64,
    pub rate_limit_seconds: u64,
}

impl CalendarSyncConfig {
    pub fn new() -> Self {
        Self {
            background_refresh_interval_minutes: env::var("CALENDAR_REFRESH_MINUTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(15), // 15 minutes default
            notification_check_interval_seconds: env::var("NOTIFICATION_CHECK_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60), // 1 minute default
            rate_limit_seconds: env::var("RATE_LIMIT_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(300), // 5 minutes default
        }
    }
}

/// Notification Configuration
pub struct NotificationConfig {
    pub enabled: bool,
    pub minutes_before: i32,
    pub quiet_hours_enabled: bool,
    pub quiet_hours_start: u32,
    pub quiet_hours_end: u32,
}

impl NotificationConfig {
    pub fn new() -> Self {
        Self {
            enabled: env::var("NOTIFICATIONS_ENABLED")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(true),
            minutes_before: env::var("NOTIFICATION_MINUTES_BEFORE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10),
            quiet_hours_enabled: env::var("QUIET_HOURS_ENABLED")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(true),
            quiet_hours_start: env::var("QUIET_HOURS_START")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(22), // 10 PM
            quiet_hours_end: env::var("QUIET_HOURS_END")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8), // 8 AM
        }
    }
}

/// Application Configuration - Main entry point
pub struct AppConfig {
    pub oauth: OAuthConfig,
    pub calendar_sync: CalendarSyncConfig,
    pub notifications: NotificationConfig,
}

impl AppConfig {
    pub fn new() -> Self {
        Self {
            oauth: OAuthConfig::new(),
            calendar_sync: CalendarSyncConfig::new(),
            notifications: NotificationConfig::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        let config = AppConfig::new();
        assert_eq!(config.oauth.code_expiration_seconds, 3600);
        assert_eq!(config.calendar_sync.background_refresh_interval_minutes, 15);
        assert_eq!(config.calendar_sync.notification_check_interval_seconds, 60);
    }

    #[test]
    fn test_oauth_config_defaults() {
        let config = OAuthConfig::new();
        assert!(config.redirect_uri.contains("localhost"));
        assert!(!config.microsoft_scopes.is_empty());
        assert!(!config.google_scopes.is_empty());
    }
}
