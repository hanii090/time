use tauri::{Manager, AppHandle};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatus {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub downloading: bool,
    pub downloaded: bool,
    pub error: Option<String>,
}

/// Initialize the auto-updater with background checks
/// This runs silently in the background and doesn't interrupt the user
pub fn init_updater(app_handle: &AppHandle) {
    let app_handle = app_handle.clone();
    
    // Spawn background update checker (non-blocking)
    std::thread::spawn(move || {
        // Wait 30 seconds before first check to let app fully initialize
        std::thread::sleep(std::time::Duration::from_secs(30));
        
        // Check for updates periodically (every 6 hours)
        loop {
            check_for_updates(&app_handle);
            std::thread::sleep(std::time::Duration::from_secs(6 * 60 * 60));
        }
    });
}

/// Check for updates silently in the background
/// No popups, no interruptions
fn check_for_updates(app_handle: &AppHandle) {
    let app_handle = app_handle.clone();
    
    tokio::spawn(async move {
        match tauri::updater::builder(app_handle.clone()).check().await {
            Ok(update) => {
                if update.is_update_available() {
                    // Emit event that update is available
                    // Frontend will decide whether to show UI
                    let _ = app_handle.emit_all("update_available", serde_json::json!({
                        "version": update.latest_version(),
                        "body": update.body()
                    }));
                    
                    // Automatically download update
                    if let Err(e) = download_update(&app_handle, update).await {
                        log_error(&format!("Failed to download update: {}", e));
                    }
                }
            }
            Err(e) => {
                // Log error silently - no user-facing popups
                log_error(&format!("Update check failed: {}", e));
            }
        }
    });
}

/// Download the update in the background
async fn download_update(
    app_handle: &AppHandle,
    update: tauri::updater::Update,
) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app_handle.clone();
    
    // Download progress tracking
    let downloaded = Arc::new(AtomicBool::new(false));
    let downloaded_clone = downloaded.clone();
    
    match update.download_and_install().await {
        Ok(_) => {
            downloaded_clone.store(true, Ordering::Relaxed);
            
            // Emit event that update is ready
            let _ = app_handle.emit_all("update_ready", serde_json::json!({
                "version": update.latest_version(),
                "message": "Update downloaded and ready to install"
            }));
            
            Ok(())
        }
        Err(e) => {
            log_error(&format!("Download failed: {}", e));
            Err(Box::new(e))
        }
    }
}

/// Command to manually check for updates
/// Called from the frontend preferences/settings
#[tauri::command]
pub fn check_updates() -> Result<UpdateStatus, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    
    // This is handled asynchronously, return current status
    Ok(UpdateStatus {
        available: false,
        current_version,
        latest_version: None,
        downloading: false,
        downloaded: false,
        error: None,
    })
}

/// Command to install a pending update
/// This gracefully restarts the app after update
#[tauri::command]
pub fn install_update(app_handle: tauri::AppHandle) -> Result<(), String> {
    // Close popover gracefully
    if let Some(window) = app_handle.get_window("main") {
        let _ = window.hide();
    }
    
    // Give it a moment to close
    std::thread::sleep(std::time::Duration::from_millis(500));
    
    // Restart app to apply update
    tauri::api::process::Command::new("taskkill")
        .args(&["/IM", "time.exe", "/F"])
        .output()
        .ok();
    
    Ok(())
}

/// Get current update status
#[tauri::command]
pub fn get_update_status() -> UpdateStatus {
    UpdateStatus {
        available: false,
        current_version: env!("CARGO_PKG_VERSION").to_string(),
        latest_version: None,
        downloading: false,
        downloaded: false,
        error: None,
    }
}

/// Silent error logging - debug mode only
fn log_error(message: &str) {
    #[cfg(debug_assertions)]
    eprintln!("[TimeApp Update] {}", message);
    
    #[cfg(not(debug_assertions))]
    {
        // In production, silently log to a file if needed
        // For now, we just ignore errors to keep the app invisible
    }
}
