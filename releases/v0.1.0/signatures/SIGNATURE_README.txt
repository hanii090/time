# Digital Signature Verification Guide

## What Are Digital Signatures?

Digital signatures prove that:
1. **The file is authentic** - It came from the claimed publisher
2. **The file is intact** - It hasn't been modified
3. **Publisher identity** - The publisher is who they claim to be

## Digital Signature Status: v0.1.0

**Current Status**: ⏳ Not Yet Implemented

**Next Steps**:
- Obtain code signing certificate (~$200-500/year)
- Sign installer with Windows Signtool
- Distribute .sig files alongside installer
- Add public key to release

## Why Not Signed Yet?

1. **Cost**: Professional code signing certificates are expensive
2. **Optional for initial releases**: Checksum verification is sufficient
3. **User base**: Can add in later releases once established

## How Digital Signatures Work

```
1. Publisher creates installer
   ↓
2. Publisher has: Private Key (secret) + Certificate (public)
   ↓
3. Sign with Private Key + hash of file
   ↓
4. Creates: Signature file (.sig)
   ↓
5. User downloads: Installer + Certificate + Signature
   ↓
6. User verifies: Certificate + Signature → Validates installer
   ↓
7. Result: "Publisher: Microsoft" (or trusted name)
```

## When Digital Signatures Appear

**Windows will show 'Unknown Publisher' if unsigned**:
- Installer downloads
- Windows SmartScreen shows warning
- Click "More info" → "Run anyway"
- This is normal for unsigned apps

**With digital signature**:
- Installer downloads
- Windows recognizes publisher
- No SmartScreen warning
- Professional appearance

## Signature Implementation Plan

### Phase 5 (Current): Release v0.1.0
- ✅ MSI installer created
- ✅ Checksums generated (SHA256/SHA512)
- ⏳ Digital signatures (optional, not critical)

### Phase 6: Real Backend APIs
- Can upgrade to code-signed releases
- Add signature verification to updater

### Phase 7: Advanced Features
- Certificate integrated into build process
- Automatic signing on each release

## For Developers: How to Sign Releases

When ready to sign releases on Windows:

### Prerequisites
```
• Code signing certificate (.pfx or .cer file)
• Windows SDK (includes Signtool)
• Administrator access
```

### Signing Process

```bash
# 1. Basic signing
signtool sign /f cert.pfx /p password Time_0.1.0_x64_en-US.msi

# 2. With timestamp (prevents expiration issues)
signtool sign /f cert.pfx /p password /t http://timestamp.example.com \
              Time_0.1.0_x64_en-US.msi

# 3. Verify signature
signtool verify /pa Time_0.1.0_x64_en-US.msi
```

## Alternative: Self-Signed Certificates

For testing only (not for distribution):

```bash
# Create self-signed certificate
New-SelfSignedCertificate -CertStoreLocation Cert:\CurrentUser\My \
  -Subject "Time App" -KeyUsage DigitalSignature

# Export for signing
Export-PfxCertificate -Cert Cert:\... -FilePath cert.pfx -Password (...)

# Sign with self-signed cert
signtool sign /f cert.pfx /p password *.msi
```

**Important**: Self-signed certificates should NOT be used for public releases.

## Code Signing Certificates: Options

### Option 1: Sectigo/Comodo
- **Price**: $49-159/year
- **Support**: 24/7
- **Turnaround**: Hours to days
- **Features**: EV support available

### Option 2: DigiCert
- **Price**: $399-499/year
- **Support**: Premium support
- **Turnaround**: Hours
- **Features**: Extended validation, OV

### Option 3: GlobalSign
- **Price**: $599+/year
- **Support**: Enterprise support
- **Turnaround**: Hours to days
- **Features**: Full suite of certificates

### Option 4: Let's Encrypt (Free)
- **Note**: Only for HTTPS, not code signing
- Not suitable for executable signing

## Current Security Approach

**v0.1.0 (Current)**:
1. ✅ Checksums (SHA256/SHA512)
2. ✅ Open source code (transparency)
3. ✅ Distributed via GitHub (trusted platform)
4. ✅ Settings in standard locations (%APPDATA%)

**Sufficient for**:
- Early adopters
- Tech-savvy users
- Open source community
- Beta testers

**Not sufficient for**:
- Enterprise deployments
- Mainstream distribution
- Windows Store
- Mass consumer distribution

## Future: Enable Auto-Update

Once signatures are in place:

```json
{
  "updater": {
    "active": true,
    "endpoints": ["https://releases.example.com/..."],
    "dialog": true,
    "pubkey": "dW5kZXJzdGFuZGluZ19jcnlwdG9ncmFwaHlfc2lnbmF0dXJl..."
  }
}
```

The updater will:
1. Check for new versions
2. Download update
3. Verify signature using public key
4. Install if signature is valid
5. Abort if signature is invalid

## FAQ

**Q: Is the app safe without digital signatures?**
A: Yes. Checksums verify integrity. Signatures add publisher verification.

**Q: When should I get code signing?**
A: When distributing to non-technical users or enterprises.

**Q: Can users verify these checksums?**
A: Yes. Anyone can verify that their downloaded file matches the checksum.

**Q: How much does code signing cost?**
A: $50-500/year depending on certificate authority.

**Q: Is self-signed certificate okay?**
A: No, for public distribution. Users will get security warnings.

**Q: Can I use GitHub releases without signing?**
A: Yes. GitHub is trusted, and checksums provide verification.

## References

- [Windows Code Signing Documentation](https://docs.microsoft.com/en-us/windows-hardware/drivers/install/digital-signatures)
- [Sectigo Code Signing](https://sectigo.com/ssl-certificates/code-signing)
- [DigiCert Code Signing](https://www.digicert.com/code-signing)
- [Let's Encrypt (HTTPS, not code signing)](https://letsencrypt.org/)

---

**Next Steps**:
1. Verify installer checksums (SHA256.txt)
2. Install from reliable source
3. Check file properties in Windows for publisher info
4. In Phase 6, signatures will be added
