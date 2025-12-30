use crate::calendar::{OAuthToken, TokenManager};
use crate::config::OAuthConfig;
use chrono::{Utc, Duration};
use serde::{Deserialize, Serialize};

/// Microsoft OAuth configuration
pub const MICROSOFT_OAUTH_AUTHORIZE_URL: &str =
    "https://login.microsoftonline.com/common/oauth2/v2.0/authorize";
pub const MICROSOFT_OAUTH_TOKEN_URL: &str =
    "https://login.microsoftonline.com/common/oauth2/v2.0/token";
pub const MICROSOFT_OAUTH_SCOPES: &str = "Calendars.Read offline_access";

/// Google OAuth configuration
pub const GOOGLE_OAUTH_AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const GOOGLE_OAUTH_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const GOOGLE_OAUTH_SCOPES: &str = "https://www.googleapis.com/auth/calendar.readonly";

/// Represents an OAuth code flow
#[derive(Debug, Clone)]
pub struct OAuthCodeFlow {
    pub provider: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

impl OAuthCodeFlow {
    pub fn new_microsoft(client_id: String, client_secret: String) -> Self {
        let config = OAuthConfig::new();
        Self {
            provider: "microsoft".to_string(),
            client_id,
            client_secret,
            redirect_uri: config.redirect_uri,
        }
    }

    pub fn new_google(client_id: String, client_secret: String) -> Self {
        let config = OAuthConfig::new();
        Self {
            provider: "google".to_string(),
            client_id,
            client_secret,
            redirect_uri: config.redirect_uri,
        }
    }

    /// Generate authorization URL
    pub fn get_auth_url(&self, state: &str) -> String {
        let scopes = match self.provider.as_str() {
            "microsoft" => MICROSOFT_OAUTH_SCOPES,
            "google" => GOOGLE_OAUTH_SCOPES,
            _ => "",
        };

        let auth_url = match self.provider.as_str() {
            "microsoft" => MICROSOFT_OAUTH_AUTHORIZE_URL,
            "google" => GOOGLE_OAUTH_AUTHORIZE_URL,
            _ => "",
        };

        format!(
            "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}",
            auth_url,
            urlencoding::encode(&self.client_id),
            urlencoding::encode(&self.redirect_uri),
            urlencoding::encode(scopes),
            state
        )
    }

    /// Exchange authorization code for token
    pub async fn exchange_code(&self, code: &str) -> Result<OAuthToken, String> {
        let token_url = match self.provider.as_str() {
            "microsoft" => MICROSOFT_OAUTH_TOKEN_URL,
            "google" => GOOGLE_OAUTH_TOKEN_URL,
            _ => return Err("Unknown provider".to_string()),
        };

        let client = reqwest::Client::new();
        let mut params = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", &self.client_id),
            ("client_secret", &self.client_secret),
            ("redirect_uri", &self.redirect_uri),
        ];

        let response = client
            .post(token_url)
            .form(&params)
            .send()
            .await
            .map_err(|e| format!("Failed to exchange code: {}", e))?;

        let token_response: TokenResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse token response: {}", e))?;

        let expires_at = Utc::now() + Duration::seconds(token_response.expires_in as i64);

        Ok(OAuthToken {
            access_token: token_response.access_token,
            refresh_token: token_response.refresh_token,
            expires_at: expires_at.to_rfc3339(),
            token_type: token_response.token_type,
        })
    }

    /// Refresh an access token
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<OAuthToken, String> {
        let token_url = match self.provider.as_str() {
            "microsoft" => MICROSOFT_OAUTH_TOKEN_URL,
            "google" => GOOGLE_OAUTH_TOKEN_URL,
            _ => return Err("Unknown provider".to_string()),
        };

        let client = reqwest::Client::new();
        let params = vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", &self.client_id),
            ("client_secret", &self.client_secret),
        ];

        let response = client
            .post(token_url)
            .form(&params)
            .send()
            .await
            .map_err(|e| format!("Failed to refresh token: {}", e))?;

        let token_response: TokenResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse token response: {}", e))?;

        let expires_at = Utc::now() + Duration::seconds(token_response.expires_in as i64);

        Ok(OAuthToken {
            access_token: token_response.access_token,
            refresh_token: token_response.refresh_token.or_else(|| Some(refresh_token.to_string())),
            expires_at: expires_at.to_rfc3339(),
            token_type: token_response.token_type,
        })
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    expires_in: u32,
    token_type: String,
}

/// Token provider - handles token refresh and storage
pub struct TokenProvider {
    manager: TokenManager,
}

impl TokenProvider {
    pub fn new() -> Self {
        Self {
            manager: TokenManager::new(),
        }
    }

    /// Get a valid token, refreshing if necessary
    pub async fn get_valid_token(
        &self,
        source_id: &str,
        oauth_flow: &OAuthCodeFlow,
    ) -> Result<String, String> {
        let token = self.manager.load_token(source_id)?;

        match token {
            Some(mut token) => {
                let expires_at = chrono::DateTime::parse_from_rfc3339(&token.expires_at)
                    .map_err(|e| format!("Invalid expiration date: {}", e))?;

                if Utc::now() > expires_at.with_timezone(&Utc) {
                    // Token expired, refresh it
                    if let Some(refresh_token) = &token.refresh_token {
                        let new_token = oauth_flow.refresh_token(refresh_token).await?;
                        self.manager.save_token(source_id, &new_token)?;
                        Ok(new_token.access_token)
                    } else {
                        Err("No refresh token available".to_string())
                    }
                } else {
                    Ok(token.access_token)
                }
            }
            None => Err("No token stored for this source".to_string()),
        }
    }

    /// Store a token
    pub fn store_token(&self, source_id: &str, token: &OAuthToken) -> Result<(), String> {
        self.manager.save_token(source_id, token)
    }

    /// Revoke a token (delete it)
    pub fn revoke_token(&self, source_id: &str) -> Result<(), String> {
        self.manager.delete_token(source_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_microsoft_auth_url() {
        let flow = OAuthCodeFlow::new_microsoft(
            "client_id".to_string(),
            "client_secret".to_string(),
        );
        let url = flow.get_auth_url("state_123");
        assert!(url.contains("login.microsoftonline.com"));
        assert!(url.contains("client_id"));
        assert!(url.contains("Calendars.Read"));
    }

    #[test]
    fn test_google_auth_url() {
        let flow = OAuthCodeFlow::new_google(
            "client_id".to_string(),
            "client_secret".to_string(),
        );
        let url = flow.get_auth_url("state_456");
        assert!(url.contains("accounts.google.com"));
        assert!(url.contains("calendar.readonly"));
    }
}
