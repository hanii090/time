import { useState } from 'react'
import { useLicenseState } from '../hooks/useLicenseState'
import type { LicenseState } from '../types/license'

interface LicenseSettingsProps {
  onClose?: () => void
}

export default function LicenseSettings({ onClose }: LicenseSettingsProps) {
  const { state, loading, error, status, activateLicense } = useLicenseState()
  const [licenseKey, setLicenseKey] = useState('')
  const [activating, setActivating] = useState(false)
  const [activationMessage, setActivationMessage] = useState('')

  const handleActivate = async () => {
    if (!licenseKey.trim()) {
      setActivationMessage('Please enter a license key')
      return
    }

    setActivating(true)
    setActivationMessage('')

    try {
      const result = await activateLicense(licenseKey.trim())
      if (result.success) {
        setActivationMessage('✓ ' + result.message)
        setLicenseKey('')
      } else {
        setActivationMessage('✗ ' + result.message)
      }
    } catch (err) {
      setActivationMessage('✗ Failed to activate license')
    } finally {
      setActivating(false)
    }
  }

  const getStateColor = (licenseState: LicenseState) => {
    switch (licenseState) {
      case 'valid':
        return 'text-green-400'
      case 'offline_grace':
        return 'text-amber-400'
      case 'expired':
        return 'text-red-400'
      case 'invalid':
        return 'text-red-400'
      case 'revoked':
        return 'text-red-400'
      case 'no_license':
        return 'text-slate-400'
      default:
        return 'text-slate-400'
    }
  }

  const getStateLabel = (licenseState: LicenseState) => {
    switch (licenseState) {
      case 'valid':
        return 'Active'
      case 'offline_grace':
        return 'Grace Period (offline)'
      case 'expired':
        return 'Expired'
      case 'invalid':
        return 'Invalid'
      case 'revoked':
        return 'Revoked'
      case 'no_license':
        return 'No License'
      default:
        return 'Unknown'
    }
  }

  return (
    <div className="p-4 space-y-4">
      <h3 className="text-lg font-semibold text-white">License</h3>

      {/* Current Status */}
      <div className="bg-slate-800/30 rounded p-3 space-y-2">
        <div className="text-xs text-slate-400">Status</div>
        <div className={`text-sm font-medium ${getStateColor(state)}`}>
          {loading ? 'Loading...' : getStateLabel(state)}
        </div>
      </div>

      {/* Feature Limits */}
      {!loading && (
        <div className="bg-slate-800/30 rounded p-3 space-y-2">
          <div className="text-xs text-slate-400 mb-2">Available Features</div>
          <div className="space-y-1 text-xs text-slate-300">
            <div className="flex items-center gap-2">
              <span className={status.maxTimeZones === Infinity ? 'text-green-400' : 'text-slate-500'}>
                ✓
              </span>
              <span>
                Time zones: {status.maxTimeZones === Infinity ? 'Unlimited' : `Max ${status.maxTimeZones}`}
              </span>
            </div>
            <div className="flex items-center gap-2">
              <span className={status.calendarEnabled ? 'text-green-400' : 'text-slate-500'}>
                {status.calendarEnabled ? '✓' : '✗'}
              </span>
              <span>Calendar integration</span>
            </div>
            <div className="flex items-center gap-2">
              <span className={status.notificationsEnabled ? 'text-green-400' : 'text-slate-500'}>
                {status.notificationsEnabled ? '✓' : '✗'}
              </span>
              <span>Notifications</span>
            </div>
          </div>
        </div>
      )}

      {/* Activate License */}
      {state === 'no_license' && (
        <div className="bg-slate-800/30 rounded p-3 space-y-2">
          <label className="block text-sm text-slate-300 font-medium">
            Enter License Key
          </label>
          <input
            type="text"
            value={licenseKey}
            onChange={(e) => setLicenseKey(e.target.value)}
            placeholder="Paste your license key here"
            className="w-full px-3 py-2 bg-slate-700 text-white rounded border border-slate-600 text-sm placeholder-slate-500 focus:outline-none focus:border-blue-500"
            disabled={activating}
            onKeyDown={(e) => {
              if (e.key === 'Enter') {
                handleActivate()
              }
            }}
          />
          <button
            onClick={handleActivate}
            disabled={activating || !licenseKey.trim()}
            className="w-full px-3 py-2 bg-blue-600 text-white rounded text-sm font-medium disabled:opacity-50 disabled:cursor-not-allowed hover:bg-blue-700 transition-colors"
          >
            {activating ? 'Activating...' : 'Activate License'}
          </button>
          {activationMessage && (
            <div
              className={`text-xs p-2 rounded ${
                activationMessage.startsWith('✓')
                  ? 'bg-green-900/30 text-green-300'
                  : 'bg-red-900/30 text-red-300'
              }`}
            >
              {activationMessage}
            </div>
          )}
        </div>
      )}

      {/* Upgrade Info */}
      {state === 'no_license' && (
        <div className="bg-slate-800/30 rounded p-3 text-xs text-slate-400 space-y-2">
          <p>
            <strong>Free version</strong> includes 2 time zones. Upgrade for unlimited zones,
            calendar integration, and notifications.
          </p>
          <p>
            <a
              href="https://lemonsqueezy.com"
              className="text-blue-400 hover:underline"
              onClick={(e) => {
                e.preventDefault()
                // Open in browser when implemented
              }}
            >
              Get a license →
            </a>
          </p>
        </div>
      )}

      {/* Offline Grace Notice */}
      {state === 'offline_grace' && (
        <div className="bg-amber-900/20 border border-amber-700/30 rounded p-3 text-xs text-amber-300 space-y-1">
          <p className="font-medium">Offline Grace Period Active</p>
          <p>You can continue using all features. License will be revalidated when online.</p>
        </div>
      )}

      {/* Error */}
      {error && (
        <div className="bg-red-900/20 border border-red-700/30 rounded p-3 text-xs text-red-300">
          {error}
        </div>
      )}
    </div>
  )
}
