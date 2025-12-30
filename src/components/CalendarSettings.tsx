import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { open as openUrl } from '@tauri-apps/api/shell'

interface CalendarSourceConfig {
  id: string
  source_type: string
  name: string
  is_active: boolean
  last_sync?: string
}

interface CalendarSettings {
  enabled: boolean
  sources: CalendarSourceConfig[]
}

interface CalendarSettingsProps {
  onClose?: (() => void) | undefined
}

export default function CalendarSettings({ onClose: _onClose }: CalendarSettingsProps) {
  const [settings, setSettings] = useState<CalendarSettings | null>(null)
  const [loading, setLoading] = useState(true)
  const [showMicrosoftAuth, setShowMicrosoftAuth] = useState(false)
  const [showGoogleAuth, setShowGoogleAuth] = useState(false)
  const [microsoftClientId, setMicrosoftClientId] = useState('')
  const [googleClientId, setGoogleClientId] = useState('')
  const [microsoftSecret, setMicrosoftSecret] = useState('')
  const [googleSecret, setGoogleSecret] = useState('')
  const [authInProgress, setAuthInProgress] = useState(false)

  useEffect(() => {
    loadSettings()
  }, [])

  const loadSettings = async () => {
    try {
      const loaded: CalendarSettings = await invoke('get_calendar_settings')
      setSettings(loaded)
      setLoading(false)
    } catch (error) {
      console.error('Failed to load calendar settings:', error)
      setLoading(false)
    }
  }

  const toggleCalendar = async (enabled: boolean) => {
    try {
      const result: CalendarSettings = await invoke('set_calendar_enabled', { enabled })
      setSettings(result)
    } catch (error) {
      console.error('Failed to toggle calendar:', error)
    }
  }

  const handleRemoveSource = async (sourceId: string) => {
    try {
      const result: CalendarSettings = await invoke('remove_calendar_source', {
        sourceId,
      })
      setSettings(result)
    } catch (error) {
      console.error('Failed to remove source:', error)
    }
  }

  const handleToggleSource = async (sourceId: string, isActive: boolean) => {
    try {
      const result: CalendarSettings = await invoke('toggle_calendar_source', {
        sourceId,
        isActive: !isActive,
      })
      setSettings(result)
    } catch (error) {
      console.error('Failed to toggle source:', error)
    }
  }

  const handleMicrosoftAuth = async () => {
    if (!microsoftClientId.trim()) {
      alert('Please enter your Microsoft Client ID')
      return
    }
    if (!microsoftSecret.trim()) {
      alert('Please enter your Microsoft Client Secret')
      return
    }

    try {
      setAuthInProgress(true)
      const authUrl: string = await invoke('get_microsoft_auth_url', {
        clientId: microsoftClientId,
      })
      openUrl(authUrl).catch(console.error)
      
      // Start polling for token
      pollForToken('microsoft', microsoftClientId, microsoftSecret)
      setShowMicrosoftAuth(false)
    } catch (error) {
      console.error('Failed to get auth URL:', error)
      setAuthInProgress(false)
    }
  }

  const handleGoogleAuth = async () => {
    if (!googleClientId.trim()) {
      alert('Please enter your Google Client ID')
      return
    }
    if (!googleSecret.trim()) {
      alert('Please enter your Google Client Secret')
      return
    }

    try {
      setAuthInProgress(true)
      const authUrl: string = await invoke('get_google_auth_url', {
        clientId: googleClientId,
      })
      openUrl(authUrl).catch(console.error)
      
      // Start polling for token
      pollForToken('google', googleClientId, googleSecret)
      setShowGoogleAuth(false)
    } catch (error) {
      console.error('Failed to get auth URL:', error)
      setAuthInProgress(false)
    }
  }

  const pollForToken = async (provider: string, _clientId: string, _clientSecret: string) => {
    // In a real implementation, the /callback would be handled by a server
    // For now, we'll show a message asking user to complete the OAuth flow
    let attempts = 0
    const maxAttempts = 120 // 2 minutes

    const checkInterval = setInterval(async () => {
      attempts++
      try {
        const hasSaved: boolean = await invoke('check_token_saved', {
          provider,
        })
        
        if (hasSaved) {
          clearInterval(checkInterval)
          setAuthInProgress(false)
          await loadSettings()
          alert(`Successfully connected to ${provider}!`)
        } else if (attempts >= maxAttempts) {
          clearInterval(checkInterval)
          setAuthInProgress(false)
          alert('OAuth timeout. Please try again.')
        }
      } catch (error) {
        console.error('Error checking token:', error)
      }
    }, 1000)
  }

  const handleManualRefresh = async () => {
    try {
      setLoading(true)
      await invoke('manual_refresh_calendars')
      await loadSettings()
      setLoading(false)
      alert('Calendars refreshed!')
    } catch (error) {
      console.error('Failed to refresh calendars:', error)
      setLoading(false)
    }
  }

  if (loading || !settings) {
    return <div className="text-center text-slate-400 p-4">Loading...</div>
  }

  return (
    <div className="p-4 space-y-4 max-h-[500px] overflow-y-auto">
      <div>
        <h3 className="text-lg font-semibold text-white mb-4">Calendar Integration</h3>

        {/* Enable/Disable Calendar */}
        <div className="flex items-center justify-between mb-4 pb-4 border-b border-slate-700">
          <label className="text-sm text-slate-300">Enable Calendar</label>
          <input
            type="checkbox"
            checked={settings.enabled}
            onChange={(e) => toggleCalendar(e.target.checked)}
            className="w-4 h-4 cursor-pointer"
            disabled={authInProgress}
          />
        </div>

        {settings.enabled && (
          <>
            {/* Refresh Button */}
            <button
              onClick={handleManualRefresh}
              disabled={authInProgress || loading}
              className="w-full mb-4 px-3 py-2 bg-blue-600 text-white rounded text-sm hover:bg-blue-700 transition disabled:opacity-50"
            >
              {loading ? 'Refreshing...' : 'Refresh Calendars Now'}
            </button>

            {/* Calendar Sources */}
            <div className="mb-6">
              <h4 className="text-sm font-semibold text-slate-300 mb-3">Calendar Sources</h4>
              <div className="space-y-2 mb-4">
                {settings.sources.map((source) => (
                  <div
                    key={source.id}
                    className="flex items-center justify-between p-2 bg-slate-800 rounded border border-slate-700"
                  >
                    <div className="flex items-center gap-2 flex-1">
                      <input
                        type="checkbox"
                        checked={source.is_active}
                        onChange={() => handleToggleSource(source.id, source.is_active)}
                        className="w-4 h-4 cursor-pointer"
                        disabled={authInProgress}
                      />
                      <div className="flex-1 min-w-0">
                        <div className="text-sm text-white">{source.name}</div>
                        <div className="text-xs text-slate-500">
                          {source.source_type === 'microsoft' && 'Microsoft Outlook'}
                          {source.source_type === 'google' && 'Google Calendar'}
                          {source.source_type === 'local_ics' && 'Local ICS'}
                          {source.last_sync && ` • Synced ${new Date(source.last_sync).toLocaleString()}`}
                        </div>
                      </div>
                    </div>
                    <button
                      onClick={() => handleRemoveSource(source.id)}
                      disabled={authInProgress}
                      className="text-xs px-2 py-1 bg-red-900 text-red-200 rounded hover:bg-red-800 transition disabled:opacity-50"
                    >
                      Remove
                    </button>
                  </div>
                ))}
              </div>

              {/* Add Calendar Sources */}
              <div className="space-y-2">
                <button
                  onClick={() => setShowMicrosoftAuth(!showMicrosoftAuth)}
                  disabled={authInProgress}
                  className="w-full text-left px-3 py-2 bg-slate-800 text-slate-300 rounded border border-slate-700 hover:bg-slate-700 transition text-sm disabled:opacity-50"
                >
                  + Add Microsoft Outlook
                </button>

                {showMicrosoftAuth && (
                  <div className="p-3 bg-slate-800 rounded border border-slate-700 space-y-2">
                    <input
                      type="text"
                      placeholder="Microsoft Client ID"
                      value={microsoftClientId}
                      onChange={(e) => setMicrosoftClientId(e.target.value)}
                      className="w-full px-2 py-1 bg-slate-900 text-white rounded border border-slate-600 text-xs"
                      disabled={authInProgress}
                    />
                    <input
                      type="password"
                      placeholder="Microsoft Client Secret"
                      value={microsoftSecret}
                      onChange={(e) => setMicrosoftSecret(e.target.value)}
                      className="w-full px-2 py-1 bg-slate-900 text-white rounded border border-slate-600 text-xs"
                      disabled={authInProgress}
                    />
                    <div className="flex gap-2">
                      <button
                        onClick={handleMicrosoftAuth}
                        disabled={authInProgress}
                        className="flex-1 px-2 py-1 bg-blue-600 text-white rounded text-xs hover:bg-blue-700 transition disabled:opacity-50"
                      >
                        {authInProgress ? 'Waiting...' : 'Connect'}
                      </button>
                      <button
                        onClick={() => setShowMicrosoftAuth(false)}
                        disabled={authInProgress}
                        className="flex-1 px-2 py-1 bg-slate-700 text-slate-300 rounded text-xs hover:bg-slate-600 transition disabled:opacity-50"
                      >
                        Cancel
                      </button>
                    </div>
                  </div>
                )}

                <button
                  onClick={() => setShowGoogleAuth(!showGoogleAuth)}
                  disabled={authInProgress}
                  className="w-full text-left px-3 py-2 bg-slate-800 text-slate-300 rounded border border-slate-700 hover:bg-slate-700 transition text-sm disabled:opacity-50"
                >
                  + Add Google Calendar
                </button>

                {showGoogleAuth && (
                  <div className="p-3 bg-slate-800 rounded border border-slate-700 space-y-2">
                    <input
                      type="text"
                      placeholder="Google Client ID"
                      value={googleClientId}
                      onChange={(e) => setGoogleClientId(e.target.value)}
                      className="w-full px-2 py-1 bg-slate-900 text-white rounded border border-slate-600 text-xs"
                      disabled={authInProgress}
                    />
                    <input
                      type="password"
                      placeholder="Google Client Secret"
                      value={googleSecret}
                      onChange={(e) => setGoogleSecret(e.target.value)}
                      className="w-full px-2 py-1 bg-slate-900 text-white rounded border border-slate-600 text-xs"
                      disabled={authInProgress}
                    />
                    <div className="flex gap-2">
                      <button
                        onClick={handleGoogleAuth}
                        disabled={authInProgress}
                        className="flex-1 px-2 py-1 bg-blue-600 text-white rounded text-xs hover:bg-blue-700 transition disabled:opacity-50"
                      >
                        {authInProgress ? 'Waiting...' : 'Connect'}
                      </button>
                      <button
                        onClick={() => setShowGoogleAuth(false)}
                        disabled={authInProgress}
                        className="flex-1 px-2 py-1 bg-slate-700 text-slate-300 rounded text-xs hover:bg-slate-600 transition disabled:opacity-50"
                      >
                        Cancel
                      </button>
                    </div>
                  </div>
                )}
              </div>
            </div>

            {/* Info */}
            <div className="p-3 bg-slate-800 rounded border border-slate-700 text-xs text-slate-400 space-y-2">
              <p className="font-semibold">Setting up OAuth:</p>
              <ol className="list-decimal list-inside space-y-1 text-xs">
                <li>Create project in Microsoft Azure / Google Cloud Console</li>
                <li>Create OAuth 2.0 credentials (Web application)</li>
                <li>Set redirect URI to: http://localhost:3000/callback</li>
                <li>Copy Client ID & Secret and paste above</li>
                <li>Click Connect and complete browser login</li>
                <li>Tokens encrypted and stored locally</li>
              </ol>
            </div>
          </>
        )}
      </div>
    </div>
  )
}
