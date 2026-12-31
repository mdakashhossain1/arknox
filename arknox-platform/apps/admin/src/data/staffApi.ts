import { ApiError, errorCodes, type AuditPage, type Account, type Overview, type Revenue, type Session, type Staff, type StaffApi } from './types'

let sessionLost = () => {}

export function onSessionLost(listener: () => void) {
  sessionLost = listener
  return () => {
    sessionLost = () => {}
  }
}

type Method = 'GET' | 'POST' | 'PATCH' | 'PUT' | 'DELETE'

type Failure = { error?: string; errors?: { reference?: string; missing?: string[]; characters?: string[] } }

/** The API's names for a few codes the screens know by another name. */
const renamed: Record<string, string> = { pdf_failed: 'build_failed', pdf_unavailable: 'build_failed', pdf_busy: 'build_failed', over_total: 'over_schedule' }

/** The error of a failed answer. An expired session, step or role all answer not_found, so the session is read again. */
export function failure(status: number, data: unknown): ApiError {
  const body = data as Failure | null | undefined
  const name = body?.error && (renamed[body.error] ?? body.error)
  const code = errorCodes.find((known) => known === name) ?? (status === 413 ? 'file_too_large' : status === 429 ? 'too_many_attempts' : 'network')
  if (code === 'not_found') sessionLost()
  return new ApiError(code, body?.errors?.reference ?? body?.errors?.characters?.join(' '), body?.errors?.missing)
}

/** The body of an answer as an object URL. */
export async function objectUrl(path: string, method: 'GET' | 'POST' = 'GET'): Promise<string> {
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`, { method })
  } catch {
    throw new ApiError('network')
  }
  if (!response.ok) throw failure(response.status, await response.json().catch(() => undefined))
  return URL.createObjectURL(await response.blob())
}

/** A multipart upload with progress, which `fetch` cannot report. */
export function upload<T = void>(method: 'POST' | 'PUT', path: string, form: FormData, onProgress: (percent: number) => void): Promise<T> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open(method, `/api/v1/admin${path}`)
    xhr.responseType = 'json'
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) onProgress(Math.min(99, Math.round((event.loaded / event.total) * 100)))
    }
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        onProgress(100)
        resolve(xhr.response as T)
      } else {
        reject(failure(xhr.status, xhr.response))
      }
    }
    xhr.onerror = () => reject(new ApiError('network'))
    xhr.send(form)
  })
}

/** `key` is sent as `Idempotency-Key`, so that a repeated money request changes nothing. */
export async function request<T>(method: Method, path: string, body?: object, key?: string, extra?: Record<string, string>): Promise<T> {
  const headers: Record<string, string> = { ...extra }
  if (body) headers['Content-Type'] = 'application/json'
  if (key) headers['Idempotency-Key'] = key
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`, {
      method,
      headers,
      cache: 'no-store',
      body: body && JSON.stringify(body),
    })
  } catch {
    throw new ApiError('network')
  }
  const data = await response.json().catch(() => undefined)
  if (response.ok && data !== undefined) return data as T
  // The session read itself must not ask for another one.
  if (path === '/auth/session') throw new ApiError(errorCodes.find((known) => known === data?.error) ?? 'network')
  throw failure(response.status, data)
}

/** The `range` or `from` and `to` of a request, as a query string. */
export const rangeQuery = (range: Record<string, string | undefined>) =>
  new URLSearchParams(Object.entries(range).filter((entry): entry is [string, string] => !!entry[1]))

const get = <T>(path: string) => request<T>('GET', path)
const post = <T>(path: string, body?: object) => request<T>('POST', path, body)
const done = async (call: Promise<unknown>) => void (await call)

// Each call replaces the pending secret, so two at once could show one the server has dropped.
let enrolling: Promise<{ secret: string; uri: string }> | undefined

export const staffApi: StaffApi = {
  session: () => get<Session>('/auth/session'),
  signIn: (email, password, botToken) =>
    request<Session>('POST', '/auth/sign-in', { email, password }, undefined, botToken ? { 'cf-turnstile-response': botToken } : undefined),
  signInBotCheck: async () => (await get<{ siteKey: string | null }>('/auth/bot-check')).siteKey,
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

  overview: (range) => get<Overview>(`/overview?${rangeQuery(range)}`),
  revenue: (range) => get<Revenue>(`/overview/revenue?${rangeQuery(range)}`),

  staff: () => get<Staff[]>('/staff'),
  inviteStaff: (email, role, code) => done(post('/staff/invites', { email, role, code })),
  changeStaff: (pid, change, reason, code) => done(post(`/staff/${encodeURIComponent(pid)}/changes`, { ...change, reason, code })),

  audit: (query) => {
    const params = new URLSearchParams(Object.entries(query).filter((entry): entry is [string, string] => !!entry[1]))
    return get<AuditPage>(`/audit?${params}`)
  },
}
