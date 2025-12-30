use crate::calendar::{CalendarSettingsManager, EventCacheManager, CalendarEvent};
use crate::calendar_provider::{MicrosoftGraphProvider, GoogleCalendarProvider, LocalIcsProvider};
use crate::calendar::TokenManager;
use crate::config::CalendarSyncConfig;
use chrono::{Utc, Duration};
use std::sync::Mutex;
use once_cell::sync::Lazy;
use std::time::{SystemTime, UNIX_EPOCH};

static LAST_REFRESH: Lazy<Mutex<std::collections::HashMap<String, i64>>> = 
    Lazy::new(|| Mutex::new(std::collections::HashMap::new()));

/// Start background calendar refresh task
pub fn start_background_refresh() {
    let config = CalendarSyncConfig::new();
    let refresh_interval = config.background_refresh_interval_minutes;
    let notification_interval = config.notification_check_interval_seconds;

    // Spawn calendar refresh task (configurable interval)
    tokio::spawn(async move {
        loop {
            // Refresh every N minutes (configurable)
            tokio::time::sleep(tokio::time::Duration::from_secs(refresh_interval * 60)).await;
            
            if let Err(e) = refresh_all_calendars().await {
                eprintln!("Background calendar refresh failed: {}", e);
            }
        }
    });

    // Spawn notification check task (configurable interval)
    tokio::spawn(async move {
        loop {
            // Check notifications every N seconds (configurable)
            tokio::time::sleep(tokio::time::Duration::from_secs(notification_interval)).await;
            
            if let Err(e) = crate::notifications::check_and_notify_events().await {
                eprintln!("Notification check failed: {}", e);
            }
            
            // Cleanup old notifications
            crate::notifications::cleanup_old_notifications();
        }
    });
}

/// Refresh all calendar sources
pub async fn refresh_all_calendars() -> Result<(), String> {
    let settings_manager = CalendarSettingsManager::new();
    let settings = settings_manager.load();

    if !settings.enabled {
        return Ok(());
    }

    for source in settings.sources.iter().filter(|s| s.is_active) {
        if should_refresh(&source.id)? {
            match refresh_calendar(&source.id, &source.source_type).await {
                Ok(_) => {
                    let _ = settings_manager.update_last_sync(&source.id);
                    update_refresh_time(&source.id)?;
                }
                Err(e) => {
                    eprintln!("Failed to refresh calendar {}: {}", source.id, e);
                }
            }
        }
    }

    Ok(())
}

/// Check if calendar source should be refreshed (rate limiting)
fn should_refresh(source_id: &str) -> Result<bool, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("System time error: {}", e))?
        .as_secs() as i64;

    let mut last_refresh = LAST_REFRESH.lock().map_err(|e| format!("Lock error: {}", e))?;
    
    if let Some(&last_time) = last_refresh.get(source_id) {
        // Refresh every 5 minutes minimum (rate limiting)
        if now - last_time < 5 * 60 {
            return Ok(false);
        }
    }

    Ok(true)
}

/// Update last refresh time for a source
fn update_refresh_time(source_id: &str) -> Result<(), String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("System time error: {}", e))?
        .as_secs() as i64;

    let mut last_refresh = LAST_REFRESH.lock().map_err(|e| format!("Lock error: {}", e))?;
    last_refresh.insert(source_id.to_string(), now);

    Ok(())
}

/// Refresh a single calendar source
async fn refresh_calendar(source_id: &str, source_type: &str) -> Result<Vec<CalendarEvent>, String> {
    let token_manager = TokenManager::new();
    let cache_manager = EventCacheManager::new();

    // Get time range for events (30 days from now)
    let now = Utc::now();
    let end_time = now + Duration::days(30);

    match source_type {
        "microsoft" => {
            let token = token_manager.load_token(source_id)?;
            match token {
                Some(oauth_token) => {
                    let events = MicrosoftGraphProvider::fetch_events(
                        &oauth_token.access_token,
                        now,
                        end_time,
                    ).await?;
                    
                    cache_manager.save_events(source_id, &events)?;
                    Ok(events)
                }
                None => Err("No token found for Microsoft calendar".to_string()),
            }
        }
        "google" => {
            let token = token_manager.load_token(source_id)?;
            match token {
                Some(oauth_token) => {
                    let events = GoogleCalendarProvider::fetch_events(
                        &oauth_token.access_token,
                        now,
                        end_time,
                    ).await?;
                    
                    cache_manager.save_events(source_id, &events)?;
                    Ok(events)
                }
                None => Err("No token found for Google calendar".to_string()),
            }
        }
        "local_ics" => {
            // For local ICS, the path is stored in source_id
            match LocalIcsProvider::load_from_file(source_id) {
                Ok(events) => {
                    cache_manager.save_events(source_id, &events)?;
                    Ok(events)
                }
                Err(e) => Err(format!("Failed to load ICS file: {}", e)),
            }
        }
        _ => Err(format!("Unknown calendar source type: {}", source_type)),
    }
}

/// Manually refresh a calendar (called from UI)
pub async fn manual_refresh_calendar(source_id: String, source_type: String) -> Result<(), String> {
    update_refresh_time(&source_id)?;
    refresh_calendar(&source_id, &source_type).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiting() {
        let source_id = "test_source";
        
        // First refresh should be allowed
        assert!(should_refresh(source_id).unwrap());
        update_refresh_time(source_id).unwrap();
        
        // Immediate refresh should be blocked
        assert!(!should_refresh(source_id).unwrap());
    }
}
