#!/bin/bash
# Test and verify the Time app is ready to run

echo "=================================="
echo "📋 Time App - Verification Script"
echo "=================================="
echo ""

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Counter
PASS=0
FAIL=0

# Test 1: Project structure
echo "🔍 Checking project structure..."
FILES_TO_CHECK=(
  "src/App.tsx"
  "src/main.tsx"
  "src/index.css"
  "src/App.css"
  "src/components/PopoverWindow.tsx"
  "src/components/DayNightVisual.tsx"
  "src/components/TimeZoneList.tsx"
  "src/components/TimeScroller.tsx"
  "src/components/EventsSection.tsx"
  "src-tauri/src/main.rs"
  "src-tauri/src/tray.rs"
  "src-tauri/Cargo.toml"
  "src-tauri/tauri.conf.json"
  "src-tauri/build.rs"
  "index.html"
  "package.json"
  "vite.config.ts"
  "tailwind.config.js"
  "postcss.config.js"
  "tsconfig.json"
)

for file in "${FILES_TO_CHECK[@]}"; do
  if [ -f "$file" ]; then
    echo "  ✅ $file"
    ((PASS++))
  else
    echo "  ❌ $file"
    ((FAIL++))
  fi
done

echo ""

# Test 2: Node modules
echo "🔍 Checking npm dependencies..."
if [ -d "node_modules" ]; then
  echo "  ✅ node_modules exists"
  ((PASS++))
else
  echo "  ❌ node_modules missing - run 'npm install'"
  ((FAIL++))
fi

# Test 3: Key packages
echo "🔍 Checking key packages..."
PACKAGES=(
  "react"
  "react-dom"
  "typescript"
  "tailwindcss"
  "vite"
)

for pkg in "${PACKAGES[@]}"; do
  if [ -d "node_modules/$pkg" ]; then
    echo "  ✅ $pkg installed"
    ((PASS++))
  else
    echo "  ❌ $pkg not found - run 'npm install'"
    ((FAIL++))
  fi
done

echo ""

# Test 4: Tools
echo "🔍 Checking system tools..."
if command -v node &> /dev/null; then
  echo "  ✅ Node.js: $(node --version)"
  ((PASS++))
else
  echo "  ❌ Node.js not found - download from https://nodejs.org"
  ((FAIL++))
fi

if command -v npm &> /dev/null; then
  echo "  ✅ npm: $(npm --version)"
  ((PASS++))
else
  echo "  ❌ npm not found"
  ((FAIL++))
fi

# Test Rust (optional for macOS, required for building)
if command -v rustc &> /dev/null; then
  echo "  ✅ Rust: $(rustc --version)"
  ((PASS++))
else
  echo "  ⚠️  Rust not installed (required for building on Windows)"
  echo "     Install from: https://rustup.rs"
fi

echo ""
echo "=================================="
if [ $FAIL -eq 0 ]; then
  echo -e "${GREEN}✅ All checks passed!${NC}"
else
  echo -e "${RED}❌ $FAIL checks failed${NC}"
fi
echo "=================================="
echo ""

if [ $FAIL -eq 0 ]; then
  echo "📝 Next steps:"
  echo "  1. cd /Users/rehan/Desktop/time"
  echo "  2. npm run dev"
  echo ""
  echo "The app will launch with a system tray icon."
  echo "Click the icon to open the popover window."
else
  echo "⚠️  Please fix the failed checks before running the app."
fi
