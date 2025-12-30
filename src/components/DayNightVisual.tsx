import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'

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

interface DayNightVisualProps {
  currentTime: Date
  timeOffsetHours?: number
}

export default function DayNightVisual({ currentTime, timeOffsetHours = 0 }: DayNightVisualProps) {
  const [timeInfo, setTimeInfo] = useState<TimeInfo | null>(null)
  const [settings, setSettings] = useState<AppSettings>({ use_12_hour: true, show_seconds: false })

  useEffect(() => {
    loadSettings()
  }, [])

  useEffect(() => {
    fetchLocalTime()
  }, [timeOffsetHours, settings])

  useEffect(() => {
    fetchLocalTime()
    const timer = setInterval(fetchLocalTime, 1000)
    return () => clearInterval(timer)
  }, [timeOffsetHours, settings])

  const loadSettings = async () => {
    try {
      const appSettings: AppSettings = await invoke('get_app_settings')
      setSettings(appSettings)
    } catch (error) {
      console.error('Failed to load settings:', error)
    }
  }

  const fetchLocalTime = async () => {
    try {
      const info: TimeInfo = await invoke('get_local_time', {
        timeOffsetHours,
      })
      setTimeInfo(info)
    } catch (error) {
      console.error('Failed to fetch local time:', error)
    }
  }

  const formatTime = (): string => {
    if (!timeInfo) return '--:--'

    const hours = timeInfo.hours
    const minutes = String(timeInfo.minutes).padStart(2, '0')
    const seconds = String(timeInfo.seconds).padStart(2, '0')

    if (settings.use_12_hour) {
      const h = hours === 0 ? 12 : hours > 12 ? hours - 12 : hours
      const period = hours >= 12 ? 'PM' : 'AM'
      if (settings.show_seconds) {
        return `${String(h).padStart(2, '0')}:${minutes}:${seconds} ${period}`
      } else {
        return `${String(h).padStart(2, '0')}:${minutes} ${period}`
      }
    } else {
      if (settings.show_seconds) {
        return `${String(hours).padStart(2, '0')}:${minutes}:${seconds}`
      } else {
        return `${String(hours).padStart(2, '0')}:${minutes}`
      }
    }
  }

  const isDaytime = timeInfo?.is_daytime ?? (currentTime.getHours() >= 6 && currentTime.getHours() < 18)
  const timeString = formatTime()

  return (
    <div className={`relative h-32 flex flex-col items-center justify-center overflow-hidden ${isDaytime ? 'gradient-day' : 'gradient-night'}`}>
      {/* Background elements */}
      {isDaytime ? (
        <>
          <div className="absolute top-4 right-6 w-12 h-12 bg-yellow-300 rounded-full opacity-80 shadow-lg" />
          <div className="absolute bottom-0 left-0 right-0 h-12 bg-gradient-to-t from-yellow-100 to-transparent opacity-20" />
        </>
      ) : (
        <>
          <div className="absolute top-4 right-6 w-12 h-12 bg-slate-400 rounded-full opacity-60" />
          <div className="absolute bottom-0 left-0 w-6 h-6 bg-slate-500 rounded-full opacity-40" />
          <div className="absolute bottom-8 right-12 w-3 h-3 bg-slate-300 rounded-full opacity-60" />
        </>
      )}

      {/* Time Display */}
      <div className="relative z-10 text-center">
        <div className="text-4xl font-light text-white tracking-tight">{timeString}</div>
        <div className="text-xs text-white/70 mt-2 tracking-widest">LOCAL TIME</div>
      </div>
    </div>
  )
}
