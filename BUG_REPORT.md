# 🐛 Complete Bug Report & Code Analysis

**Generated:** December 30, 2025  
**Project:** Time - Windows 11 System Tray Clock App  
**Status:** CRITICAL ISSUES FOUND - Backend & Frontend Need Fixes

---

## 📋 Executive Summary

The application has **multiple critical bugs** in both backend (Rust) and frontend (React). The OAuth flow is incomplete, API keys are not properly integrated, and several functions have undefined implementations. Below is a detailed breakdown.

---

## 🔴 CRITICAL BUGS

### 1. **OAuth Callback Flow is Broken**
**File:** [src-tauri/src/oauth_callback.rs](src-tauri/src/oauth_callback.rs)  
**Severity:** 🔴 CRITICAL

**Issue:** The OAuth callback server is NOT properly implemented:
```rust
pub async fn start_callback_server() -> Result<String, String> {
    // Use simple HTTP server from tauri
    // We'll implement a simpler approach: store code in memory
    // and have JavaScript poll for completion
    
    Ok("callback_server_started".to_string())  // ❌ PLACEHOLDER - NOT IMPLEMENTED
}
```

**Problem:** 
- No actual HTTP server listening for OAuth redirect
- Users won't be able to redirect back to the app after OAuth login
- The redirect URI is hardcoded as `http://localhost:3000/callback` but there's no server on that port
- OAuth flow will hang indefinitely

**Fix Needed:**
- Implement actual HTTP server to handle OAuth redirects
- Use Tauri's custom protocol handler instead (`app://localhost/callback` or custom protocol)
- Properly store and retrieve OAuth codes

---

### 2. **Missing NotificationSettings Fields in CalendarEvent**
**File:** [src-tauri/src/notifications.rs](src-tauri/src/notifications.rs) (Line 115-170)  
**Severity:** 🔴 CRITICAL

**Issue:** Events lack required fields for notifications:
```rust
// In notifications.rs, this code assumes fields that don't exist:
let event_start = event.start - Duration::minutes(settings.minutes_before as i64);  // ❌ event.start doesn't exist!
let title = format!("📅 {}", event.summary);  // ❌ event.summary doesn't exist!
if let Some(organizer) = &event.organizer { ... }  // ❌ event.organizer doesn't exist!
```

