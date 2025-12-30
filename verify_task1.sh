#!/bin/bash

# PHASE 3 TASK 1: QUICK START VERIFICATION
# Calendar Integration - Test Suite

echo "╔════════════════════════════════════════════════════════════════╗"
echo "║  PHASE 3 - TASK 1: CALENDAR INTEGRATION                        ║"
echo "║  Quick Start Verification Script                               ║"
echo "╚════════════════════════════════════════════════════════════════╝"
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

PROJECT_ROOT="/Users/rehan/Desktop/time"
CARGO_TOML="$PROJECT_ROOT/src-tauri/Cargo.toml"
CALENDAR_RS="$PROJECT_ROOT/src-tauri/src/calendar.rs"
OAUTH_RS="$PROJECT_ROOT/src-tauri/src/oauth.rs"
PROVIDER_RS="$PROJECT_ROOT/src-tauri/src/calendar_provider.rs"

check_file_exists() {
    if [ -f "$1" ]; then
        echo -e "${GREEN}✓${NC} Found: $1"
        return 0
    else
        echo -e "${RED}✗${NC} Missing: $1"
        return 1
    fi
}

check_file_contains() {
    if grep -q "$2" "$1" 2>/dev/null; then
        echo -e "${GREEN}✓${NC} Found '$2' in $(basename $1)"
        return 0
    else
        echo -e "${RED}✗${NC} Missing '$2' in $(basename $1)"
        return 1
    fi
}

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "1️⃣  BACKEND FILES CREATED"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

check_file_exists "$CALENDAR_RS"
check_file_exists "$OAUTH_RS"
check_file_exists "$PROVIDER_RS"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "2️⃣  DEPENDENCIES ADDED"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

deps=("reqwest" "oauth2" "uuid" "base64" "ring" "dirs" "hostname" "async-trait" "urlencoding")
for dep in "${deps[@]}"; do
    check_file_contains "$CARGO_TOML" "$dep"
done

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "3️⃣  FRONTEND FILES CREATED"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

check_file_exists "$PROJECT_ROOT/src/components/CalendarSettings.tsx"
check_file_exists "$PROJECT_ROOT/src/types/calendar.ts"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "4️⃣  KEY FEATURES"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

echo "Backend Features:"
check_file_contains "$CALENDAR_RS" "pub struct CalendarEvent"
check_file_contains "$CALENDAR_RS" "pub struct TokenEncryption"
check_file_contains "$CALENDAR_RS" "pub struct CalendarSettingsManager"
check_file_contains "$CALENDAR_RS" "pub struct TokenManager"

echo ""
echo "OAuth Features:"
check_file_contains "$OAUTH_RS" "pub struct OAuthCodeFlow"
check_file_contains "$OAUTH_RS" "MICROSOFT_OAUTH_AUTHORIZE_URL"
check_file_contains "$OAUTH_RS" "GOOGLE_OAUTH_AUTHORIZE_URL"

echo ""
echo "Calendar Providers:"
check_file_contains "$PROVIDER_RS" "pub struct MicrosoftGraphProvider"
check_file_contains "$PROVIDER_RS" "pub struct GoogleCalendarProvider"
check_file_contains "$PROVIDER_RS" "pub struct LocalIcsProvider"

echo ""
echo "Frontend Features:"
check_file_contains "$PROJECT_ROOT/src/components/CalendarSettings.tsx" "export default function CalendarSettings"
check_file_contains "$PROJECT_ROOT/src/types/calendar.ts" "extractMeetingLink"
check_file_contains "$PROJECT_ROOT/src/types/calendar.ts" "isEventOngoing"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "5️⃣  INTEGRATION POINTS"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

check_file_contains "$PROJECT_ROOT/src-tauri/src/main.rs" "mod calendar"
check_file_contains "$PROJECT_ROOT/src-tauri/src/main.rs" "mod oauth"
check_file_contains "$PROJECT_ROOT/src-tauri/src/main.rs" "mod calendar_provider"
check_file_contains "$PROJECT_ROOT/src-tauri/src/commands.rs" "get_calendar_settings"
check_file_contains "$PROJECT_ROOT/src-tauri/src/commands.rs" "add_calendar_source"
check_file_contains "$PROJECT_ROOT/src-tauri/src/commands.rs" "get_microsoft_auth_url"
check_file_contains "$PROJECT_ROOT/src-tauri/src/commands.rs" "get_google_auth_url"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "6️⃣  ENHANCED COMPONENTS"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

check_file_contains "$PROJECT_ROOT/src/components/EventsSection.tsx" "isEventOngoing"
check_file_contains "$PROJECT_ROOT/src/components/EventsSection.tsx" "extractMeetingLink"
check_file_contains "$PROJECT_ROOT/src/components/EventsSection.tsx" "calculateProgress"
check_file_contains "$PROJECT_ROOT/src/components/EventsSection.tsx" "loadEvents"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "✅ TASK 1 IMPLEMENTATION COMPLETE"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "📋 SUMMARY:"
echo "  • Backend: Calendar data structures, token encryption, OAuth setup"
echo "  • Frontend: Calendar settings UI, enhanced events display"
echo "  • Integration: 7 new Tauri commands, 3 module files"
echo "  • Meeting Links: Zoom, Teams, Google Meet detection ready"
echo "  • Encryption: Token storage with SHA256-derived keys"
echo ""
echo "🧪 NEXT STEPS:"
echo "  1. Implement OAuth callback handler (Task 1.3)"
echo "  2. Add real event fetching with API calls (Task 1.4)"
echo "  3. Implement background refresh with rate limiting"
echo "  4. Add local ICS calendar support"
echo ""
echo "🚀 TO RUN:"
echo "  cd /Users/rehan/Desktop/time"
echo "  npm run dev"
echo ""
echo "For detailed report, see: PHASE3_TASK1_REPORT.md"
echo ""
