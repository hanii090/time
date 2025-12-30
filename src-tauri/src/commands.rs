use tauri::State;
use crate::timezone::{TimeZoneManager, TimeZone, TimeInfo};
use crate::tray_format::TrayConfig;
use crate::tray_config::TrayConfigManager;
use crate::settings::{SettingsManager, AppSettings};
use crate::calendar::{CalendarSettings, CalendarSettingsManager, CalendarSourceConfig, CalendarEventDisplay, CalendarEvent};
use chrono::Utc;
use uuid::Uuid;

pub struct TimeZoneState(pub std::sync::Mutex<TimeZoneManager>);

#[tauri::command]
pub fn get_zones() -> Vec<TimeZone> {
    let manager = TimeZoneManager::new();
    manager.get_all_zones()
}

#[tauri::command]
pub fn add_zone(iana_name: String, display_name: String) -> Result<Vec<TimeZone>, String> {
    let mut manager = TimeZoneManager::new();
    manager.add_zone(iana_name, display_name)?;
    Ok(manager.get_all_zones())
}

#[tauri::command]
pub fn remove_zone(zone_id: String) -> Result<Vec<TimeZone>, String> {
    let mut manager = TimeZoneManager::new();
    manager.remove_zone(&zone_id)?;
    Ok(manager.get_all_zones())
}

#[tauri::command]
pub fn rename_zone(zone_id: String, new_name: String) -> Result<Vec<TimeZone>, String> {
    let mut manager = TimeZoneManager::new();
    manager.rename_zone(&zone_id, new_name)?;
    Ok(manager.get_all_zones())
}

#[tauri::command]
pub fn reorder_zones(zone_ids: Vec<String>) -> Result<Vec<TimeZone>, String> {
    let mut manager = TimeZoneManager::new();
    manager.reorder_zones(zone_ids)?;
    Ok(manager.get_all_zones())
}

#[tauri::command]
pub fn get_zone_time(zone_id: String, time_offset_hours: i32) -> Result<TimeInfo, String> {
    let manager = TimeZoneManager::new();
    manager.get_time_for_zone(&zone_id, time_offset_hours)
}

#[tauri::command]
pub fn get_local_time(time_offset_hours: i32) -> TimeInfo {
    let manager = TimeZoneManager::new();
    manager.get_local_time(time_offset_hours)
}

#[tauri::command]
pub fn get_tray_config() -> TrayConfig {
    let manager = TrayConfigManager::new();
    manager.load()
}

#[tauri::command]
pub fn set_tray_config(config: TrayConfig) -> Result<TrayConfig, String> {
    let manager = TrayConfigManager::new();
    manager.save(&config)?;
    Ok(manager.load())
}

#[tauri::command]
pub fn get_app_settings() -> AppSettings {
    let manager = SettingsManager::new();
    manager.load()
}

#[tauri::command]
pub fn set_app_settings(settings: AppSettings) -> Result<AppSettings, String> {
    let manager = SettingsManager::new();
    manager.save(&settings)?;
    Ok(manager.load())
}

#[tauri::command]
pub fn set_use_12_hour(use_12_hour: bool) -> Result<AppSettings, String> {
    let manager = SettingsManager::new();
    manager.set_use_12_hour(use_12_hour)
}

#[tauri::command]
pub fn set_show_seconds(show_seconds: bool) -> Result<AppSettings, String> {
    let manager = SettingsManager::new();
    manager.set_show_seconds(show_seconds)
}

// Calendar commands

#[tauri::command]
pub fn get_calendar_settings() -> CalendarSettings {
    let manager = CalendarSettingsManager::new();
    manager.load()
}

