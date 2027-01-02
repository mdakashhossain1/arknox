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

/** A request found the session ended: the app shows the sign-in screen once, without reloading. */
export const sessionEndedEvent = 'arknox:session-ended'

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

/** Creating or renaming an organization, or creating an API key: the requests that send a name. */
const sendsName = (path: string, method: string) =>
  (method === 'POST' || method === 'PATCH') && /^\/organizations(\/[^/]+(\/api-keys)?)?$/.test(path)

const byCode: Record<string, () => string> = {
  too_many_attempts: m.error_try_later,
  organization_suspended: m.error_suspended,
  weak_password: m.error_weak_password,
  bot_check_failed: m.error_bot_check,
  maintenance: m.maintenance_text,
  invalid_email: m.validation_email,
  too_many_organizations: m.error_too_many_organizations,
  too_many_keys: m.error_too_many_keys,
  already_member: m.error_already_member,
  already_invited: m.error_already_invited,
  too_many_invitations: m.error_too_many_invitations,
  invitation_limit: m.error_invitation_mail_limit,
  last_owner: m.error_last_owner,
  already_owner: m.error_already_owner,
  account_exists: m.error_account_exists,
  pdf_busy: m.error_pdf_busy,
  pdf_unavailable: m.error_pdf_unavailable,
  activity_unavailable: m.error_activity_unavailable,
  server_busy: m.error_busy,
  daily_mail_limit: m.error_daily_limit,
  sms_daily_limit: m.error_daily_limit,
  email_not_verified: m.error_email_not_verified,
  phone_country: m.error_phone_country,
  password_too_long: m.error_password_too_long,
  too_many_open_orders: m.error_too_many_open_orders,
  payload_too_large: m.error_too_large,
  last_sign_in_method: m.error_last_sign_in_method,
  kyc_unavailable: m.error_kyc_unavailable,
  kyc_daily_cap: m.error_kyc_daily_cap,
  kyc_rate_limited: m.error_kyc_rate_limited,
  kyc_consent_required: m.error_kyc_consent,
  kyc_provider_unavailable: m.error_kyc_provider,
  kyc_invalid_input: m.error_kyc_invalid_input,
  identity_locked: m.identity_locked_note,
}

function errorMessage(path: string, method: string, status: number, code?: string) {
  if (code && Object.hasOwn(byCode, code)) return byCode[code]()
  if (status === 400 || status === 422) {
    if (path === '/auth/register' || path === '/invitations/register') return m.error_register()
    if (path === '/auth/reset' || path === '/auth/password') return m.error_password()
    if (path === '/auth/current') return m.error_profile_name()
    return sendsName(path, method) ? m.error_name() : m.error_invalid()
  }
  if (status === 401) return path === '/auth/login' ? m.error_credentials() : m.error_session()
  if (status === 403) return m.error_forbidden()
  if (status === 429) return m.error_rate_limit()
  return m.error_generic()
}

/** What a refused request answers, as an error to show. */
async function refusal(path: string, method: string, response: Response) {
  const data = await response.json().catch(() => null)
  if (response.status === 401 && path !== '/auth/login' && path !== '/auth/current') window.dispatchEvent(new Event(sessionEndedEvent))
  const code = typeof data?.error === 'string' ? data.error : undefined
  // Maintenance started while the panel was open: the gate reads the status again.
  if (code === 'maintenance') window.dispatchEvent(new Event(maintenanceEvent))
  return new ApiError(response.status, errorMessage(path, method, response.status, code), code)
}

/** A multipart form, such as a reported transfer with its file. Answers like [`api`]. */
export async function apiForm<T>(path: string, form: FormData, extra?: Record<string, string>): Promise<T> {
  let response: Response
  try {
    response = await fetch(`/api/v1${path}`, { method: 'POST', headers: extra, body: form })
  } catch {
    throw new ApiError(0, m.error_network())
  }
  if (!response.ok) throw await refusal(path, 'POST', response)
  return (await response.json().catch(() => null)) as T
}

/** The file name of a `Content-Disposition` header: its encoded form (RFC 5987) before the plain one. */
export function fileName(header: string | null) {
  const encoded = /filename\*=UTF-8''([^;\s]+)/i.exec(header ?? '')?.[1]
  try {
    if (encoded) return decodeURIComponent(encoded)
  } catch {
    // Badly encoded: the plain name, if there is one.
  }
  return /filename="([^"]+)"/i.exec(header ?? '')?.[1]
}

/** A file, such as a receipt, with the name the server gives it. */
export async function apiFile(path: string): Promise<{ blob: Blob; name?: string }> {
  const response = await fetch(`/api/v1${path}`, { cache: 'no-store' })
  if (!response.ok) throw await refusal(path, 'GET', response)
  return { blob: await response.blob(), name: fileName(response.headers.get('Content-Disposition')) }
}

/** One page of a list, and whether the server has more after it. */
export async function apiPage<T>(path: string): Promise<{ rows: T[]; more: boolean }> {
  const response = await fetch(`/api/v1${path}`, { cache: 'no-store' })
  if (!response.ok) throw await refusal(path, 'GET', response)
  const rows = (await response.json().catch(() => null)) as T[] | null
  return { rows: rows ?? [], more: response.headers.get('x-has-more') === 'true' }
}

export async function api<T>(path: string, method = 'GET', body?: unknown, extra?: Record<string, string>): Promise<T> {
  const json = body === undefined ? undefined : { 'Content-Type': 'application/json' }
  const headers = json || extra ? { ...json, ...extra } : undefined
  const response = await fetch(`/api/v1${path}`, {
    method,
    headers,
    cache: 'no-store',
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  if (!response.ok) throw await refusal(path, method, response)
  return (await response.json().catch(() => null)) as T
}
