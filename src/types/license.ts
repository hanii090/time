// License System Types

export type LicenseState = 'valid' | 'invalid' | 'expired' | 'offline_grace' | 'revoked' | 'no_license'

export interface LicenseStatus {
  state: LicenseState
  isPaid: boolean
  isOfflineGrace: boolean
  maxTimeZones: number
  calendarEnabled: boolean
  notificationsEnabled: boolean
}

export interface LicenseActivationResult {
  success: boolean
  message: string
  state?: LicenseState
}
