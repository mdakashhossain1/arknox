import { ApiError, errorCodes, type AuditPage, type Account, type Overview, type Revenue, type Session, type Staff, type StaffApi } from './types'

let sessionLost = () => {}

export function onSessionLost(listener: () => void) {
  sessionLost = listener
  return () => {
    sessionLost = () => {}
  }
}

type Method = 'GET' | 'POST' | 'PATCH' | 'PUT' | 'DELETE'

/** `key` is sent as `Idempotency-Key`, so that a repeated money request changes nothing. */
export async function request<T>(method: Method, path: string, body?: object, key?: string): Promise<T> {
  const headers: Record<string, string> = {}
  if (body) headers['Content-Type'] = 'application/json'
  if (key) headers['Idempotency-Key'] = key
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`, {
      method,
      headers,
      body: body && JSON.stringify(body),
    })
  } catch {
    throw new ApiError('network')
  }
  const data = await response.json().catch(() => undefined)
  if (response.ok && data !== undefined) return data as T
  const code = errorCodes.find((known) => known === data?.error) ?? 'network'
  // An expired session, step or role all answer not_found.
  if (code === 'not_found' && path !== '/auth/session') sessionLost()
  throw new ApiError(code)
}

const get = <T>(path: string) => request<T>('GET', path)
const post = <T>(path: string, body?: object) => request<T>('POST', path, body)
const done = async (call: Promise<unknown>) => void (await call)

// Each call replaces the pending secret, so two at once could show one the server has dropped.
let enrolling: Promise<{ secret: string; uri: string }> | undefined

export const staffApi: StaffApi = {
  session: () => get<Session>('/auth/session'),
  signIn: (email, password) => post<Session>('/auth/sign-in', { email, password }),
  verifyCode: (code) => post('/auth/verify', { code }),
  twoFactorSecret: () =>
    (enrolling ??= post<{ secret: string; uri: string }>('/auth/two-factor/secret').finally(() => {
      enrolling = undefined
    })),
  confirmTwoFactor: (code) => post('/auth/two-factor/confirm', { code }),
  finishTwoFactor: () => post<Session>('/auth/two-factor/finish'),
  extendSession: () => post<Session>('/auth/extend'),
  signOut: () => done(post('/auth/sign-out')),
  invite: (token) => post('/auth/invite', { token }),
  acceptInvite: (token, name, password) => post<Session>('/auth/invite/accept', { token, name, password }),

  account: () => get<Account>('/account'),
  updateProfile: (name) => request<Session>('PATCH', '/account', { name }),
  changePassword: (current, next) => done(post('/account/password', { current, next })),
  checkOwnCode: (code) => done(post('/account/check-code', { code })),
  replaceBackupCodes: (code) => post('/account/backup-codes', { code }),

  overview: () => get<Overview>('/overview'),
  revenue: (months) => get<Revenue>(`/overview/revenue?months=${months}`),

  staff: () => get<Staff[]>('/staff'),
  inviteStaff: (email, role, code) => done(post('/staff/invites', { email, role, code })),
  changeStaff: (pid, change, reason, code) => done(post(`/staff/${encodeURIComponent(pid)}/changes`, { ...change, reason, code })),

  audit: (query) => {
    const params = new URLSearchParams(Object.entries(query).filter((entry): entry is [string, string] => !!entry[1]))
    return get<AuditPage>(`/audit?${params}`)
  },
}
