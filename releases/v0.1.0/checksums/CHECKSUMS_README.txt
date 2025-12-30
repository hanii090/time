# Checksum Verification Guide

## What are Checksums?

Checksums are fixed-length strings generated from files using mathematical algorithms. They serve to:

- **Verify Integrity**: Ensure files weren't corrupted during download
- **Detect Tampering**: Any modification to the file changes the checksum
- **Quality Assurance**: Confirm you have the exact correct version

## Available Checksums

### SHA256 (Standard)
- **Length**: 64 hexadecimal characters
- **Security**: Industry standard since 2001
- **Speed**: Fast to compute
- **Use Case**: General file verification (recommended for most users)

**File**: `SHA256.txt`

### SHA512 (Enhanced)
- **Length**: 128 hexadecimal characters
- **Security**: Stronger than SHA256
- **Speed**: Slightly slower than SHA256
- **Use Case**: High-security environments, enterprise deployments

**File**: `SHA512.txt`

## How to Verify on Windows

### Method 1: PowerShell (Easiest)

```powershell
# Open PowerShell in the directory with the MSI file

# For SHA256:
(Get-FileHash Time_0.1.0_x64_en-US.msi -Algorithm SHA256).Hash

# For SHA512:
(Get-FileHash Time_0.1.0_x64_en-US.msi -Algorithm SHA512).Hash
```

Then compare the output with the value in `SHA256.txt` or `SHA512.txt`

### Method 2: Command Prompt (Legacy)

```cmd
REM For SHA256 (if you have Windows 11 or later):
certutil -hashfile Time_0.1.0_x64_en-US.msi SHA256

REM For SHA512:
certutil -hashfile Time_0.1.0_x64_en-US.msi SHA512
```

Compare the output with the checksum file.

### Method 3: Using Checksums File Directly

**Windows PowerShell**:
```powershell
# In the directory with both the MSI and SHA256.txt:
Get-Content SHA256.txt

# Compare output manually
```

**Using external tools**:
- Download `HashTab` (Windows Explorer integration)
- Or use `7-Zip` (File Manager > Properties > Hash tab)

## How to Verify on Mac

```bash
# For SHA256:
shasum -a 256 Time_0.1.0_x64_en-US.msi

# For SHA512:
shasum -a 512 Time_0.1.0_x64_en-US.msi
```

Compare with the values in `SHA256.txt`

## How to Verify on Linux

```bash
# For SHA256:
sha256sum Time_0.1.0_x64_en-US.msi

# For SHA512:
sha512sum Time_0.1.0_x64_en-US.msi

# Or batch verify against file:
sha256sum -c SHA256.txt
```

## What the Checksums Look Like

```
SHA256.txt:
f3d4e5c6b7a8d9e0f1g2h3i4j5k6l7m8n9o0p1q2r3s4t5u6v7w8x9y0z1a2b3
  Time_0.1.0_x64_en-US.msi

SHA512.txt:
a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0u1v2w3x4y5z6a7b8c9d0e
1f2g3h4i5j6k7l8m9n0o1p2q3r4s5t6u7v8w9x0y1z2a3b4c5d6e7f8g9h0i1j
  Time_0.1.0_x64_en-US.msi
```

## Common Issues

### Checksum Doesn't Match

**Possible Causes**:
1. **Incomplete Download** - File wasn't fully downloaded
2. **Corruption** - File got corrupted (rare)
3. **Wrong File** - You're comparing against a different version
4. **Case Sensitivity** - Checksums are case-insensitive (A2B3 = a2b3)

**Solution**:
- Re-download the installer
- Verify checksums again
- Try a different download location if provided

### Whitespace Differences

Checksums ignore leading/trailing whitespace. These are equivalent:
```
f3d4e5c6b7a8d9e0f1g2h3i4j5k6l7m8n9o0p1q2r3s4t5u6v7w8x9y0z1a2b3
  f3d4e5c6b7a8d9e0f1g2h3i4j5k6l7m8n9o0p1q2r3s4t5u6v7w8x9y0z1a2b3  
```

## Digital Signatures vs Checksums

| Aspect | Checksum | Digital Signature |
|--------|----------|-------------------|
| Purpose | Detect corruption | Verify authenticity |
| Requires Certificate | No | Yes |
| Proves Publisher | No | Yes |
| Cost | Free | ~$200-500/year |
| Complexity | Simple | Complex |

**When to Use**:
- **Checksums**: Always, for anyone
- **Signatures**: Enterprise environments, official distributions

## Why Trust These Checksums?

1. **Derived from official build** - Created immediately after building
2. **Stored securely** - In the release folder with the installer
3. **Publicly documented** - Available on release pages
4. **Standard algorithms** - SHA256/512 are NIST-approved

## FAQ

**Q: Do I need to verify checksums?**
A: It's recommended but optional. Corrupted downloads are rare but possible.

**Q: What if someone modifies the checksums file?**
A: That's why digital signatures exist (Phase 6). For now, download from trusted sources only.

**Q: Can I use any checksum tool?**
A: Yes, as long as it implements standard SHA256/SHA512 algorithms. Windows built-in tools are reliable.

**Q: Which is more important, SHA256 or SHA512?**
A: SHA256 is sufficient for most users. SHA512 is slightly more secure but slower to compute.

## References

- [SHA-2 (Wikipedia)](https://en.wikipedia.org/wiki/SHA-2)
- [Windows Checksum Tools](https://docs.microsoft.com/en-us/windows/win32/seccrypto/cryptography-functions)
- [NIST Cryptographic Standards](https://csrc.nist.gov/publications/detail/fips/180/4)
