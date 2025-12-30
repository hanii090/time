use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};
use std::fs;
use std::path::PathBuf;
use ring::aead::{self, LessSafeKey, Nonce};
use rand::Rng;

const LICENSE_FILE: &str = "license.json";
const GRACE_PERIOD_DAYS: i64 = 7;
const REVALIDATION_INTERVAL_DAYS: i64 = 30;

// License states
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LicenseState {
    #[serde(rename = "valid")]
    Valid,
    #[serde(rename = "invalid")]
    Invalid,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "offline_grace")]
    OfflineGrace,
    #[serde(rename = "revoked")]
    Revoked,
    #[serde(rename = "no_license")]
    NoLicense,
}

// License data structure (in memory)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub key: String,
    pub email: String,
    pub instance_id: String,
    pub status: String, // "active", "expired", "revoked"
    pub valid_until: DateTime<Utc>,
    pub activated_at: DateTime<Utc>,
}

// Encrypted stored license (on disk)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredLicense {
    pub encrypted_key: String, // base64 encrypted
    pub nonce: String,          // base64 encoded
    pub email_hash: String,     // hashed for privacy
    pub instance_id: String,
    pub status: String,
    pub valid_until: String,    // ISO 8601
    pub activated_at: String,   // ISO 8601
    pub last_validated: String, // ISO 8601
}

// For Lemon Squeezy API validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LemonSqueezyValidation {
    pub valid: bool,
    pub customer_email: String,
    pub product_id: u64,
    pub variant_id: u64,
    pub order_id: u64,
    pub expires_at: Option<DateTime<Utc>>,
}

pub struct LicenseManager {
    config_dir: PathBuf,
    encryption_key: [u8; 32],
}

impl LicenseManager {
    pub fn new() -> Self {
        let config_dir = Self::get_config_dir();
        fs::create_dir_all(&config_dir).ok();

        // Derive a local encryption key from machine fingerprint
        // In production, this should be derived from a hardware ID
        let encryption_key = Self::derive_encryption_key();

        LicenseManager {
            config_dir,
            encryption_key,
        }
    }

    fn get_config_dir() -> PathBuf {
        if let Some(home) = dirs::home_dir() {
            home.join(".config").join("time-app")
        } else {
            PathBuf::from("./config")
        }
    }

    fn get_license_file(&self) -> PathBuf {
        self.config_dir.join(LICENSE_FILE)
    }

    // Derive encryption key from machine fingerprint (basic, not cryptographically perfect)
    fn derive_encryption_key() -> [u8; 32] {
        use ring::digest;

        let machine_id = Self::get_machine_id();
        let digest_value = digest::digest(&digest::SHA256, machine_id.as_bytes());
        let mut key = [0u8; 32];
        key.copy_from_slice(digest_value.as_ref());
        key
    }

