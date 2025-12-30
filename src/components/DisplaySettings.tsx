import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'

interface AppSettings {
  use_12_hour: boolean
  show_seconds: boolean
}

interface DisplaySettingsProps {
  onClose?: () => void
}

export default function DisplaySettings({ onClose }: DisplaySettingsProps) {
  const [settings, setSettings] = useState<AppSettings | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    loadSettings()
  }, [])

  const loadSettings = async () => {
    try {
      const loaded: AppSettings = await invoke('get_app_settings')
      setSettings(loaded)
      setLoading(false)
    } catch (error) {
      console.error('Failed to load settings:', error)
      setLoading(false)
    }
  }

  const saveSetting = async (newSettings: AppSettings) => {
    try {
      const saved: AppSettings = await invoke('set_app_settings', { settings: newSettings })
      setSettings(saved)
    } catch (error) {
      console.error('Failed to save settings:', error)
    }
  }

  if (loading || !settings) {
    return <div className="text-center text-slate-400">Loading...</div>
  }

  return (
    <div className="p-4 space-y-4">
      <h3 className="text-lg font-semibold text-white">Display Settings</h3>

      {/* 12/24 Hour Format */}
      <div className="flex items-center justify-between">
        <label className="text-sm text-slate-300">12-hour format</label>
        <input
          type="checkbox"
          checked={settings.use_12_hour}
          onChange={(e) => {
            const newSettings = { ...settings, use_12_hour: e.target.checked }
            setSettings(newSettings)
            saveSetting(newSettings)
          }}
          className="w-4 h-4 cursor-pointer"
        />
      </div>

      {/* Show Seconds */}
      <div className="flex items-center justify-between">
        <label className="text-sm text-slate-300">Show seconds</label>
        <input
          type="checkbox"
          checked={settings.show_seconds}
          onChange={(e) => {
            const newSettings = { ...settings, show_seconds: e.target.checked }
            setSettings(newSettings)
            saveSetting(newSettings)
          }}
          className="w-4 h-4 cursor-pointer"
        />
      </div>

      {/* Info text */}
      <div className="text-xs text-slate-500 bg-slate-800/30 rounded p-3">
        <p>These settings control how time is displayed throughout the app.</p>
        <ul className="list-disc list-inside mt-2 space-y-1">
          <li>12/24 hour: Controls time format in all zones</li>
          <li>Show seconds: Adds seconds display to times</li>
        </ul>
      </div>

      {onClose && (
        <button
          onClick={onClose}
          className="w-full mt-4 px-4 py-2 bg-slate-700 hover:bg-slate-600 text-white rounded text-sm transition"
        >
          Close
        </button>
      )}
    </div>
  )
}
