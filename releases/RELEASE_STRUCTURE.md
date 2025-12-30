# Release Structure & Distribution Guide

## Directory Layout

```
releases/
├── v0.1.0/
│   ├── windows/
│   │   ├── Time_0.1.0_x64_en-US.msi      # Main installer
│   │   ├── Time_0.1.0_x64_en-US.exe      # Standalone executable (optional)
│   │   └── INSTALL_README.txt
│   ├── checksums/
│   │   ├── SHA256.txt                    # SHA256 checksums for all artifacts
│   │   ├── SHA512.txt                    # SHA512 checksums for all artifacts
│   │   └── CHECKSUMS_README.txt
│   ├── signatures/
│   │   ├── Time_0.1.0_x64_en-US.msi.sig  # Code signature for installer
│   │   ├── SHA256.txt.sig                # Signature for checksums file
│   │   └── SIGNATURE_README.txt
│   └── RELEASE_NOTES.md
└── README.md
```

## Build Artifacts Explanation

### Windows MSI Installer
- **File**: `Time_0.1.0_x64_en-US.msi`
- **Purpose**: Distributable installer for Windows 11
- **Contains**: Application binary, dependencies, registry entries
- **Installation**: Users double-click → Windows installer runs → App installs
- **Size**: ~50-80 MB (depends on bundled dependencies)

### Checksums
- **SHA256**: 256-bit hash for integrity verification (standard)
- **SHA512**: 512-bit hash for enhanced security verification
- **Purpose**: Users can verify artifacts weren't tampered with during download

### Digital Signatures
- **Format**: .sig files (requires certificate for signing)
- **Purpose**: Proves authenticity and publisher identity
- **Requirements**: Code signing certificate (expensive, optional for initial releases)

## Release Workflow

### 1. Build Phase
```bash
npm run build
# Outputs: src-tauri/target/release/bundle/msi/Time_0.1.0_x64_en-US.msi
```

### 2. Copy Phase
```bash
cp src-tauri/target/release/bundle/msi/Time_0.1.0_x64_en-US.msi \
   releases/v0.1.0/windows/
```

### 3. Generate Checksums
```bash
cd releases/v0.1.0/windows/
shasum -a 256 *.msi > ../checksums/SHA256.txt
shasum -a 512 *.msi > ../checksums/SHA512.txt
```

### 4. Sign (Optional - requires certificate)
```bash
signtool sign /f mycert.pfx /p password /t http://timestamp.example.com \
              Time_0.1.0_x64_en-US.msi
```

### 5. Create Release Notes
```
releases/v0.1.0/RELEASE_NOTES.md
- Version: 0.1.0
- Date: 2025-12-29
- Features added
- Bug fixes
- Known issues
```

## Verification Process for Users

### Check Integrity
```bash
# Download installer and checksums file
# On Windows (PowerShell)
(Get-FileHash Time_0.1.0_x64_en-US.msi -Algorithm SHA256).Hash

# Compare with SHA256.txt
# Should match the hash in the file
```

### Check Signature
```bash
# Windows: Use Signtool
signtool verify /pa Time_0.1.0_x64_en-US.msi

# PowerShell: Check digital signature
Get-AuthenticodeSignature -FilePath Time_0.1.0_x64_en-US.msi
```

## Distribution Channels

### Option 1: GitHub Releases
- Upload .msi + checksums to GitHub Releases page
- Automatic update notifications can point here

### Option 2: Self-Hosted
- Host on your server/CDN
- Configure updater endpoint in tauri.conf.json

### Option 3: Windows Package Manager
- Submit to `winget` (Windows Package Manager)
- Users: `winget install Time`

### Option 4: Microsoft Store
- Higher visibility but more review requirements
- Better integration with Windows 11

## File Naming Convention

```
{ProductName}_{Version}_{Architecture}_{Language}.{ext}

Examples:
- Time_0.1.0_x64_en-US.msi     (English, 64-bit)
- Time_0.1.0_x86_en-US.msi     (32-bit version)
- Time_0.1.0_x64_de-DE.msi     (German localization)
```

## Release Checklist

- [ ] Code is tested and working
- [ ] TypeScript compiles without errors
- [ ] Cargo builds without errors
- [ ] Changelog updated
- [ ] Version number incremented in package.json and Cargo.toml
- [ ] MSI installer generated
- [ ] Checksums generated (SHA256 + SHA512)
- [ ] Digital signatures created (if applicable)
- [ ] Release notes written
- [ ] Artifacts uploaded to distribution channel
- [ ] Update endpoint configured (if using auto-updater)
- [ ] Users notified about new release

## Security Best Practices

1. **Always include checksums** - Allow users to verify integrity
2. **Use HTTPS** - Only serve artifacts over secure connections
3. **Code signing** - Invest in certificate after initial releases
4. **Changelog transparency** - Document all changes and security fixes
5. **Version control** - Tag releases in git for tracking
6. **Backup artifacts** - Keep copies of old releases for rollback

## Auto-Update Configuration

In `src-tauri/tauri.conf.json`:
```json
{
  "updater": {
    "active": true,
    "endpoints": [
      "https://your-domain.com/releases/update/{{target}}/{{current_version}}"
    ],
    "dialog": true,
    "pubkey": "your-public-key-for-signature-verification"
  }
}
```

The updater will:
1. Check for new versions at the endpoint
2. Download the update
3. Verify checksums
4. Verify signatures (if pubkey provided)
5. Install and restart application
