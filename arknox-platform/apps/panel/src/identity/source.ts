import { api } from '../api'

export type ProofStatus = 'pending' | 'verified' | 'failed' | 'expired' | 'denied'

export type Proof = {
  pid: string
  status: ProofStatus
  documents: string[]
  errorCode?: string
  name?: string
  maskedId?: string
  authorizeUrl?: string
  sessionExpiresAt?: string
  verifiedAt?: string
  validUntil?: string
}

export type Identity = { available: boolean; consentVersion: string; proof?: Proof }

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}/kyc`

export type OwnDocument = 'pan' | 'gst' | 'passport' | 'driving_licence' | 'voter_id'

export type DocumentInput = { kind: OwnDocument; number: string; name?: string; dob?: string }

export const identitySource = {
  status: (orgPid: string) => api<Identity>(base(orgPid)),
  start: (orgPid: string, consentVersion: string) => api<Proof>(`${base(orgPid)}/start`, 'POST', { consentVersion }),
  check: (orgPid: string, consentVersion: string, input: DocumentInput) =>
    api<Proof>(`${base(orgPid)}/check`, 'POST', { consentVersion, ...input }),
}
