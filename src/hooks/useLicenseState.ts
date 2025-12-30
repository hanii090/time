import { useState, useEffect, useCallback } from 'react'
import { invoke } from '@tauri-apps/api/tauri'
import type { LicenseState, LicenseStatus, LicenseActivationResult } from '../types/license'

export function useLicenseState() {
  const [state, setState] = useState<LicenseState>('no_license')
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  // Load license state on mount
  useEffect(() => {
    loadLicenseState()
  }, [])

  const loadLicenseState = useCallback(async () => {
    try {
      setLoading(true)
      setError(null)
      const result = await invoke<string>('get_license_state')
      setState(result as LicenseState)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load license state')
      setState('no_license')
    } finally {
      setLoading(false)
    }
  }, [])

  const activateLicense = useCallback(async (licenseKey: string): Promise<LicenseActivationResult> => {
    try {
      setLoading(true)
      setError(null)
      const message = await invoke<string>('activate_license', { licenseKey })
      await loadLicenseState() // Refresh state after activation
      return {
        success: true,
        message,
        state: 'valid',
      }
    } catch (err) {
      const errorMsg = err instanceof Error ? err.message : 'Failed to activate license'
      setError(errorMsg)
      return {
        success: false,
        message: errorMsg,
      }
    } finally {
      setLoading(false)
    }
  }, [loadLicenseState])

  const revalidateLicense = useCallback(async () => {
    try {
      setLoading(true)
      setError(null)
      await invoke('revalidate_license')
      await loadLicenseState()
    } catch (err) {
      // Revalidation failures are non-blocking
      console.warn('License revalidation failed:', err)
    } finally {
      setLoading(false)
    }
  }, [loadLicenseState])

  const deleteLicense = useCallback(async () => {
    try {
      setLoading(true)
      setError(null)
      await invoke('delete_license')
      await loadLicenseState()
    } catch (err) {
      const errorMsg = err instanceof Error ? err.message : 'Failed to delete license'
      setError(errorMsg)
    } finally {
      setLoading(false)
    }
  }, [loadLicenseState])

  const getLicenseStatus = useCallback((): LicenseStatus => {
    const isPaid = state === 'valid'
    const isOfflineGrace = state === 'offline_grace'

    return {
      state,
      isPaid: isPaid || isOfflineGrace,
      isOfflineGrace,
      maxTimeZones: isPaid || isOfflineGrace ? Infinity : 2,
      calendarEnabled: isPaid || isOfflineGrace,
      notificationsEnabled: isPaid || isOfflineGrace,
    }
  }, [state])

  return {
    state,
    loading,
    error,
    status: getLicenseStatus(),
    activateLicense,
    revalidateLicense,
    deleteLicense,
    refresh: loadLicenseState,
  }
}