**Problem:**
- `CalendarEvent` struct (line 8 of calendar.rs) has `start_time: String` not `start: DateTime`
- There is no `summary` field (it's `title`)
- There is no `organizer` field at all
- This code will **crash at runtime** when notifications try to process events

**Fix Needed:**
```rust
// Should be:
let event_start = parse_rfc3339(&event.start_time)?;
let title = format!("📅 {}", event.title);
// Remove organizer logic or add field to CalendarEvent
```

---

### 3. **Undefined Function: `load_cached_events`**
**File:** [src-tauri/src/notifications.rs](src-tauri/src/notifications.rs) (Line 195)  
**Severity:** 🔴 CRITICAL

**Issue:**
```rust
if let Ok(events) = crate::calendar_provider::load_cached_events(&source.id) {
    // ❌ Function load_cached_events is never defined!
}
```

**Problem:**
- Function is called but never defined anywhere in the codebase
- Will cause compilation error
- Event notification system cannot load cached events

**Fix Needed:**
- Implement `load_cached_events()` in [calendar_provider.rs](src-tauri/src/calendar_provider.rs)
- Or use existing `EventCacheManager` struct

---

### 4. **Undefined Function: `dirs_home()`**
**File:** [src-tauri/src/license.rs](src-tauri/src/license.rs) (Line 76)  
**Severity:** 🔴 CRITICAL

**Issue:**
```rust
fn get_config_dir() -> PathBuf {
    if let Some(home) = dirs_home() {  // ❌ dirs_home() doesn't exist!
        home.join(".config").join("time-app")
    } else {
        PathBuf::from("./config")
    }
}
```

**Problem:**
- Function should be `dirs::home_dir()` (with `dirs::` prefix)
- Will cause compilation error
- License system cannot start

**Fix Needed:**
```rust
if let Some(home) = dirs::home_dir() {  // ✅ Correct
```

---

### 5. **Wrong API Import in CalendarSettings.tsx**
**File:** [src/components/CalendarSettings.tsx](src/components/CalendarSettings.tsx) (Line 2)  
**Severity:** 🔴 CRITICAL

**Issue:**
```tsx
import { invoke } from '@tauri-apps/api/tauri'  // ❌ WRONG - deprecated API
```

**Problem:**
- This import path is from Tauri v1
- Should be `'@tauri-apps/api/core'` (Tauri v2)
- Frontend will fail to call backend commands

**Fix Needed:**
```tsx
import { invoke } from '@tauri-apps/api/core'  // ✅ Tauri v2 correct
```

---

### 6. **Missing API Keys - Cannot Authenticate**
**File:** Multiple - [commands.rs](src-tauri/src/commands.rs), [oauth.rs](src-tauri/src/oauth.rs)  
**Severity:** 🔴 CRITICAL

**Issue:**
```rust
pub fn get_microsoft_auth_url(client_id: String) -> String {
    let flow = OAuthCodeFlow::new_microsoft(client_id, "".to_string());  // ❌ EMPTY SECRET!
    // ...
}
```

**Problem:**
- Microsoft & Google API keys are NOT configured
- The `client_secret` is passed as **empty string** (`"".to_string()`)
- OAuth token exchange will FAIL without secret
- Users cannot authenticate with their calendar services

**Required API Keys Needed:**
1. **Microsoft Azure/Office 365:**
   - Client ID (Azure App Registration)
   - Client Secret
   - Redirect URI configured in Azure

2. **Google Calendar:**
   - Client ID (Google Cloud Project)
   - Client Secret
   - OAuth 2.0 credentials configured

**Setup Instructions:** (See API Keys section below)

---

### 7. **Unwrap Panic in Tests**
**File:** [src-tauri/src/oauth_callback.rs](src-tauri/src/oauth_callback.rs) (Line 73)  
**Severity:** 🟠 HIGH

**Issue:**
```rust
#[test]
fn test_oauth_code_storage() {
    clear_oauth_code().unwrap();  // ❌ Will panic if lock fails
    store_oauth_code("test_code_123".to_string());
    let code = get_oauth_code().unwrap();  // ❌ Panic on error
    assert_eq!(code, Some("test_code_123".to_string()));
    clear_oauth_code().unwrap();  // ❌ Panic on error
}
```

**Problem:**
- Using `.unwrap()` in tests will panic instead of showing test failure
- Tests won't provide useful error messages

**Fix Needed:**
```rust
#[test]
fn test_oauth_code_storage() {
    assert!(clear_oauth_code().is_ok());  // ✅ Explicit assertion
    store_oauth_code("test_code_123".to_string());
    let code = get_oauth_code().expect("failed to read code");
    assert_eq!(code, Some("test_code_123".to_string()));
}
```

---

## 🟠 HIGH PRIORITY ISSUES

### 8. **Encryption Key Derivation is Weak**
**File:** [src-tauri/src/license.rs](src-tauri/src/license.rs) (Line 77-85)  
**Severity:** 🟠 HIGH

**Issue:**
```rust
// Use Windows registry SID or hostname as base
let hostname = hostname::get()
    .unwrap_or_default()  // ❌ Panics if hostname fails
    .to_string_lossy()
    .to_string();
hostname.as_bytes().to_vec()
```

**Problem:**
- Using hostname as encryption key is not secure
- Two machines with same hostname can decrypt each other's licenses
- Should use machine-specific hardware ID

**Fix Needed:**
- Use Windows machine GUID / UUID
- Use hardware serial numbers
- Use TPM if available

---

### 9. **Token Encryption Using XOR is Insecure**
**File:** [src-tauri/src/calendar.rs](src-tauri/src/calendar.rs) (Line 92-108)  
**Severity:** 🟠 HIGH

**Issue:**
```rust
pub fn encrypt(data: &str, key: &[u8]) -> Result<String, String> {
    let key_hash = Self::derive_key(key);
    let bytes = data.as_bytes();
    
    let encrypted: Vec<u8> = bytes
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ key_hash[i % key_hash.len()])  // ❌ XOR encryption - trivial to break!
        .collect();
    
    Ok(base64::encode(&encrypted))
}
```

**Problem:**
- XOR cipher is cryptographically broken
- Known plaintext attack can recover the key
- OAuth tokens should NEVER use XOR encryption
- OAuth tokens contain sensitive access credentials

**Fix Needed:**
- Use proper AEAD encryption: `AES-256-GCM` or `ChaCha20-Poly1305`
- Library already imported: `ring::aead`

---

### 10. **Background Task Rate Limiting is Too Loose**
**File:** [src-tauri/src/background.rs](src-tauri/src/background.rs) (Line 16)  
**Severity:** 🟠 HIGH

**Issue:**
```rust
// Refresh calendar refresh task (every 15 minutes)
tokio::time::sleep(tokio::time::Duration::from_secs(15 * 60)).await;
```

**Problem:**
- Rate limit is only 5 minutes per source (line 99): `if now - last_time < 5 * 60`
- But refresh interval is 15 minutes
- With multiple calendar sources, API quota could be exceeded
- Google Calendar: 1 million queries/day (~700/minute), need careful rate limiting

**Fix Needed:**
- Implement exponential backoff
- Track API errors and back off accordingly
- Implement per-API-type rate limiting

---

### 11. **No Token Refresh Before Expiry**
**File:** [src-tauri/src/background.rs](src-tauri/src/background.rs) (Line 111-135)  
**Severity:** 🟠 HIGH

**Issue:**
- Background refresh gets token but doesn't check if it's expired
- Only refreshes if token exists
- If token expires before next refresh cycle, events won't sync

**Fix Needed:**
```rust
// Check token expiration and refresh if needed
if let Some(token) = token_manager.load_token(source_id)? {
    if token.is_expired() {
        let refreshed = token_manager.refresh_token(source_id)?;
        // Use refreshed token
    }
}
```

---

### 12. **EventsSection Component Completely Mocked**
**File:** [src/components/EventsSection.tsx](src/components/EventsSection.tsx) (Line 42-65)  
**Severity:** 🟠 HIGH

**Issue:**
```tsx
// Mock events for now - will be replaced with real calendar fetching in Task 1.4
const mockEvents: CalendarEvent[] = [
    {
      id: '1',
      title: 'Design Review',
      // ... hardcoded mock data
    },
]
```

**Problem:**
- Component is still using hardcoded mock events
- User's real calendar events never display
- Calendar integration is non-functional

**Fix Needed:**
- Implement actual event fetching from backend
- Remove mock data
- Call backend to get cached events

---

## 🟡 MEDIUM PRIORITY ISSUES

### 13. **Missing Error Boundary in CalendarSettings**
**File:** [src/components/CalendarSettings.tsx](src/components/CalendarSettings.tsx)  
**Severity:** 🟡 MEDIUM

**Issue:**
- Component calls `invoke()` but doesn't handle network errors gracefully
- If backend crashes, UI will show "Loading..." forever
- No timeout on polling (line 138-158)

**Fix Needed:**
```tsx
const pollForToken = async (...) => {
    let attempts = 0
    const maxAttempts = 120
    const timeout = setTimeout(() => {  // ✅ Add timeout
        clearInterval(checkInterval)
        setAuthInProgress(false)
        alert('OAuth timeout - check browser window')
    }, 2 * 60 * 1000)
    
    const checkInterval = setInterval(async () => {
        // ... existing code ...
        if (attempts >= maxAttempts) {
            clearTimeout(timeout)  // ✅ Clear timeout
        }
    }, ...)
}
```

---

### 14. **Notification Datetime Parsing Will Crash**
**File:** [src-tauri/src/notifications.rs](src-tauri/src/notifications.rs) (Line 169-170)  
**Severity:** 🟡 MEDIUM

**Issue:**
```rust
let now = Local::now();
let notification_time = event.start - Duration::minutes(settings.minutes_before as i64);
// ❌ event.start is String, can't subtract Duration!
```

**Problem:**
- `event.start_time` is a String in ISO format
- Cannot subtract `Duration` from `String`
- Will cause compilation error

**Fix Needed:**
```rust
let event_time = chrono::DateTime::parse_from_rfc3339(&event.start_time)?;
let notification_time = event_time.with_timezone(&Local) - Duration::minutes(...);
```

---

### 15. **Missing Environment Configuration**
**File:** All  
**Severity:** 🟡 MEDIUM

**Issue:**
- No `.env.example` file
- No instructions on where to put API keys
- No configuration for different environments (dev/prod)

**Fix Needed:**
- Create `.env.example`:
```
MICROSOFT_CLIENT_ID=your_client_id_here
MICROSOFT_CLIENT_SECRET=your_client_secret_here
GOOGLE_CLIENT_ID=your_client_id_here
GOOGLE_CLIENT_SECRET=your_client_secret_here
```

---

### 16. **App Import Wrong in CalendarSettings**
**File:** [src/components/CalendarSettings.tsx](src/components/CalendarSettings.tsx) (Line 2)  
**Severity:** 🟡 MEDIUM

**Issue:**
```tsx
import { open as openUrl } from '@tauri-apps/api/shell'
```

Should check if this is correct import path for Tauri v2.

---

## 🟢 LOWER PRIORITY ISSUES

### 17. **Missing EventCacheManager Implementation**
**File:** [src-tauri/src/calendar.rs](src-tauri/src/calendar.rs)  
**Severity:** 🟢 LOW

**Issue:**
- `EventCacheManager` is imported in multiple files
- But implementation is incomplete or missing
- Caching won't work properly

### 18. **Markdown Linting Errors** (Non-functional)
**Files:** `README.md`, `PHASE6_IMPLEMENTATION_GUIDE.md`  
**Severity:** 🟢 LOW

**Issue:**
- Missing blank lines around lists
- Missing language specifiers on code blocks
- These are formatting issues, don't affect functionality

---

## 📡 REQUIRED API KEYS & SETUP

### **Microsoft Azure / Office 365 Calendar**

You need to create an Azure App Registration:

1. **Go to:** https://portal.azure.com
2. **Create App Registration:**
   - Azure AD → App registrations → New registration
   - Name: "Time Clock App"
   - Supported account types: "Accounts in any organizational directory"
   - Redirect URI: Add `http://localhost:3000/callback` (or use custom protocol)

3. **Get Credentials:**
   - Client ID: Copy from "Application (client) ID"
   - Client Secret: Certificates & secrets → New client secret

4. **Grant Permissions:**
   - API permissions → Add permission → Microsoft Graph
   - Select: `Calendars.Read`
   - Admin consent required

5. **Add to your app:**
```rust
// In .env or hardcoded (temporarily):
MICROSOFT_CLIENT_ID = "your-azure-app-id"
MICROSOFT_CLIENT_SECRET = "your-client-secret"
```

---

### **Google Calendar API**

1. **Go to:** https://console.cloud.google.com
2. **Create Project:**
   - New Project → Name it "Time Clock App"
   - Enable API: Search "Google Calendar API" → Enable

3. **Create OAuth 2.0 Credentials:**
   - Go to: Credentials → Create Credentials → OAuth 2.0 Client ID
   - Application type: "Desktop application"
   - Download JSON

4. **Get Credentials:**
   - Client ID: From downloaded JSON file
   - Client Secret: From downloaded JSON file

5. **Add to your app:**
```rust
// In .env or hardcoded (temporarily):
GOOGLE_CLIENT_ID = "your-google-client-id"
GOOGLE_CLIENT_SECRET = "your-google-client-secret"
```

---

### **Fix OAuth Callback Redirect**

Replace hardcoded redirect URIs:

```rust
// Current (BROKEN):
pub fn new_microsoft(client_id: String, client_secret: String) -> Self {
    Self {
        redirect_uri: "http://localhost:3000/callback".to_string(),  // ❌ No server!
    }
}

// Better option - use Tauri custom protocol:
pub fn new_microsoft(client_id: String, client_secret: String) -> Self {
    Self {
        redirect_uri: "tauri://localhost/oauth-callback".to_string(),  // ✅ Custom protocol
    }
}
```

Then register the protocol in `src-tauri/tauri.conf.json`:
```json
{
  "tauri": {
    "protocol": {
      "assetScope": {
        "allow": ["**"]
      }
    }
  }
}
```

---

## 🔧 RECOMMENDED FIXES (Priority Order)

### **Phase 1 - Make it Compile (1-2 hours)**
1. ✅ Fix `dirs_home()` → `dirs::home_dir()` in license.rs
2. ✅ Fix import in CalendarSettings.tsx: `'@tauri-apps/api/tauri'` → `'@tauri-apps/api/core'`
3. ✅ Define `load_cached_events()` function
4. ✅ Fix notification event field access (start_time, title instead of start, summary)

### **Phase 2 - Implement OAuth Properly (2-3 hours)**
5. ✅ Implement actual OAuth callback handler
6. ✅ Use Tauri custom protocol instead of localhost server
7. ✅ Store and retrieve OAuth codes properly
8. ✅ Test token exchange flow

### **Phase 3 - Integrate Real Data (2-3 hours)**
9. ✅ Implement `EventCacheManager` fully
10. ✅ Make EventsSection fetch real events from backend
11. ✅ Implement token refresh logic
12. ✅ Test calendar event synchronization

### **Phase 4 - Security Hardening (2-3 hours)**
13. ✅ Replace XOR encryption with AES-256-GCM
14. ✅ Improve machine ID derivation for license key
15. ✅ Add rate limiting protection
16. ✅ Implement token expiration checks

### **Phase 5 - Configuration & Testing (1-2 hours)**
17. ✅ Create `.env.example` file
18. ✅ Add instructions for getting API keys
19. ✅ Test complete OAuth flow end-to-end
20. ✅ Fix markdown linting issues (optional)

---

## 🚀 NEXT STEPS

**If you provide me with your API keys, I can:**
1. Integrate them into the codebase
2. Fix all the critical compilation errors
3. Implement the broken OAuth callback flow
4. Test the complete calendar integration

**What I need from you:**
```
MICROSOFT_CLIENT_ID = ?
MICROSOFT_CLIENT_SECRET = ?
GOOGLE_CLIENT_ID = ?
GOOGLE_CLIENT_SECRET = ?
```

Or I can create placeholder files and detailed setup instructions if you don't have them yet.

---

## 📊 Summary Stats

| Category | Count |
|----------|-------|
| 🔴 Critical Bugs | 7 |
| 🟠 High Priority | 5 |
| 🟡 Medium Priority | 4 |
| 🟢 Low Priority | 2 |
| **Total Issues** | **18** |

---

**Status:** Backend will NOT compile. Frontend will NOT run. OAuth will NOT work.  
**Recommendation:** Start with Phase 1 fixes immediately.
