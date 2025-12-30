# Time - Windows 11 System Tray Clock App

A polished, minimal system tray application built with **Tauri + React + TypeScript + Tailwind CSS**.

## Phase 1 - Visual Foundation
This phase implements a fully mocked UI with:
- System tray icon with left/right click handlers
- Borderless, rounded-corner popover window
- Time zone list with mock data
- Day/night visual backgrounds
- Time scroller visualization
- Mock calendar events
- Smooth animations and hover states
- Auto-close on outside click
- Dark mode first design

## Requirements

- **Windows 11** (or Windows 10)
- **Rust** (download from https://rustup.rs/)
- **Node.js 16+** (download from https://nodejs.org/)

## Installation & Setup

### 1. Install Rust (if not already installed)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Restart your terminal after installation.

### 2. Install Dependencies
Navigate to the project directory:
```bash
cd /Users/rehan/Desktop/time
npm install
```

### 3. Configure Tauri
Tauri will automatically detect Rust during first run. If needed:
```bash
cargo --version
rustc --version
```

## Running the App

### Development Mode
Starts a dev server with hot reload:
```bash
npm run dev
```

The app will:
- Launch the Tauri dev window
- Show a system tray icon (bottom right on Windows)
- Click the tray icon to open the popover

### Production Build
Create a Windows installer (.msi):
```bash
npm run build
```

The installer will be at: `src-tauri/target/release/bundle/msi/`

## Project Structure

```
time/
├── src/                          # React frontend
│   ├── components/               # React components
│   │   ├── PopoverWindow.tsx     # Main window container
│   │   ├── DayNightVisual.tsx    # Top visual with time
│   │   ├── TimeScroller.tsx      # Hour visualization
│   │   ├── TimeZoneList.tsx      # Timezone list
│   │   └── EventsSection.tsx     # Mock events
│   ├── App.tsx                   # Root React component
│   ├── App.css                   # Animations
│   ├── index.css                 # Global styles
│   └── main.tsx                  # React entry point
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs              # Tauri app setup, tray menu
│   │   └── tray.rs              # System tray logic
│   ├── Cargo.toml               # Rust dependencies
│   └── tauri.conf.json          # Window config
├── index.html                   # HTML entry point
├── vite.config.ts               # Vite bundler config
├── tailwind.config.js           # Tailwind CSS config
├── postcss.config.js            # PostCSS config
├── tsconfig.json                # TypeScript config
└── package.json                 # Node dependencies
```

## Features Implemented

### System Tray
- ✅ Left click: Open popover window
- ✅ Right click: Context menu (Open, Preferences, Quit)
- ✅ Icon in system tray (Windows taskbar hidden)

### UI/UX
- ✅ Borderless, rounded-corner window (380x600px)
- ✅ Transparent background (glassmorphism-ready)
- ✅ Dark mode first design
- ✅ Smooth animations (slide-in, fade-in, pulse)
- ✅ Hover states on timezone items
- ✅ Custom scrollbar styling

### Content
- ✅ Day/night visual backgrounds (changes based on local time)
- ✅ Current time display with seconds
- ✅ Time scroller (24-hour visualization)
- ✅ Mock timezone list (NY, London, Tokyo, Sydney)
- ✅ Mock calendar events with times

### Auto-close
- ✅ Window hides when clicking outside
- ✅ Click tray icon again to toggle visibility

## Customization

### Change Window Size
Edit `src-tauri/tauri.conf.json`:
```json
{
  "windows": [{
    "width": 380,    // Change width
    "height": 600    // Change height
  }]
}
```

### Change Colors
Edit `src/components/DayNightVisual.tsx` and `src/index.css`:
```tsx
// Adjust gradients
gradient-day: background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
gradient-night: background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
```

### Modify Timezones
Edit `src/components/TimeZoneList.tsx`:
```tsx
const timezones = [
  { name: 'Your City', offset: -5, time: '8:42 AM' },
  // Add more...
]
```

### Add/Remove Events
Edit `src/components/EventsSection.tsx`:
```tsx
const events = [
  { time: '2:00 PM', title: 'Your Event', duration: '1h' },
  // Add more...
]
```

## Troubleshooting

### "cargo not found"
Restart your terminal and verify Rust installed:
```bash
rustc --version
cargo --version
```

### "npm packages not installed"
```bash
npm install
```

### Tray icon not showing
- Make sure the app is running: `npm run dev`
- Check Windows system tray (bottom-right clock area)
- Restart the dev server if needed

### Window appears in taskbar
This is configured in `src-tauri/tauri.conf.json` with `"skipTaskbar": true`. Ensure this is set and rebuild.

### Port 5173 already in use
```bash
# Kill the process using the port (macOS/Linux)
lsof -i :5173 | grep -v COMMAND | awk '{print $2}' | xargs kill -9

# Or change port in vite.config.ts
```

## Next Phase Plans
- Real timezone logic with moment.js/luxon
- Calendar API integration
- Settings/preferences screen
- Auto-update mechanism
- Notification system
- Time synchronization

## License
MIT

## Author
Time Team

---

**Current Phase:** Visual Foundation (Phase 1)
**Status:** Complete ✅
**Next:** Backend integration & real data
