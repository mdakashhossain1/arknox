import { request } from './staffApi'

export const checkKinds = ['gst', 'pan', 'passport', 'driving_licence', 'voter_id', 'cin', 'pan_gstin'] as const
export type CheckKind = (typeof checkKinds)[number]
export type KycStatus = 'pending' | 'verified' | 'failed' | 'expired' | 'denied'

export type Verification = {
  pid: string
  kind: CheckKind | 'digilocker'
  status: KycStatus
  subject?: string
  documents: string[]
  costMinor: number
  currency: string
  errorCode?: string
  byName: string
  byStaff: boolean
  createdAt: string
  verifiedAt?: string
  validUntil?: string
}

export type Evidence = Verification & { result?: unknown }
export type ClientKyc = { available: boolean; verifications: Verification[] }

export type CheckInput = { kind: CheckKind; number: string; name?: string; dob?: string }

export type KycSettings = {
  enabled: boolean
  keySet: boolean
  keyUpdatedAt?: string
  dailyCap: number
  userHourlyCap: number
  validityMonths: number
  lowBalanceAt?: string
  providerFailedAt?: string
  usedToday: number
  spentMonthMinor: number
  currency: string
}

export type KycSettingsInput = Pick<KycSettings, 'enabled' | 'dailyCap' | 'userHourlyCap' | 'validityMonths'> & { authkey?: string }

const enc = encodeURIComponent

export const kycApi = {
  client: (pid: string) => request<ClientKyc>('GET', `/kyc/clients/${enc(pid)}`),
  runCheck: (pid: string, input: CheckInput) => request<Verification>('POST', `/kyc/clients/${enc(pid)}/checks`, input),
  evidence: (pid: string) => request<Evidence>('GET', `/kyc/${enc(pid)}`),
  settings: () => request<KycSettings>('GET', '/kyc/settings'),
  saveSettings: async (input: KycSettingsInput) => void (await request('PUT', '/kyc/settings', input)),
}
