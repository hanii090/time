import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { open as openUrl } from '@tauri-apps/api/shell'
import { 
  extractMeetingLink, 
  isEventOngoing, 
  calculateProgress, 
  formatDuration, 
  formatEventTime,
  CalendarEvent
} from '../types/calendar'

export default function EventsSection() {
  const [events, setEvents] = useState<CalendarEvent[]>([])
  const [loading, setLoading] = useState(false)
  const [use12Hour, setUse12Hour] = useState(true)

  useEffect(() => {
    loadSettings()
    loadEvents()
    // Refresh events every minute
    const interval = setInterval(loadEvents, 60000)
    return () => clearInterval(interval)
  }, [])

  const loadSettings = async () => {
    try {
      const settings: any = await invoke('get_app_settings')
      setUse12Hour(settings.use_12_hour)
    } catch (error) {
      console.error('Failed to load settings:', error)
    }
  }

  const loadEvents = async () => {
    try {
      setLoading(true)
      // Get calendar settings to check if calendar is enabled
      const calendarSettings: any = await invoke('get_calendar_settings')
      
      if (!calendarSettings.enabled || calendarSettings.sources.length === 0) {
        setEvents([])
        setLoading(false)
        return
      }

      // Fetch real events from all calendar sources
      let allEvents: CalendarEvent[] = []
      
      for (const source of calendarSettings.sources) {
        if (!source.is_active) continue
        
        try {
          // Try to load cached events from this source
          const sourceEvents: CalendarEvent[] = await invoke('get_calendar_events', {
            source_id: source.id,
            source_type: source.source_type,
          }).catch(() => [])
          
          allEvents = allEvents.concat(sourceEvents)
        } catch (error) {
          console.warn(`Failed to load events from ${source.name}:`, error)
        }
      }

      // Sort events by start time
      allEvents.sort((a, b) => 
        new Date(a.start_time).getTime() - new Date(b.start_time).getTime()
      )

      setEvents(allEvents)
      setLoading(false)
    } catch (error) {
      console.error('Failed to load events:', error)
      setLoading(false)
    }
  }

  const handleEventClick = async (event: CalendarEvent) => {
    const meetingLink = extractMeetingLink(event.description)
    if (meetingLink) {
      try {
        await openUrl(meetingLink)
      } catch (error) {
        console.error('Failed to open meeting link:', error)
      }
    }
  }

  const todayEvents = events.filter((event) => {
    const eventDate = new Date(event.start_time).toDateString()
    const today = new Date().toDateString()
    return eventDate === today
  })

  return (
    <div className="px-6 py-3 border-t border-slate-800">
      <div className="text-xs font-semibold text-slate-400 uppercase tracking-wider mb-2">
        Today's Events
      </div>

      {loading ? (
        <div className="text-xs text-slate-500 py-2">Loading...</div>
      ) : todayEvents.length > 0 ? (
        <div className="space-y-2">
          {todayEvents.map((event) => {
            const ongoing = isEventOngoing(event.start_time, event.end_time, event.timezone)
            const progress = ongoing ? calculateProgress(event.start_time, event.end_time) : 0
            const meetingLink = extractMeetingLink(event.description)
            const duration = formatDuration(event.start_time, event.end_time)
            const time = formatEventTime(event.start_time, use12Hour)

            return (
              <div
                key={event.id}
                onClick={() => handleEventClick(event)}
                className={`flex items-start gap-3 py-1.5 px-2 rounded ${
                  meetingLink ? 'cursor-pointer hover:bg-slate-800 transition' : ''
                }`}
              >
                <div className="flex items-center justify-center w-8 h-8 rounded-lg bg-slate-800 flex-shrink-0">
                  {ongoing ? (
                    <div className="text-xs font-medium text-green-400">●</div>
                  ) : (
                    <span className="text-xs font-medium text-slate-300">●</span>
                  )}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="text-sm text-white font-medium truncate">{event.title}</div>
                  <div className="text-xs text-slate-500">
                    {time} • {duration}
                    {meetingLink && ' • 🔗'}
                  </div>
                  {ongoing && progress > 0 && (
                    <div className="mt-1 w-full bg-slate-700 rounded-full h-1">
                      <div
                        className="bg-green-500 h-1 rounded-full transition-all"
                        style={{ width: `${progress}%` }}
                      />
                    </div>
                  )}
                </div>
              </div>
            )
          })}
        </div>
      ) : (
        <div className="text-xs text-slate-500 py-2">No events scheduled</div>
      )}
    </div>
  )
}
