import { useState, useEffect } from 'react'
import TimeZoneList from './TimeZoneList'
import DayNightVisual from './DayNightVisual'
import TimeScroller from './TimeScroller'
import EventsSection from './EventsSection'
import DisplaySettings from './DisplaySettings'
import TraySettings from './TraySettings'
import CalendarSettings from './CalendarSettings'
import NotificationSettings from './NotificationSettings'
import LicenseSettings from './LicenseSettings'

type ViewMode = 'clock' | 'display' | 'tray' | 'calendar' | 'notifications' | 'license'

export default function PopoverWindow() {
  const [currentTime, setCurrentTime] = useState(new Date())
  const [timeOffsetHours, setTimeOffsetHours] = useState(0)
  const [viewMode, setViewMode] = useState<ViewMode>('clock')

  useEffect(() => {
    const timer = setInterval(() => setCurrentTime(new Date()), 1000)
    return () => clearInterval(timer)
  }, [])

  return (
    <div className="app-container w-[380px] bg-gradient-to-b from-slate-900 to-slate-950 rounded-2xl overflow-hidden flex flex-col shadow-2xl">
      {/* Main Clock View */}
      {viewMode === 'clock' && (
        <>
          <div className="h-[600px] flex flex-col">
            {/* Header with day/night visual */}
            <DayNightVisual currentTime={currentTime} timeOffsetHours={timeOffsetHours} />

            {/* Time Scroller */}
            <TimeScroller currentTime={currentTime} timeOffsetHours={timeOffsetHours} onOffsetChange={setTimeOffsetHours} />

            {/* Divider */}
            <div className="h-px bg-gradient-to-r from-transparent via-slate-700 to-transparent" />

            {/* Time Zone List */}
            <TimeZoneList timeOffsetHours={timeOffsetHours} />

            {/* Divider */}
            <div className="h-px bg-gradient-to-r from-transparent via-slate-700 to-transparent" />

            {/* Events Section */}
            <EventsSection />
          </div>

          {/* Settings Button Footer */}
          <div className="p-2 bg-slate-950/50 border-t border-slate-700 flex gap-1 flex-wrap justify-center">
            <button
              onClick={() => setViewMode('display')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
              title="Display settings"
            >
              Display
            </button>
            <button
              onClick={() => setViewMode('tray')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
              title="Tray settings"
            >
              Tray
            </button>
            <button
              onClick={() => setViewMode('calendar')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
              title="Calendar integration"
            >
              Calendar
            </button>
            <button
              onClick={() => setViewMode('notifications')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
              title="Notification settings"
            >
              Notify
            </button>
            <button
              onClick={() => setViewMode('license')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
              title="License management"
            >
              License
            </button>
          </div>
        </>
      )}

      {/* Display Settings View */}
      {viewMode === 'display' && (
        <div className="h-[600px] overflow-y-auto">
          <div className="sticky top-0 bg-slate-900 z-10 p-2 border-b border-slate-700 flex gap-2">
            <button
              onClick={() => setViewMode('clock')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
            >
              ← Back
            </button>
            <h2 className="text-sm font-semibold text-white flex-1">Display Settings</h2>
          </div>
          <DisplaySettings onClose={() => setViewMode('clock')} />
        </div>
      )}

      {/* Tray Settings View */}
      {viewMode === 'tray' && (
        <div className="h-[600px] overflow-y-auto">
          <div className="sticky top-0 bg-slate-900 z-10 p-2 border-b border-slate-700 flex gap-2">
            <button
              onClick={() => setViewMode('clock')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
            >
              ← Back
            </button>
            <h2 className="text-sm font-semibold text-white flex-1">Tray Settings</h2>
          </div>
          <TraySettings onClose={() => setViewMode('clock')} />
        </div>
      )}

      {/* Calendar Settings View */}
      {viewMode === 'calendar' && (
        <div className="h-[600px] overflow-y-auto">
          <div className="sticky top-0 bg-slate-900 z-10 p-2 border-b border-slate-700 flex gap-2">
            <button
              onClick={() => setViewMode('clock')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
            >
              ← Back
            </button>
            <h2 className="text-sm font-semibold text-white flex-1">Calendar Settings</h2>
          </div>
          <CalendarSettings onClose={() => setViewMode('clock')} />
        </div>
      )}

      {/* Notification Settings View */}
      {viewMode === 'notifications' && (
        <div className="h-[600px] overflow-y-auto">
          <div className="sticky top-0 bg-slate-900 z-10 p-2 border-b border-slate-700 flex gap-2">
            <button
              onClick={() => setViewMode('clock')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
            >
              ← Back
            </button>
            <h2 className="text-sm font-semibold text-white flex-1">Notifications</h2>
          </div>
          <NotificationSettings onClose={() => setViewMode('clock')} />
        </div>
      )}

      {/* License Settings View */}
      {viewMode === 'license' && (
        <div className="h-[600px] overflow-y-auto">
          <div className="sticky top-0 bg-slate-900 z-10 p-2 border-b border-slate-700 flex gap-2">
            <button
              onClick={() => setViewMode('clock')}
              className="px-2 py-1 text-xs bg-slate-700 hover:bg-slate-600 text-slate-100 rounded transition"
            >
              ← Back
            </button>
            <h2 className="text-sm font-semibold text-white flex-1">License</h2>
          </div>
          <LicenseSettings onClose={() => setViewMode('clock')} />
        </div>
      )}
    </div>
  )
}