#[tauri::command]
pub fn set_calendar_enabled(enabled: bool) -> Result<CalendarSettings, String> {
    let manager = CalendarSettingsManager::new();
    let mut settings = manager.load();
    settings.enabled = enabled;
    manager.save(&settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn add_calendar_source(
    source_type: String,
    name: String,
) -> Result<CalendarSettings, String> {
    let manager = CalendarSettingsManager::new();
    let source = CalendarSourceConfig {
        id: Uuid::new_v4().to_string(),
        source_type,
        name,
        is_active: true,
        last_sync: None,
    };
    manager.add_source(source)
}

#[tauri::command]
pub fn remove_calendar_source(source_id: String) -> Result<CalendarSettings, String> {
    let manager = CalendarSettingsManager::new();
    manager.remove_source(&source_id)
}

#[tauri::command]
pub fn toggle_calendar_source(source_id: String, is_active: bool) -> Result<CalendarSettings, String> {
    let manager = CalendarSettingsManager::new();
    manager.toggle_source(&source_id, is_active)
}

#[tauri::command]
pub fn get_microsoft_auth_url(client_id: String) -> String {
    use crate::oauth::OAuthCodeFlow;
    
    let flow = OAuthCodeFlow::new_microsoft(client_id, "".to_string());
    let state = Uuid::new_v4().to_string();
    flow.get_auth_url(&state)
}

#[tauri::command]
pub fn get_google_auth_url(client_id: String) -> String {
    use crate::oauth::OAuthCodeFlow;
    
    let flow = OAuthCodeFlow::new_google(client_id, "".to_string());
    let state = Uuid::new_v4().to_string();
    flow.get_auth_url(&state)
}

#[tauri::command]
pub fn get_local_ics_calendars() -> Result<Vec<String>, String> {
    use std::fs;
    use std::path::Path;
    
    let home_dir = if cfg!(target_os = "windows") {
        std::env::var("USERPROFILE").ok()
    } else {
        std::env::var("HOME").ok()
    };

    let mut calendars = Vec::new();

    if let Some(home) = home_dir {
        let calendar_paths = vec![
            format!("{}/.local/share/evolution/calendar/", home),
            format!("{}/AppData/Local/Evolution/calendar/", home),
        ];

        for path in calendar_paths {
            if let Ok(entries) = fs::read_dir(&path) {
                for entry in entries.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.ends_with(".ics") {
                            calendars.push(entry.path().to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
    }

    Ok(calendars)
}

// OAuth Callback Handlers

#[tauri::command]
pub async fn exchange_oauth_code(
    code: String,
    provider: String,
    client_id: String,
    client_secret: String,
) -> Result<String, String> {
    use crate::oauth::{OAuthCodeFlow, TokenProvider};
    
    let oauth_flow = match provider.as_str() {
        "microsoft" => OAuthCodeFlow::new_microsoft(client_id, client_secret),
        "google" => OAuthCodeFlow::new_google(client_id, client_secret),
        _ => return Err("Unknown provider".to_string()),
    };

    // Exchange code for token
    let token = oauth_flow.exchange_code(&code).await?;

    // Store token
    let provider_instance = TokenProvider::new();
    provider_instance.store_token(&provider, &token)?;

    // Update calendar settings with sync time
    let settings_manager = CalendarSettingsManager::new();
    settings_manager.update_last_sync(&provider)?;

    Ok(format!("Successfully authenticated with {}", provider))
}

#[tauri::command]
pub async fn refresh_oauth_token(provider: String) -> Result<String, String> {
    use crate::oauth::{OAuthCodeFlow, TokenProvider};
    use crate::calendar::TokenManager;

    let token_manager = TokenManager::new();
    let token = token_manager.load_token(&provider)?;

    match token {
        Some(stored_token) => {
            if let Some(refresh_token) = stored_token.refresh_token {
                // We don't have client_secret here, so refresh would fail
                // In production, store client_secret encrypted or get from secure config
                Err("Token refresh requires client credentials. Re-authenticate with your calendar provider.".to_string())
            } else {
                Err("No refresh token available. Please re-authenticate.".to_string())
            }
        }
        None => Err("No token found for this provider".to_string()),
    }
}

#[tauri::command]
pub fn check_token_saved(provider: String) -> Result<bool, String> {
    use crate::calendar::TokenManager;
    
    let token_manager = TokenManager::new();
    match token_manager.load_token(&provider) {
        Ok(Some(_)) => Ok(true),
        Ok(None) => Ok(false),
        Err(e) => Err(e),
    }
}

#[tauri::command]
pub fn disconnect_calendar(source_id: String) -> Result<CalendarSettings, String> {
    use crate::calendar::TokenManager;
    
    // Delete the token
    let token_manager = TokenManager::new();
    token_manager.delete_token(&source_id)?;

    // Remove from settings
    let settings_manager = CalendarSettingsManager::new();
    settings_manager.remove_source(&source_id)
}

#[tauri::command]
pub async fn manual_refresh_calendars() -> Result<(), String> {
    crate::background::refresh_all_calendars().await
}
#[tauri::command]
pub fn get_notification_settings() -> Result<crate::notifications::NotificationSettings, String> {
    Ok(crate::notifications::load_notification_settings())
}

#[tauri::command]
pub fn set_notification_settings(settings: crate::notifications::NotificationSettings) -> Result<(), String> {
    crate::notifications::save_notification_settings(&settings)
}

#[tauri::command]
pub async fn check_and_notify_events() -> Result<(), String> {
    crate::notifications::check_and_notify_events().await
}

#[tauri::command]
pub fn get_calendar_events(source_id: String, source_type: String) -> Result<Vec<CalendarEvent>, String> {
    use crate::calendar_provider::load_cached_events;
    
    // Try to load cached events from the specified source
    load_cached_events(&source_id)
}

// License commands

#[tauri::command]
pub async fn activate_license(license_key: String) -> Result<String, String> {
    let manager = crate::license::LicenseManager::new();
    match manager.activate_license(&license_key).await {
        Ok(license) => {
            Ok(format!("License activated successfully for {}", license.email))
        }
        Err(e) => Err(format!("Failed to activate license: {}", e)),
    }
}

#[tauri::command]
pub async fn get_license_state() -> Result<String, String> {
    let manager = crate::license::LicenseManager::new();
    match manager.get_license_state().await {
        Ok(state) => {
            let state_str = match state {
                crate::license::LicenseState::Valid => "valid",
                crate::license::LicenseState::Invalid => "invalid",
                crate::license::LicenseState::Expired => "expired",
                crate::license::LicenseState::OfflineGrace => "offline_grace",
                crate::license::LicenseState::Revoked => "revoked",
                crate::license::LicenseState::NoLicense => "no_license",
            };
            Ok(state_str.to_string())
        }
        Err(e) => Err(format!("Failed to get license state: {}", e)),
    }
}

#[tauri::command]
pub async fn revalidate_license() -> Result<String, String> {
    let manager = crate::license::LicenseManager::new();
    match manager.revalidate_license().await {
        Ok(_) => Ok("License revalidation completed".to_string()),
        Err(e) => Err(format!("Revalidation failed: {}", e)),
    }
}

#[tauri::command]
pub fn delete_license() -> Result<String, String> {
    let manager = crate::license::LicenseManager::new();
    match manager.delete_license() {
        Ok(_) => Ok("License deleted".to_string()),
        Err(e) => Err(format!("Failed to delete license: {}", e)),
    }
}
