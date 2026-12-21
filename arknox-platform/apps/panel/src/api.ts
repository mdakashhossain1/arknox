import { m } from './paraglide/messages'
import { maintenanceEvent } from './platform/status'

export type User = {
  pid: string
  name: string
  email: string
  email_verified: boolean
  language: string
  /** The person's own number in E.164 form. */
  phone?: string | null
  /** Whether the number was checked with a texted code. */
  phone_verified?: boolean
  /** ISO 3166 alpha-2 country the number was entered under. */
  phone_country?: string | null
  has_avatar?: boolean
  /** Month and day, the year only if the person gave it. */
  birthday?: Birthday | null
  /** Whether a wish is mailed on the birthday; on unless switched off. */
  birthday_mail?: boolean
}
export type Birthday = { month: number; day: number; year?: number | null }
export type Organization = { pid: string; name: string; role: 'owner' | 'admin' | 'member'; suspended?: boolean }
export type ApiKey = { pid: string; name: string; prefix: string; last_used_at: string | null }
export type IssuedKey = { key: string; details: ApiKey }

export class ApiError extends Error {
  readonly status: number
  readonly code: string | undefined

  constructor(status: number, message: string, code?: string) {
    super(message)
    this.status = status
    this.code = code
  }
}

export function errorText(cause: unknown) {
  if (cause instanceof ApiError) return cause.message
  return cause instanceof TypeError ? m.error_network() : m.error_generic()
}

function errorMessage(path: string, status: number, code?: string) {
  if (code === 'too_many_attempts') return m.error_try_later()
  if (code === 'organization_suspended') return m.error_suspended()
  if (code === 'weak_password') return m.error_weak_password()
  if (code === 'bot_check_failed') return m.error_bot_check()
  if (code === 'maintenance') return m.maintenance_text()
  if (status === 400 || status === 422) {
    if (path === '/auth/register') return m.error_register()
    if (path === '/auth/reset' || path === '/auth/password') return m.error_password()
    if (path === '/auth/current') return m.error_profile_name()
    return path.startsWith('/organizations') ? m.error_name() : m.error_invalid()
  }
  if (status === 401) return path === '/auth/login' ? m.error_credentials() : m.error_session()
  if (status === 403) return m.error_forbidden()
  if (status === 429) return m.error_rate_limit()
  return m.error_generic()
}

/** A multipart form, such as a reported transfer with its file. Answers like [`api`]. */
export async function apiForm<T>(path: string, form: FormData, extra?: Record<string, string>): Promise<T> {
  let response: Response
  try {
    response = await fetch(`/api/v1${path}`, { method: 'POST', headers: extra, body: form })
  } catch {
    throw new ApiError(0, m.error_network())
  }
  const data = await response.json().catch(() => null)
  if (!response.ok) {
    if (response.status === 401) window.location.reload()
    const code = typeof data?.error === 'string' ? data.error : undefined
    throw new ApiError(response.status, errorMessage(path, response.status, code), code)
  }
  return data as T
}

export async function api<T>(path: string, method = 'GET', body?: unknown, extra?: Record<string, string>): Promise<T> {
  const json = body === undefined ? undefined : { 'Content-Type': 'application/json' }
  const headers = json || extra ? { ...json, ...extra } : undefined
  const response = await fetch(`/api/v1${path}`, {
    method,
    headers,
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  const data = await response.json().catch(() => null)
  if (!response.ok) {
    // An ended session: reloading shows the sign-in screen instead of a dead dashboard.
    if (response.status === 401 && path !== '/auth/login' && path !== '/auth/current') window.location.reload()
    const code = typeof data?.error === 'string' ? data.error : undefined
    // Maintenance started while the panel was open: the gate reads the status again.
    if (code === 'maintenance') window.dispatchEvent(new Event(maintenanceEvent))
    throw new ApiError(response.status, errorMessage(path, response.status, code), code)
  }
  return data as T
}
