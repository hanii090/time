import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'

interface TrayConfig {
  enabled: boolean
  show_seconds: boolean
  use_12_hour: boolean
  format: 'AbbreviationTime' | 'NameTime' | 'TimeOffset' | 'AbbreviationOffset'
  primary_zone_id: string | null
}

interface TimeZone {
  id: string
  iana_name: string
  display_name: string
  order: number
}

interface TraySettingsProps {
  onClose?: () => void
}

export default function TraySettings({ onClose }: TraySettingsProps) {
  const [config, setConfig] = useState<TrayConfig | null>(null)
  const [zones, setZones] = useState<TimeZone[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    loadSettings()
  }, [])

  const loadSettings = async () => {
    try {
      const [loadedConfig, loadedZones]: [TrayConfig, TimeZone[]] = await Promise.all([
        invoke('get_tray_config'),
        invoke('get_zones'),
      ])
      setConfig(loadedConfig)
      setZones(loadedZones)
      setLoading(false)
    } catch (error) {
      console.error('Failed to load settings:', error)
      setLoading(false)
    }
  }

  const saveConfig = async (newConfig: TrayConfig) => {
    try {
      const saved = await invoke('set_tray_config', { config: newConfig })
      setConfig(saved)
    } catch (error) {
      console.error('Failed to save config:', error)
    }
  }

  if (loading || !config) {
    return <div className="text-center text-slate-400">Loading...</div>
  }

  return (
    <div className="p-4 space-y-4">
      <h3 className="text-lg font-semibold text-white">Tray Display Settings</h3>

      {/* Enable/Disable */}
      <div className="flex items-center justify-between">
        <label className="text-sm text-slate-300">Show time in tray</label>
        <input
          type="checkbox"
          checked={config.enabled}
          onChange={(e) => {
            const newConfig = { ...config, enabled: e.target.checked }
            setConfig(newConfig)
            saveConfig(newConfig)
          }}
          className="w-4 h-4"
        />
      </div>

      {/* Primary Zone Selection */}
      <div>
        <label className="block text-sm text-slate-300 mb-2">Primary Zone</label>
        <select
          value={config.primary_zone_id || ''}
          onChange={(e) => {
            const newConfig = { ...config, primary_zone_id: e.target.value || null }
            setConfig(newConfig)
            saveConfig(newConfig)
          }}
          className="w-full px-3 py-2 bg-slate-800 text-white rounded border border-slate-700 text-sm"
        >
          <option value="">First Zone</option>
          {zones.map((zone) => (
            <option key={zone.id} value={zone.id}>
              {zone.display_name}
            </option>
          ))}
        </select>
      </div>

      {/* Time Format */}
      <div>
        <label className="block text-sm text-slate-300 mb-2">Time Format</label>
        <div className="space-y-2">
          {['AbbreviationTime', 'NameTime', 'TimeOffset', 'AbbreviationOffset'].map((format) => (
            <label key={format} className="flex items-center gap-2 text-sm">
              <input
                type="radio"
                name="format"
                value={format}
                checked={config.format === format}
                onChange={(e) => {
                  const newConfig = { ...config, format: e.target.value as typeof config.format }
                  setConfig(newConfig)
                  saveConfig(newConfig)
                }}
                className="w-4 h-4"
              />
              <span className="text-slate-300">
                {format === 'AbbreviationTime' && 'NY 2:30 PM'}
                {format === 'NameTime' && 'New York 2:30 PM'}
                {format === 'TimeOffset' && '2:30 PM UTC-5'}
                {format === 'AbbreviationOffset' && 'NY UTC-5'}
              </span>
            </label>
          ))}
        </div>
      </div>

      {/* Hour Format */}
      <div className="flex items-center justify-between">
        <label className="text-sm text-slate-300">12-hour format</label>
        <input
          type="checkbox"
          checked={config.use_12_hour}
          onChange={(e) => {
            const newConfig = { ...config, use_12_hour: e.target.checked }
            setConfig(newConfig)
            saveConfig(newConfig)
          }}
          className="w-4 h-4"
        />
      </div>

      {/* Show Seconds */}
      <div className="flex items-center justify-between">
        <label className="text-sm text-slate-300">Show seconds</label>
        <input
          type="checkbox"
          checked={config.show_seconds}
          onChange={(e) => {
            const newConfig = { ...config, show_seconds: e.target.checked }
            setConfig(newConfig)
            saveConfig(newConfig)
          }}
          className="w-4 h-4"
        />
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
