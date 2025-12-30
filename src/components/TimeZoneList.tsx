import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'

interface TimeZone {
  id: string
  iana_name: string
  display_name: string
  order: number
}

interface TimeInfo {
  hours: number
  minutes: number
  seconds: number
  date: string
  is_daytime: boolean
  utc_offset: string
}

interface AppSettings {
  use_12_hour: boolean
  show_seconds: boolean
}

interface TimeZoneWithInfo extends TimeZone {
  time_info?: TimeInfo
}

interface TimeZoneListProps {
  timeOffsetHours?: number
}

export default function TimeZoneList({ timeOffsetHours = 0 }: TimeZoneListProps) {
  const [timezones, setTimezones] = useState<TimeZoneWithInfo[]>([])
  const [settings, setSettings] = useState<AppSettings>({ use_12_hour: true, show_seconds: false })
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    loadZones()
    loadSettings()
  }, [])

  useEffect(() => {
    refreshTimes()
    const timer = setInterval(refreshTimes, 1000)
    return () => clearInterval(timer)
  }, [timezones, timeOffsetHours, settings])

  const loadZones = async () => {
    try {
      const zones: TimeZone[] = await invoke('get_zones')
      setTimezones(zones)
      setLoading(false)
    } catch (error) {
      console.error('Failed to load zones:', error)
      setLoading(false)
    }
  }

  const loadSettings = async () => {
    try {
      const appSettings: AppSettings = await invoke('get_app_settings')
      setSettings(appSettings)
    } catch (error) {
      console.error('Failed to load settings:', error)
    }
  }

  const refreshTimes = async () => {
    if (timezones.length === 0) return

    try {
      const updated = await Promise.all(
        timezones.map(async (tz) => {
          try {
            const time_info: TimeInfo = await invoke('get_zone_time', {
              zoneId: tz.id,
              timeOffsetHours,
            })
            return { ...tz, time_info }
          } catch {
            return tz
          }
        })
      )
      setTimezones(updated)
    } catch (error) {
      console.error('Failed to refresh times:', error)
    }
  }

  const formatTime = (info: TimeInfo): string => {
    const hours = String(info.hours).padStart(2, '0')
    const minutes = String(info.minutes).padStart(2, '0')
    const seconds = String(info.seconds).padStart(2, '0')

    if (settings.use_12_hour) {
      const h = info.hours === 0 ? 12 : info.hours > 12 ? info.hours - 12 : info.hours
      const period = info.hours >= 12 ? 'PM' : 'AM'
      if (settings.show_seconds) {
        return `${String(h).padStart(2, '0')}:${minutes}:${seconds} ${period}`
      } else {
        return `${String(h).padStart(2, '0')}:${minutes} ${period}`
      }
    } else {
      if (settings.show_seconds) {
        return `${hours}:${minutes}:${seconds}`
      } else {
        return `${hours}:${minutes}`
      }
    }
  }


  if (loading) {
    return (
      <div className="flex-1 overflow-y-auto px-4 py-3 flex items-center justify-center">
        <div className="text-sm text-slate-400">Loading zones...</div>
      </div>
    )
  }

  return (
    <div className="flex-1 overflow-y-auto px-4 py-3 space-y-2">
      {timezones.length === 0 ? (
        <div className="text-center text-sm text-slate-400 py-4">No time zones added</div>
      ) : (
        timezones.map((tz) => (
          <div
            key={tz.id}
            className="timezone-item px-3 py-2.5 rounded-lg bg-slate-800/40 hover:bg-slate-800/60 cursor-pointer transition-colors"
          >
            <div className="flex items-center justify-between">
              <div>
                <div className="text-sm font-medium text-white">{tz.display_name}</div>
                <div className="text-xs text-slate-400">UTC {tz.time_info?.utc_offset || ''}</div>
              </div>
              <div className="text-right">
                <div className="text-sm font-medium text-slate-200">
                  {tz.time_info ? formatTime(tz.time_info) : '--:--'}
                </div>
                <div className="text-xs text-slate-500">{tz.time_info?.date || ''}</div>
              </div>
            </div>
          </div>
        ))
      )}
    </div>
  )
}

