// Calendar Integration Types

export interface CalendarEvent {
  id: string
  title: string
  description: string
  start_time: string  // ISO 8601
  end_time: string    // ISO 8601
  timezone: string
  is_all_day: boolean
  calendar_id: string
  calendar_name: string
}

export interface CalendarEventDisplay {
  id: string
  title: string
  description: string
  start_time: string
  end_time: string
  timezone: string
  is_all_day: boolean
  calendar_id: string
  calendar_name: string
  duration_minutes: number
  progress_percent: number  // 0-100, for ongoing events
  is_ongoing: boolean
  is_upcoming: boolean
  meeting_link?: string
}

export type CalendarSource = 'microsoft' | 'google' | 'local_ics'

export interface CalendarSourceConfig {
  id: string
  source_type: 'microsoft' | 'google' | 'local_ics'
  name: string
  is_active: boolean
  last_sync?: string  // ISO 8601
}

export interface CalendarSettings {
  enabled: boolean
  sources: CalendarSourceConfig[]
}

// Meeting link patterns
export const MEETING_LINK_PATTERNS = {
  zoom: /https:\/\/zoom\.us\/j\/\d+/gi,
  teams: /https:\/\/teams\.microsoft\.com\/l\/meetup-join\/\S+/gi,
  googleMeet: /https:\/\/meet\.google\.com\/[a-z-]+/gi,
}

// Extract meeting link from event description
export function extractMeetingLink(description: string): string | undefined {
  const patterns = [
    /https:\/\/zoom\.us\/j\/\d+/,
    /https:\/\/teams\.microsoft\.com\/l\/meetup-join\/[^\s]+/,
    /https:\/\/meet\.google\.com\/[a-z\-]+/,
  ]

  for (const pattern of patterns) {
    const match = description.match(pattern)
    if (match) {
      return match[0]
    }
  }

  return undefined
}

// Check if event is currently ongoing
export function isEventOngoing(startTime: string, endTime: string, _timezone: string): boolean {
  const now = new Date()
  const start = new Date(startTime)
  const end = new Date(endTime)

  return now >= start && now <= end
}

// Calculate progress percentage for ongoing event
export function calculateProgress(startTime: string, endTime: string): number {
  const now = new Date()
  const start = new Date(startTime)
  const end = new Date(endTime)

  if (now < start || now > end) {
    return 0
  }

  const duration = end.getTime() - start.getTime()
  const elapsed = now.getTime() - start.getTime()

  return (elapsed / duration) * 100
}

// Format duration in minutes
export function formatDuration(startTime: string, endTime: string): string {
  const start = new Date(startTime)
  const end = new Date(endTime)
  const minutes = Math.round((end.getTime() - start.getTime()) / (1000 * 60))

  if (minutes < 60) {
    return `${minutes}m`
  }

  const hours = Math.floor(minutes / 60)
  const mins = minutes % 60

  if (mins === 0) {
    return `${hours}h`
  }

  return `${hours}h ${mins}m`
}

// Format time for display
export function formatEventTime(time: string, use12Hour: boolean): string {
  const date = new Date(time)

  if (use12Hour) {
    return date.toLocaleString('en-US', {
      hour: 'numeric',
      minute: '2-digit',
      hour12: true,
    })
  }

  return date.toLocaleString('en-US', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
}
