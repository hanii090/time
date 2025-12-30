#!/bin/bash

echo "=================================="
echo "Time App - Windows 11 Setup Guide"
echo "=================================="
echo ""

# Check Rust
echo "🔍 Checking Rust installation..."
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust not found. Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    echo "✅ Rust installed! Please restart your terminal."
    exit 1
else
    echo "✅ Rust found: $(rustc --version)"
fi

# Check Cargo
echo "🔍 Checking Cargo..."
if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo not found"
    exit 1
else
    echo "✅ Cargo found: $(cargo --version)"
fi

# Check Node
echo "🔍 Checking Node.js..."
if ! command -v node &> /dev/null; then
    echo "❌ Node.js not found. Download from https://nodejs.org/"
    exit 1
else
    echo "✅ Node.js found: $(node --version)"
fi

# Check npm
echo "🔍 Checking npm..."
if ! command -v npm &> /dev/null; then
    echo "❌ npm not found"
    exit 1
else
    echo "✅ npm found: $(npm --version)"
fi

echo ""
echo "=================================="
echo "✅ All dependencies installed!"
echo "=================================="
echo ""
echo "Next steps:"
echo "1. cd /Users/rehan/Desktop/time"
echo "2. npm run dev"
echo ""
echo "The app will launch on Windows."
echo "Click the system tray icon to open the popover."
