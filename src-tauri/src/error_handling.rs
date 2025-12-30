/// Robust error handling and recovery system for production stability
/// 
/// This module provides:
/// - Graceful API failure handling
/// - Network loss recovery
/// - License validation resilience
/// - Data corruption recovery
/// - Safe startup procedures

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    pub error_type: String,
    pub error_message: String,
    pub timestamp: String,
    pub can_recover: bool,
    pub suggested_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryState {
    pub last_known_good_state: Option<String>,
    pub error_log: Vec<ErrorContext>,
    pub retry_count: u32,
    pub in_recovery_mode: bool,
}

/// Initialize recovery system on startup
pub fn init_recovery_system() {
    // Check if app crashed previously
    if let Ok(recovery) = load_recovery_state() {
        if recovery.in_recovery_mode {
            eprintln!("[Recovery] App was in recovery mode. Attempting safe startup...");
            attempt_safe_startup();
        }
    }
}

/// Load the last known good state
fn load_recovery_state() -> Result<RecoveryState, String> {
    let recovery_file = get_recovery_file()?;
    if !recovery_file.exists() {
        return Ok(RecoveryState {
            last_known_good_state: None,
            error_log: vec![],
            retry_count: 0,
            in_recovery_mode: false,
        });
    }

    let contents = fs::read_to_string(&recovery_file)
        .map_err(|e| format!("Failed to read recovery state: {}", e))?;
    
    serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse recovery state: {}", e))
}

/// Save recovery state for next startup
pub fn save_recovery_state(state: &RecoveryState) {
    if let Ok(recovery_file) = get_recovery_file() {
        if let Ok(json) = serde_json::to_string(state) {
            let _ = fs::write(&recovery_file, json);
        }
    }
}

/// Get recovery file path
fn get_recovery_file() -> Result<PathBuf, String> {
    let app_dir = dirs::config_dir()
        .ok_or_else(|| "Cannot access config directory".to_string())?;
    let time_dir = app_dir.join("time");
    
    // Create directory if needed
    let _ = fs::create_dir_all(&time_dir);
    
    Ok(time_dir.join("recovery.json"))
}

/// Attempt safe startup even with corrupted data
pub fn attempt_safe_startup() {
    eprintln!("[Recovery] Performing safe startup...");
    
    // Reset problematic cached data
    if let Ok(cache_file) = get_cache_file() {
        let _ = fs::remove_file(&cache_file);
    }
    
    // Reset corrupted settings to defaults
    if let Ok(settings_file) = get_settings_file() {
        // Backup corrupted file
        let backup = format!("{}.corrupted", settings_file.display());
        let _ = fs::rename(&settings_file, &backup);
    }
    
    eprintln!("[Recovery] Safe startup complete. Using defaults.");
}

fn get_cache_file() -> Result<PathBuf, String> {
    let app_dir = dirs::cache_dir()
        .ok_or_else(|| "Cannot access cache directory".to_string())?;
    let time_dir = app_dir.join("time");
    Ok(time_dir.join("cache.json"))
}

fn get_settings_file() -> Result<PathBuf, String> {
    let app_dir = dirs::config_dir()
        .ok_or_else(|| "Cannot access config directory".to_string())?;
    let time_dir = app_dir.join("time");
    Ok(time_dir.join("settings.json"))
}

/// Log error context for debugging
pub fn log_error(context: ErrorContext) {
    if cfg!(debug_assertions) {
        eprintln!(
            "[Error] Type: {}, Message: {}, Recoverable: {}",
            context.error_type, context.error_message, context.can_recover
        );
    }
}

/// Handle API failure gracefully
pub fn handle_api_error(api_name: &str, error: &str) -> Result<(), ErrorContext> {
    let context = ErrorContext {
        error_type: format!("API_FAILURE_{}", api_name),
        error_message: error.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        can_recover: true,
        suggested_action: "Will retry in background. App remains functional.".to_string(),
    };
    
    log_error(context.clone());
    Err(context)
}

/// Handle network loss gracefully
pub fn handle_network_error() -> ErrorContext {
    ErrorContext {
        error_type: "NETWORK_LOSS".to_string(),
        error_message: "Network connection lost. App will work offline.".to_string(),
        timestamp: Utc::now().to_rfc3339(),
        can_recover: true,
        suggested_action: "Will sync when network returns.".to_string(),
    }
}

