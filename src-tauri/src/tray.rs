use tauri::{Manager, LogicalPosition, Monitor};
use crate::tray_format::generate_tray_text;
use crate::tray_config::TrayConfigManager;
use crate::timezone::TimeZoneManager;
use tokio::time::Duration;

pub fn show_popover(app: &tauri::AppHandle) {
    if let Some(window) = app.get_window("main") {
        if window.is_visible().unwrap_or(true) {
            let _ = window.hide();
        } else {
            // Position window at system tray
            if let Ok(monitor) = get_primary_monitor(app) {
                let position = LogicalPosition {
                    x: monitor.size().width as f64 - 400.0,
                    y: 40.0,
                };
                let _ = window.set_position(position);
            }
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

pub fn start_tray_updater(app: tauri::AppHandle) {
    // Spawn async task to update tray text periodically
    tokio::spawn(async move {
        let mut last_text = String::new();
        loop {
            // Update tray text
            if let Ok(new_text) = get_current_tray_text(&app) {
                if new_text != last_text {
                    if let Some(tray) = app.tray_handle().get_item("open") {
                        let _ = tray.set_title(&new_text);
                    }
                    last_text = new_text;
                }
            }

            // Update every 500ms for smooth updates
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    });
}

fn get_current_tray_text(app: &tauri::AppHandle) -> Result<String, String> {
    let config_manager = TrayConfigManager::new();
    let config = config_manager.load();

    if !config.enabled {
        return Ok("Time".to_string());
    }

    let tz_manager = TimeZoneManager::new();
    let zones = tz_manager.get_all_zones();

    // Get primary zone or first zone
    let zone = if let Some(zone_id) = &config.primary_zone_id {
        zones.iter().find(|z| z.id == *zone_id).cloned()
    } else {
        zones.first().cloned()
    };

    if let Some(zone) = zone {
        match tz_manager.get_time_for_zone(&zone.id, 0) {
            Ok(time_info) => {
                let tray_text = generate_tray_text(
                    &zone.display_name,
                    time_info.hours,
                    time_info.minutes,
                    time_info.seconds,
                    &time_info.utc_offset,
                    &config,
                );
                Ok(tray_text.display_text)
            }
            Err(_) => Ok("Time".to_string()),
        }
    } else {
        Ok("Time".to_string())
    }
}

fn get_primary_monitor(app: &tauri::AppHandle) -> Result<Monitor, String> {
    app.primary_monitor()
        .ok_or_else(|| "No primary monitor found".to_string())
}

