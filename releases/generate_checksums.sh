#!/bin/bash
# Generate Release Checksums
# This script creates SHA256 and SHA512 checksums for release artifacts
# Useful for code signing and integrity verification

set -e

RELEASE_DIR="/Users/rehan/Desktop/time/releases/v0.1.0"
WINDOWS_DIR="$RELEASE_DIR/windows"
CHECKSUMS_DIR="$RELEASE_DIR/checksums"
ARTIFACTS_DIR="$RELEASE_DIR/artifacts"

echo "════════════════════════════════════════════════════════════"
echo "  Release Checksum Generator v1.0"
echo "════════════════════════════════════════════════════════════"
echo ""

# Check if directories exist
if [ ! -d "$WINDOWS_DIR" ]; then
    echo "❌ Error: Windows directory not found at $WINDOWS_DIR"
    exit 1
fi

if [ ! -d "$CHECKSUMS_DIR" ]; then
    mkdir -p "$CHECKSUMS_DIR"
    echo "✅ Created checksums directory"
fi

# Create artifacts directory if needed
if [ ! -d "$ARTIFACTS_DIR" ]; then
    mkdir -p "$ARTIFACTS_DIR"
    echo "✅ Created artifacts directory"
fi

echo ""
echo "📍 Processing artifacts in: $WINDOWS_DIR"
echo ""

# Find all MSI files
ARTIFACTS=()
for file in "$WINDOWS_DIR"/*.msi; do
    if [ -f "$file" ]; then
        ARTIFACTS+=("$file")
        echo "   Found: $(basename "$file")"
    fi
done

if [ ${#ARTIFACTS[@]} -eq 0 ]; then
    echo ""
    echo "⚠️  No MSI artifacts found. This is normal if not yet built."
    echo "    After running 'npm run build', place artifacts in: $WINDOWS_DIR"
    echo ""
    echo "Creating example structure for future builds..."
fi

echo ""
echo "════════════════════════════════════════════════════════════"
echo "  Checksum Generation Methods"
echo "════════════════════════════════════════════════════════════"
echo ""

# Method 1: SHA256
echo "1️⃣  SHA256 Checksums (Standard)"
echo "   Command: shasum -a 256 <file>"
echo "   Use Case: Standard integrity verification"
echo "   Output: $CHECKSUMS_DIR/SHA256.txt"
echo ""
if [ ${#ARTIFACTS[@]} -gt 0 ]; then
    (cd "$WINDOWS_DIR" && shasum -a 256 *.msi) > "$CHECKSUMS_DIR/SHA256.txt"
    echo "✅ Generated SHA256 checksums:"
    cat "$CHECKSUMS_DIR/SHA256.txt"
else
    echo "   (No artifacts to hash yet)"
fi

echo ""

# Method 2: SHA512
echo "2️⃣  SHA512 Checksums (Enhanced Security)"
echo "   Command: shasum -a 512 <file>"
echo "   Use Case: High-security environments, backup verification"
echo "   Output: $CHECKSUMS_DIR/SHA512.txt"
echo ""
if [ ${#ARTIFACTS[@]} -gt 0 ]; then
    (cd "$WINDOWS_DIR" && shasum -a 512 *.msi) > "$CHECKSUMS_DIR/SHA512.txt"
    echo "✅ Generated SHA512 checksums:"
    cat "$CHECKSUMS_DIR/SHA512.txt"
else
    echo "   (No artifacts to hash yet)"
fi

echo ""

# Create manifest file
MANIFEST="$RELEASE_DIR/MANIFEST.txt"
cat > "$MANIFEST" << 'EOF'
╔════════════════════════════════════════════════════════════════╗
║                    Release Manifest v0.1.0                    ║
║              TIME - Windows 11 System Tray App                ║
║                      Build Date: 2025-12-29                  ║
╚════════════════════════════════════════════════════════════════╝

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

📦 ARTIFACTS

windows/
├── Time_0.1.0_x64_en-US.msi    Main Windows 11 installer
└── INSTALL_README.txt          Installation instructions

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

🔐 VERIFICATION

Checksums:
├── checksums/SHA256.txt         Standard integrity hashes
├── checksums/SHA512.txt         Enhanced security hashes
└── checksums/CHECKSUMS_README.txt  Verification instructions

Signatures (Code Signing - Optional):
├── signatures/*.sig             Digital signatures
└── signatures/SIGNATURE_README.txt Instructions

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

📝 RELEASE NOTES

Version: 0.1.0
Date: December 29, 2025

FEATURES:
✅ System tray integration
✅ Real-time clock display
✅ Multiple timezone support
✅ Calendar integration (mock)
✅ Windows 11 optimized
✅ Polished UI with animations
✅ Settings persistence

IMPROVEMENTS:
✅ Dark mode theme
✅ Smooth transitions
✅ Efficient memory usage
✅ Fast startup

KNOWN ISSUES:
- Calendar APIs not yet live (mock data only)
- Auto-updater endpoint not configured

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

📋 INSTALLATION

1. Download Time_0.1.0_x64_en-US.msi
2. Double-click to open Windows Installer
3. Follow the installation wizard
4. App appears in system tray (bottom-right)
5. Click icon to open

SYSTEM REQUIREMENTS:
- Windows 11 (22000+)
- .NET Framework 4.5+ (pre-installed on Win11)
- 50 MB free disk space

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

🔧 UNINSTALLATION

Settings > Apps > Apps & features > Find "Time" > Uninstall

Or via Control Panel:
Control Panel > Programs > Programs and Features > Time > Uninstall

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

📞 SUPPORT

Documentation: See README.md in project root
Issues: Report via GitHub Issues
Email: support@time-app.local (placeholder)

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
EOF

echo "✅ Created manifest file: $MANIFEST"
echo ""

# Summary
echo "════════════════════════════════════════════════════════════"
echo "  ✅ Checksum Generation Complete"
echo "════════════════════════════════════════════════════════════"
echo ""
echo "📂 Output Files:"
echo "   • $CHECKSUMS_DIR/SHA256.txt"
echo "   • $CHECKSUMS_DIR/SHA512.txt"
echo "   • $MANIFEST"
echo ""
echo "🎯 Next Steps:"
echo "   1. Review the checksums in checksums/SHA256.txt"
echo "   2. Share installer + SHA256.txt with users"
echo "   3. Users can verify: shasum -c SHA256.txt"
echo ""
echo "Optional - Code Signing:"
echo "   • Requires Windows code signing certificate (~\$200-500/year)"
echo "   • Use Windows Signtool: signtool sign /f cert.pfx *.msi"
echo "   • Prevents 'Unknown Publisher' warning on user machines"
echo ""