    // Get machine identifier (basic approach for Windows)
    fn get_machine_id() -> String {
        // Try to get ComputerName + username for a basic machine fingerprint
        let computer_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".to_string());
        let username = std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string());
        format!("{}_{}", computer_name, username)
    }

    // Encrypt license key
    fn encrypt(&self, plaintext: &str) -> Result<(String, String), String> {
        use ring::rand::SecureRandom;

        let key = LessSafeKey::new(aead::CHACHA20_POLY1305, &self.encryption_key);

        // Generate random nonce
        let rng = ring::rand::SystemRandom::new();
        let mut nonce_bytes = [0u8; 12];
        rng.fill(&mut nonce_bytes)
            .map_err(|_| "Failed to generate random nonce".to_string())?;
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);

        // Encrypt
        let mut ciphertext = plaintext.as_bytes().to_vec();
        key.seal_in_place(&nonce, aead::Aad::empty(), &mut ciphertext)
            .map_err(|_| "Encryption failed".to_string())?;

        let encrypted_b64 = base64::encode(&ciphertext);
        let nonce_b64 = base64::encode(&nonce_bytes);

        Ok((encrypted_b64, nonce_b64))
    }

    // Decrypt license key
    fn decrypt(&self, ciphertext_b64: &str, nonce_b64: &str) -> Result<String, String> {
        let key = LessSafeKey::new(aead::CHACHA20_POLY1305, &self.encryption_key);

        let ciphertext = base64::decode(ciphertext_b64)
            .map_err(|_| "Failed to decode ciphertext".to_string())?;
        let nonce_bytes = base64::decode(nonce_b64)
            .map_err(|_| "Failed to decode nonce".to_string())?;

        if nonce_bytes.len() != 12 {
            return Err("Invalid nonce length".to_string());
        }

        let nonce = Nonce::assume_unique_for_key({
            let mut arr = [0u8; 12];
            arr.copy_from_slice(&nonce_bytes);
            arr
        });

        let mut plaintext = ciphertext.clone();
        key.open_in_place(&nonce, aead::Aad::empty(), &mut plaintext)
            .map_err(|_| "Decryption failed - license corrupted or invalid".to_string())?;

        String::from_utf8(plaintext).map_err(|_| "Decrypted data is not valid UTF-8".to_string())
    }

    // Hash email for storage (privacy-preserving)
    fn hash_email(email: &str) -> String {
        use ring::digest;
        let digest_value = digest::digest(&digest::SHA256, email.as_bytes());
        base64::encode(digest_value.as_ref())
    }

    // Validate license key with Lemon Squeezy
    pub async fn validate_with_lemon_squeezy(
        &self,
        license_key: &str,
    ) -> Result<LemonSqueezyValidation, String> {
        // Make API call to Lemon Squeezy
        let client = reqwest::Client::new();
        let url = format!("https://api.lemonsqueezy.com/v1/licenses/validate");

        let response = client
            .post(&url)
            .json(&serde_json::json!({
                "license_key": license_key,
                "instance_name": Self::get_machine_id(),
            }))
            .send()
            .await
            .map_err(|e| format!("Network error: {}", e))?;

        if response.status() != 200 {
            return Err(format!("License validation failed: {}", response.status()));
        }

        let body: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        // Parse Lemon Squeezy response format
        let valid = body
            .get("valid")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        if !valid {
            return Err("License key is not valid according to Lemon Squeezy".to_string());
        }

        let customer_email = body
            .get("customer")
            .and_then(|c| c.get("email"))
            .and_then(|e| e.as_str())
            .unwrap_or("unknown@example.com")
            .to_string();

        let expires_at = body
            .get("expires_at")
            .and_then(|e| e.as_str())
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Utc));

        Ok(LemonSqueezyValidation {
            valid: true,
            customer_email,
            product_id: body
                .get("product_id")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            variant_id: body
                .get("variant_id")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            order_id: body
                .get("order_id")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            expires_at,
        })
    }

    // Activate (validate and store) a license
    pub async fn activate_license(&self, license_key: &str) -> Result<License, String> {
        // Validate with Lemon Squeezy first
        let validation = self.validate_with_lemon_squeezy(license_key).await?;

        let now = Utc::now();
        let valid_until = validation.expires_at.unwrap_or(now + Duration::days(365));

        let license = License {
            key: license_key.to_string(),
            email: validation.customer_email.clone(),
            instance_id: uuid::Uuid::new_v4().to_string(),
            status: "active".to_string(),
            valid_until,
            activated_at: now,
        };

        // Encrypt and store
        self.store_license(&license)?;

        Ok(license)
    }

    // Store license locally (encrypted)
    pub fn store_license(&self, license: &License) -> Result<(), String> {
        let (encrypted_key, nonce) = self.encrypt(&license.key)?;

        let stored = StoredLicense {
            encrypted_key,
            nonce,
            email_hash: Self::hash_email(&license.email),
            instance_id: license.instance_id.clone(),
            status: license.status.clone(),
            valid_until: license.valid_until.to_rfc3339(),
            activated_at: license.activated_at.to_rfc3339(),
            last_validated: Utc::now().to_rfc3339(),
        };

        let path = self.get_license_file();
        let json = serde_json::to_string_pretty(&stored)
            .map_err(|e| format!("Failed to serialize license: {}", e))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write license: {}", e))?;

        Ok(())
    }

    // Load stored license
    pub fn load_stored_license(&self) -> Result<Option<StoredLicense>, String> {
        let path = self.get_license_file();
        if !path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read license file: {}", e))?;
        let stored: StoredLicense = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse license file: {}", e))?;

        Ok(Some(stored))
    }

    // Decrypt stored license
    pub fn decrypt_license(&self, stored: &StoredLicense) -> Result<License, String> {
        let key = self.decrypt(&stored.encrypted_key, &stored.nonce)?;

        let valid_until = DateTime::parse_from_rfc3339(&stored.valid_until)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|_| "Invalid valid_until timestamp".to_string())?;

        let activated_at = DateTime::parse_from_rfc3339(&stored.activated_at)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|_| "Invalid activated_at timestamp".to_string())?;

        Ok(License {
            key,
            email: "".to_string(), // We don't store plaintext email
            instance_id: stored.instance_id.clone(),
            status: stored.status.clone(),
            valid_until,
            activated_at,
        })
    }

    // Get current license state
    pub async fn get_license_state(&self) -> Result<LicenseState, String> {
        let stored = self.load_stored_license()?;

        match stored {
            None => Ok(LicenseState::NoLicense),
            Some(stored_license) => {
                let license = self.decrypt_license(&stored_license)?;
                
                let now = Utc::now();

                // Check if license is expired
                if license.valid_until < now {
                    // Check if we're in grace period
                    let grace_period_end =
                        license.valid_until + Duration::days(GRACE_PERIOD_DAYS);
                    
                    if now < grace_period_end {
                        return Ok(LicenseState::OfflineGrace);
                    } else {
                        return Ok(LicenseState::Expired);
                    }
                }

                // License is valid
                Ok(LicenseState::Valid)
            }
        }
    }

    // Check if offline grace period is active
    pub fn is_offline_grace_active(&self) -> Result<bool, String> {
        let state = futures::executor::block_on(self.get_license_state())?;
        Ok(state == LicenseState::OfflineGrace)
    }

    // Re-validate license with server (low frequency)
    pub async fn revalidate_license(&self) -> Result<(), String> {
        let stored = self.load_stored_license()?;

        match stored {
            None => Err("No license to revalidate".to_string()),
            Some(mut stored_license) => {
                let license = self.decrypt_license(&stored_license)?;

                // Check if last validation was recent
                let last_validated = DateTime::parse_from_rfc3339(&stored_license.last_validated)
                    .map(|dt| dt.with_timezone(&Utc))
                    .map_err(|_| "Invalid last_validated timestamp".to_string())?;

                let now = Utc::now();
                let should_revalidate = now - last_validated > Duration::days(REVALIDATION_INTERVAL_DAYS);

                if !should_revalidate {
                    return Ok(()); // Too soon to revalidate
                }

                // Try to revalidate with server
                match self.validate_with_lemon_squeezy(&license.key).await {
                    Ok(validation) => {
                        // Update last_validated timestamp
                        stored_license.last_validated = Utc::now().to_rfc3339();
                        let path = self.get_license_file();
                        let json = serde_json::to_string_pretty(&stored_license)
                            .map_err(|e| format!("Failed to serialize license: {}", e))?;
                        fs::write(&path, json)
                            .map_err(|e| format!("Failed to update license: {}", e))?;

                        Ok(())
                    }
                    Err(_) => {
                        // Network error or validation failed
                        // Don't fail - just return Ok(), we'll rely on cached license
                        Ok(())
                    }
                }
            }
        }
    }

    // Delete license (for testing or uninstall)
    pub fn delete_license(&self) -> Result<(), String> {
        let path = self.get_license_file();
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("Failed to delete license: {}", e))?;
        }
        Ok(())
    }

    // Check if license was recently validated (for offline detection)
    pub fn is_offline_mode(&self) -> Result<bool, String> {
        let stored = self.load_stored_license()?;

        match stored {
            None => Ok(false),
            Some(stored_license) => {
                let last_validated = DateTime::parse_from_rfc3339(&stored_license.last_validated)
                    .map(|dt| dt.with_timezone(&Utc))
                    .map_err(|_| "Invalid last_validated timestamp".to_string())?;

                let now = Utc::now();
                // Consider "offline" if last validation was more than 24 hours ago
                Ok(now - last_validated > Duration::hours(24))
            }
        }
    }
}

fn dirs_home() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE").ok().map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").ok().map(PathBuf::from)
    }
}
