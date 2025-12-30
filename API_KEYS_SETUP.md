# 🔐 API Keys Setup Guide

## Quick Start

This document explains how to obtain and configure API keys for the Time app to work with real calendars.

---

## Option 1: Let Me Fix It With Your Keys

If you have the API keys ready:

```
Microsoft:
  Client ID: _______________
  Client Secret: _______________

Google:
  Client ID: _______________
  Client Secret: _______________
```

Provide these and I'll integrate them into the codebase immediately.

---

## Option 2: Self-Service Setup

### Microsoft Outlook/Office 365

#### Step 1: Create Azure App
1. Go to **[Azure Portal](https://portal.azure.com)**
2. Sign in with your Microsoft account
3. Search for **"App registrations"** in the top search bar
4. Click **"New registration"**

#### Step 2: Register Application
- **Name:** `Time Clock App` (or any name)
- **Supported account types:** Select "Accounts in any organizational directory (Any Azure AD directory - Multitenant)"
- **Redirect URI:** 
  - Platform: Web
  - URI: `http://localhost:3000/callback`
- Click **Register**

#### Step 3: Get Credentials
In the overview page:
- Copy **Application (client) ID** - save this as `MICROSOFT_CLIENT_ID`

Then:
1. Go to **Certificates & secrets** (left sidebar)
2. Click **New client secret**
3. Description: `time-app-secret`
4. Expiration: 24 months
5. Click **Add**
6. Copy the **Value** - save this as `MICROSOFT_CLIENT_SECRET`

⚠️ You can only see the secret once! Copy it immediately.

#### Step 4: Grant Permissions
1. Go to **API permissions** (left sidebar)
2. Click **Add a permission**
3. Select **Microsoft Graph**
4. Choose **Delegated permissions**
5. Search for **`Calendars.Read`**
6. Check the box and click **Add permissions**

7. (Optional) If you're admin: Click **Grant admin consent for...**

#### Step 5: Test Credentials
You now have:
```
MICROSOFT_CLIENT_ID = xxxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxx
MICROSOFT_CLIENT_SECRET = xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

---

### Google Calendar API

#### Step 1: Create Google Cloud Project
1. Go to **[Google Cloud Console](https://console.cloud.google.com)**
2. Sign in with your Google account
3. At the top, click the **Project dropdown**
4. Click **NEW PROJECT**
5. Name: `Time Clock App`
6. Click **CREATE**

#### Step 2: Enable Calendar API
1. In the search bar, search for **`Google Calendar API`**
2. Click on it
3. Click **ENABLE**

#### Step 3: Create OAuth 2.0 Credentials
1. Go to **APIs & Services** → **Credentials** (left sidebar)
2. Click **+ CREATE CREDENTIALS**
3. Select **OAuth client ID**
4. If prompted, configure OAuth consent screen first:
   - Click **CONFIGURE CONSENT SCREEN**
   - User type: **External**
   - Click **CREATE**
   
5. Fill in the consent screen:
   - App name: `Time Clock App`
   - User support email: your-email@gmail.com
   - Developer contact: your-email@gmail.com
   - Click **SAVE AND CONTINUE**
   
6. On Scopes page:
   - Click **ADD OR REMOVE SCOPES**
   - Search for `calendar`
   - Select `https://www.googleapis.com/auth/calendar.readonly`
   - Click **UPDATE**
   - Click **SAVE AND CONTINUE**

7. Back to credentials, click **+ CREATE CREDENTIALS** → **OAuth client ID**
8. Application type: **Desktop application**
9. Name: `time-app-desktop`
10. Click **CREATE**

#### Step 4: Download Credentials
1. Click the download icon (⬇️) next to your created credential
2. A JSON file will download - open it
3. Find and copy:
   - `client_id` - save as `GOOGLE_CLIENT_ID`
   - `client_secret` - save as `GOOGLE_CLIENT_SECRET`

You now have:
```
GOOGLE_CLIENT_ID = xxxxxxxxx-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.apps.googleusercontent.com
GOOGLE_CLIENT_SECRET = GOCSPX-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

---

## Configuration in the App

### Option A: Environment Variables (Recommended)

Create `.env` file in `/Users/rehan/Desktop/time/`:

```env
# Microsoft
MICROSOFT_CLIENT_ID=your_client_id_here
MICROSOFT_CLIENT_SECRET=your_client_secret_here

# Google
GOOGLE_CLIENT_ID=your_client_id_here
GOOGLE_CLIENT_SECRET=your_client_secret_here
```

Then I can update the Rust code to read from environment:

```rust
pub fn get_microsoft_auth_url(client_id: String) -> String {
    let secret = std::env::var("MICROSOFT_CLIENT_SECRET").unwrap_or_default();
    let flow = OAuthCodeFlow::new_microsoft(client_id, secret);
    // ...
}
```

### Option B: Hardcoded (For Testing Only)

I can hardcode them in the source:

```rust
const MICROSOFT_CLIENT_ID: &str = "your_client_id";
const MICROSOFT_CLIENT_SECRET: &str = "your_client_secret";
const GOOGLE_CLIENT_ID: &str = "your_client_id";
const GOOGLE_CLIENT_SECRET: &str = "your_client_secret";
```

⚠️ **Never commit secrets to Git!** Use Option A for production.

### Option C: Runtime Configuration

Store in `~/.config/time-app/credentials.json`:

```json
{
  "microsoft": {
    "client_id": "your_id",
    "client_secret": "your_secret"
  },
  "google": {
    "client_id": "your_id",
    "client_secret": "your_secret"
  }
}
```

Then load at startup:

```rust
pub fn load_credentials() -> Result<Credentials, String> {
    let config_path = dirs::home_dir()
        .unwrap()
        .join(".config")
        .join("time-app")
        .join("credentials.json");
    
    let content = std::fs::read_to_string(config_path)?;
    serde_json::from_str(&content)
}
```

---

## Testing the Integration

### 1. Check API Keys Are Loaded
```bash
# Add debug output in Rust
println!("Microsoft Client ID: {}", std::env::var("MICROSOFT_CLIENT_ID").unwrap());
println!("Google Client ID: {}", std::env::var("GOOGLE_CLIENT_ID").unwrap());
```

### 2. Test OAuth URL Generation
```rust
#[test]
fn test_oauth_urls() {
    let microsoft_id = std::env::var("MICROSOFT_CLIENT_ID").unwrap();
    let google_id = std::env::var("GOOGLE_CLIENT_ID").unwrap();
    
    let microsoft_url = get_microsoft_auth_url(microsoft_id);
    let google_url = get_google_auth_url(google_id);
    
    println!("Microsoft URL: {}", microsoft_url);
    println!("Google URL: {}", google_url);
    
    assert!(microsoft_url.contains("login.microsoftonline.com"));
    assert!(google_url.contains("accounts.google.com"));
}
```

### 3. Test Callback Handling
```bash
# Simulate OAuth redirect
http://localhost:3000/callback?code=AUTH_CODE&state=RANDOM_STATE
```

---

## Common Issues

### "Invalid Client ID"
- Copy-pasted wrong ID
- Used Client Secret instead of Client ID
- Check exact string in Azure/Google console

### "Redirect URI mismatch"
- Registered `http://localhost:3000/callback` in Azure/Google
- Must match exactly what app sends
- Case-sensitive!

### "Invalid credentials"
- Secret expired (Google/Azure secret expire)
- Generate new secret and update
- Test with curl:

```bash
curl -X POST \
  -d "client_id=YOUR_ID" \
  -d "client_secret=YOUR_SECRET" \
  -d "code=AUTH_CODE" \
  -d "grant_type=authorization_code" \
  https://oauth2.googleapis.com/token
```

### "Unauthorized"
- Didn't grant calendar permissions
- Go back to Azure/Google and add `Calendars.Read` permission
- Clear browser cookies and try again

---

## Security Best Practices

1. **Never commit secrets** to Git
2. **Use different credentials** for dev/production
3. **Rotate secrets** every 90 days
4. **Use HTTPS** in production (not http://localhost)
5. **Store secrets** in encrypted files, not plaintext
6. **Limit scopes** - only request `Calendars.Read`, not full access

---

## Next Steps

1. **Get the API keys** using the instructions above
2. **Send them to me** in the chat
3. **I'll integrate them** into the codebase
4. **Fix all compilation errors**
5. **Test the full OAuth flow**
6. **Deploy and verify it works**

Ready to proceed? 🚀
