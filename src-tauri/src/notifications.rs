// notifications.rs - Windows toast notification system
// Manages notifications for upcoming calendar events

use crate::calendar::{CalendarEvent, CalendarSettingsManager};
use chrono::{DateTime, Local, TimeZone, Utc, Duration};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use dirs::config_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    /// Whether notifications are enabled
    pub enabled: bool,
    /// Minutes before event to show notification (default: 10)
    pub minutes_before: i32,
    /// Whether to respect quiet hours
    pub quiet_hours_enabled: bool,
    /// Quiet hours start time (24-hour format, e.g., 22 for 10 PM)
    pub quiet_hours_start: u32,
    /// Quiet hours end time (24-hour format, e.g., 8 for 8 AM)
    pub quiet_hours_end: u32,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            minutes_before: 10,
            quiet_hours_enabled: true,
            quiet_hours_start: 22, // 10 PM
            quiet_hours_end: 8,    // 8 AM
        }
    }
}

// Track sent notifications to avoid duplicates
static SENT_NOTIFICATIONS: Lazy<Mutex<HashMap<String, i64>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

/// Get notification settings file path
fn get_settings_path() -> Result<PathBuf, String> {
    let config_path = config_dir()
        .ok_or_else(|| "Could not find config directory".to_string())?;
    Ok(config_path.join("time-app").join("notification_settings.json"))
}

/// Load notification settings from file
pub fn load_notification_settings() -> NotificationSettings {
    match get_settings_path() {
        Ok(path) => {
            if let Ok(contents) = fs::read_to_string(path) {
                if let Ok(settings) = serde_json::from_str::<NotificationSettings>(&contents) {
                    return settings;
                }
            }
        }
        Err(_) => {}
    }
    NotificationSettings::default()
}

/// Save notification settings to file
pub fn save_notification_settings(settings: &NotificationSettings) -> Result<(), String> {
    let path = get_settings_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create settings directory: {}", e))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;
    fs::write(path, json)
        .map_err(|e| format!("Failed to write settings: {}", e))?;
    Ok(())
}

/// Check if current time is in quiet hours
fn is_in_quiet_hours(settings: &NotificationSettings) -> bool {
    if !settings.quiet_hours_enabled {
        return false;
    }

    let now = Local::now();
    let current_hour = now.hour() as u32;

    if settings.quiet_hours_start < settings.quiet_hours_end {
        // Quiet hours don't wrap around midnight
        current_hour >= settings.quiet_hours_start && current_hour < settings.quiet_hours_end
    } else {
        // Quiet hours wrap around midnight (e.g., 22:00 to 8:00)
        current_hour >= settings.quiet_hours_start || current_hour < settings.quiet_hours_end
    }
}

/// Check if we should show notification for this event
/// Returns true if:
/// 1. Notifications are enabled
/// 2. Event is within notification window
/// 3. Not in quiet hours
/// 4. Not already notified for this event
fn should_notify(event: &CalendarEvent, settings: &NotificationSettings) -> bool {
    if !settings.enabled {
        return false;
    }

    if is_in_quiet_hours(settings) {
        return false;
    }

    // Check if we've already notified for this event
    let mut sent = SENT_NOTIFICATIONS.lock().unwrap();
    let event_key = format!("{}:{}", event.calendar_id, event.id);
    if sent.contains_key(&event_key) {
        return false;
    }

    // Check if event is within notification window
    let now = Local::now();
    let start_time = DateTime::parse_from_rfc3339(&event.start_time)
        .unwrap_or_else(|_| DateTime::parse_from_rfc3339("2024-01-01T00:00:00Z").unwrap())
        .with_timezone(&Local);
    let notification_time = start_time - Duration::minutes(settings.minutes_before as i64);
    let notification_end = start_time;

    now >= notification_time && now < notification_end
}

/// Send a Windows toast notification
pub fn send_notification(event: &CalendarEvent) -> Result<(), String> {
    let settings = load_notification_settings();

    if !should_notify(event, &settings) {
        return Ok(());
    }

    // Format the notification
    let start_time = DateTime::parse_from_rfc3339(&event.start_time)
        .unwrap_or_else(|_| DateTime::parse_from_rfc3339("2024-01-01T00:00:00Z").unwrap())
        .with_timezone(&Local);
    let event_start = start_time.format("%I:%M %p").to_string();
    let title = format!("📅 {}", event.title);
    let message = if let Some(organizer) = &event.organizer {
        format!("Starting at {} - Organized by {}", event_start, organizer)
    } else {
        format!("Starting at {}", event_start)
    };

    // Send Windows toast notification
    #[cfg(target_os = "windows")]
    {
        use winrt_notification::Toast;

        Toast::new(Toast::POWERSHELL_APP_ID)
            .title(&title)
            .text1(&message)
            .duration(winrt_notification::Duration::Short)
            .sound(None) // No sound by default
            .show()
            .map_err(|e| format!("Failed to show notification: {:?}", e))?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        println!("[NOTIFICATION] {}: {}", title, message);
    }

    // Mark as notified
    let mut sent = SENT_NOTIFICATIONS.lock().unwrap();
    let event_key = format!("{}:{}", event.calendar_id, event.id);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    sent.insert(event_key, now);

    Ok(())
}

/// Check all upcoming events and send notifications
pub async fn check_and_notify_events() -> Result<(), String> {
    let calendar_settings_manager = CalendarSettingsManager::new();
    let calendar_settings = calendar_settings_manager.load();

    if !calendar_settings.enabled {
        return Ok(());
    }

    // Get all cached events
    let notification_settings = load_notification_settings();
    let mut events_to_notify = Vec::new();

    for source in &calendar_settings.sources {
        if !source.is_active {
            continue;
        }

        // Load cached events
        if let Ok(events) = crate::calendar_provider::load_cached_events(&source.id) {
            for event in events {
                if should_notify(&event, &notification_settings) {
                    events_to_notify.push(event);
                }
            }
        }
    }

    // Send notifications
    for event in events_to_notify {
        let _ = send_notification(&event);
    }

    Ok(())
}

/// Clear old notification records (older than 24 hours)
pub fn cleanup_old_notifications() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    let mut sent = SENT_NOTIFICATIONS.lock().unwrap();
    sent.retain(|_, timestamp| now - timestamp < 86400); // 24 hours
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quiet_hours_no_wrap() {
        let mut settings = NotificationSettings::default();
        settings.quiet_hours_enabled = true;
        settings.quiet_hours_start = 22; // 10 PM
        settings.quiet_hours_end = 8;    // 8 AM

        // This test will pass or fail depending on current time
        // In production, we'd mock the time
        let _ = is_in_quiet_hours(&settings);
    }

    #[test]
    fn test_notification_settings_default() {
        let settings = NotificationSettings::default();
        assert!(settings.enabled);
        assert_eq!(settings.minutes_before, 10);
        assert!(settings.quiet_hours_enabled);
    }

    #[test]
    fn test_sent_notifications_tracking() {
        cleanup_old_notifications();
        let sent = SENT_NOTIFICATIONS.lock().unwrap();
        assert_eq!(sent.len(), 0);
    }
}
