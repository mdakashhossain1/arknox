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

export async function api<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const response = await fetch(`/api/v1${path}`, {
    method,
    headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  const data = await response.json().catch(() => null)
  if (!response.ok) {
    const message =
      response.status === 429
        ? 'Too many attempts. Please wait a minute and try again.'
        : (data?.description ?? data?.error ?? `Request failed (${response.status})`)
    throw new ApiError(response.status, message)
  }
  return data as T
}
