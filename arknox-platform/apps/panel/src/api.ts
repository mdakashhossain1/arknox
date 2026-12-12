import { m } from './paraglide/messages'

export type User = { pid: string; name: string; email: string; is_verified: boolean }
export type Organization = { pid: string; name: string; role: 'owner' | 'admin' | 'member' }
export type ApiKey = { pid: string; name: string; prefix: string; last_used_at: string | null }
export type IssuedKey = { key: string; details: ApiKey }

export class ApiError extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.status = status
  }
}

export const errorText = (cause: unknown) => (cause instanceof ApiError ? cause.message : m.error_generic())

function errorMessage(path: string, status: number) {
  if (status === 400 || status === 422) {
    if (path === '/auth/register') return m.error_register()
    return path === '/auth/reset' ? m.error_password() : m.error_invalid()
  }
  if (status === 401) return path === '/auth/login' ? m.error_credentials() : m.error_session()
  if (status === 403) return m.error_forbidden()
  if (status === 429) return m.error_rate_limit()
  return m.error_generic()
}

export async function api<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const response = await fetch(`/api/v1${path}`, {
    method,
    headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  const data = await response.json().catch(() => null)
  if (!response.ok) {
    // An ended session: reloading shows the sign-in screen instead of a dead dashboard.
    if (response.status === 401 && path !== '/auth/login' && path !== '/auth/current') window.location.reload()
    throw new ApiError(response.status, errorMessage(path, response.status))
  }
  return data as T
}
