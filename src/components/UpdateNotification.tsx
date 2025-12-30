import { useUpdater } from '../hooks/useUpdater'
import { useState } from 'react'

export default function UpdateNotification() {
  const { status, installUpdate } = useUpdater()
  const [dismissed, setDismissed] = useState(false)

  // Only show if update is available and not dismissed
  if (!status.available || dismissed) {
    return null
  }

  return (
    <div className="fixed bottom-4 right-4 bg-blue-600 text-white px-4 py-3 rounded-lg shadow-lg text-sm flex items-center gap-3 animate-fade-in">
      <div className="flex-1">
        <p className="font-medium">Update available</p>
        <p className="text-blue-100 text-xs">v{status.latest_version} ready to install</p>
      </div>
      <button
        onClick={() => installUpdate()}
        disabled={status.downloading}
        className="px-3 py-1 bg-blue-700 hover:bg-blue-800 disabled:bg-blue-500 rounded font-medium text-xs transition-colors"
      >
        {status.downloading ? 'Installing...' : 'Install'}
      </button>
      <button
        onClick={() => setDismissed(true)}
        className="text-blue-200 hover:text-white transition-colors text-lg"
      >
        ×
      </button>
    </div>
  )
}
