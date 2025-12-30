use tauri::AppHandle;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use chrono::{DateTime, Utc, Duration};
use crate::config::OAuthConfig;

// Store OAuth codes with timestamps to prevent reuse
static OAUTH_CODES: Lazy<Mutex<HashMap<String, (String, DateTime<Utc>)>>> = 
    Lazy::new(|| Mutex::new(HashMap::new()));

static OAUTH_ERROR: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

/// Start OAuth callback server - Initialize handler
pub async fn start_callback_server() -> Result<String, String> {
    let config = OAuthConfig::new();
    // Clear old codes (older than configured expiration)
    if let Ok(mut codes) = OAUTH_CODES.lock() {
        let now = Utc::now();
        let expiration = Duration::seconds(config.code_expiration_seconds);
        codes.retain(|_, (_, timestamp)| now.signed_duration_since(*timestamp) < expiration);
    }
    
    Ok("callback_server_initialized".to_string())
}

/// Store OAuth authorization code from callback with state validation
pub fn store_oauth_code(state: String, code: String) -> Result<(), String> {
    if state.is_empty() || code.is_empty() {
        return Err("Invalid state or code".to_string());
    }
    
    if let Ok(mut oauth_codes) = OAUTH_CODES.lock() {
        oauth_codes.insert(state, (code, Utc::now()));
        Ok(())
    } else {
        Err("Failed to store OAuth code".to_string())
    }
}

/// Store OAuth error from callback
pub fn store_oauth_error(error: String) {
    if let Ok(mut oauth_error) = OAUTH_ERROR.lock() {
        *oauth_error = Some(error);
    }
}

/// Get stored OAuth code with state validation
pub fn get_oauth_code(state: &str) -> Result<Option<String>, String> {
    if state.is_empty() {
        return Err("Invalid state parameter".to_string());
    }
    
    let config = OAuthConfig::new();
    let expiration = Duration::seconds(config.code_expiration_seconds);
    
    if let Ok(mut oauth_codes) = OAUTH_CODES.lock() {
        // Check if code exists and is not expired
        if let Some((code, timestamp)) = oauth_codes.get(state) {
            let now = Utc::now();
            if now.signed_duration_since(*timestamp) > expiration {
                // Code expired, remove it
                oauth_codes.remove(state);
                return Ok(None);
            }
            let result = Some(code.clone());
            // Don't remove the code yet - let the caller decide when to clear it
            return Ok(result);
        }
        Ok(None)
    } else {
        Err("Failed to read OAuth code".to_string())
    }
}

/// Get stored OAuth error
pub fn get_oauth_error() -> Result<Option<String>, String> {
    OAUTH_ERROR
        .lock()
        .map(|error| error.clone())
        .map_err(|e| format!("Failed to read OAuth error: {}", e))
}

/// Clear stored OAuth code after use
pub fn clear_oauth_code(state: &str) -> Result<(), String> {
    if let Ok(mut oauth_codes) = OAUTH_CODES.lock() {
        oauth_codes.remove(state);
        Ok(())
    } else {
        Err("Failed to clear OAuth code".to_string())
    }
}

/// Clear stored OAuth error
pub fn clear_oauth_error() -> Result<(), String> {
    if let Ok(mut oauth_error) = OAUTH_ERROR.lock() {
        *oauth_error = None;
        Ok(())
    } else {
        Err("Failed to clear OAuth error".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oauth_code_storage() {
        clear_oauth_code().unwrap();
        
        store_oauth_code("test_code_123".to_string());
        let code = get_oauth_code().unwrap();
        assert_eq!(code, Some("test_code_123".to_string()));
        
        clear_oauth_code().unwrap();
        let code = get_oauth_code().unwrap();
        assert_eq!(code, None);
    }
}