/// Handle license validation error gracefully
pub fn handle_license_error(error: &str, was_valid: bool) -> ErrorContext {
    let can_recover = was_valid; // If it was valid before, allow grace period
    
    ErrorContext {
        error_type: "LICENSE_VALIDATION".to_string(),
        error_message: error.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        can_recover,
        suggested_action: if was_valid {
            "License valid until last check. Grace period active.".to_string()
        } else {
            "License required. Please activate.".to_string()
        },
    }
}

/// Verify data integrity on startup
pub fn verify_data_integrity() -> Result<(), String> {
    // Check license file
    if let Err(e) = verify_license_file() {
        eprintln!("[Warning] License file integrity check failed: {}", e);
        // Continue - license can be revalidated
    }
    
    // Check settings file
    if let Err(e) = verify_settings_file() {
        eprintln!("[Warning] Settings file integrity check failed: {}", e);
        // Continue - defaults will be used
    }
    
    // Check calendar cache
    if let Err(e) = verify_calendar_cache() {
        eprintln!("[Warning] Calendar cache integrity check failed: {}", e);
        // Continue - cache will be refreshed
    }
    
    Ok(())
}

fn verify_license_file() -> Result<(), String> {
    let license_file = get_settings_file()?
        .parent()
        .ok_or("Invalid path")?
        .join("license.json");
    
    if !license_file.exists() {
        return Ok(()); // No license file yet is OK
    }
    
    let contents = fs::read_to_string(&license_file)
        .map_err(|e| format!("Cannot read license file: {}", e))?;
    
    serde_json::from_str::<serde_json::Value>(&contents)
        .map_err(|e| format!("License file corrupted: {}", e))?;
    
    Ok(())
}

fn verify_settings_file() -> Result<(), String> {
    let settings_file = get_settings_file()?;
    
    if !settings_file.exists() {
        return Ok(()); // No settings yet is OK
    }
    
    let contents = fs::read_to_string(&settings_file)
        .map_err(|e| format!("Cannot read settings file: {}", e))?;
    
    serde_json::from_str::<serde_json::Value>(&contents)
        .map_err(|e| format!("Settings file corrupted: {}", e))?;
    
    Ok(())
}

fn verify_calendar_cache() -> Result<(), String> {
    let cache_file = get_cache_file()?;
    
    if !cache_file.exists() {
        return Ok(()); // No cache yet is OK
    }
    
    let contents = fs::read_to_string(&cache_file)
        .map_err(|e| format!("Cannot read cache file: {}", e))?;
    
    serde_json::from_str::<serde_json::Value>(&contents)
        .map_err(|e| format!("Cache file corrupted: {}", e))?;
    
    Ok(())
}

/// Network failure resilience wrapper
pub async fn with_network_resilience<F, T>(operation: F) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    match operation.await {
        Ok(result) => Ok(result),
        Err(e) => {
            if e.to_lowercase().contains("network") || 
               e.to_lowercase().contains("timeout") ||
               e.to_lowercase().contains("connection") {
                eprintln!("[Network] Operation failed: {}. Will retry later.", e);
                Err(format!("Network unavailable. Will retry later."))
            } else {
                Err(e)
            }
        }
    }
}

/// Retry logic with exponential backoff
pub async fn with_retry<F, T>(
    mut operation: F,
    max_retries: u32,
    initial_delay_ms: u64,
) -> Result<T, String>
where
    F: FnMut() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, String>>>>,
{
    let mut delay = initial_delay_ms;
    
    for attempt in 0..=max_retries {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                if attempt < max_retries {
                    eprintln!("[Retry] Attempt {} failed: {}. Retrying in {}ms...", 
                        attempt + 1, e, delay);
                    tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
                    delay = (delay * 2).min(30000); // Cap at 30s
                } else {
                    return Err(format!("Failed after {} attempts: {}", max_retries + 1, e));
                }
            }
        }
    }
    
    Err("Retry exhausted".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_api_error_handling() {
        let result = handle_api_error("calendar", "Connection timeout");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.can_recover);
    }
    
    #[test]
    fn test_network_error_handling() {
        let err = handle_network_error();
        assert_eq!(err.error_type, "NETWORK_LOSS");
        assert!(err.can_recover);
    }
}
