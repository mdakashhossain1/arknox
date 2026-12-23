import { cleanup, render } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, vi } from 'vitest'
import { ToastProvider } from '@/components/ui/toast'
import App from '../App'
import type { Session, Staff, StaffRole } from '../data'

const person = (role: StaffRole): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

export type Call = { method: string; path: string; query: string; key: string | null; body?: unknown }
export type Reply = { status?: number; body?: unknown }

/** The staff API: routes match "METHOD /path" without the query; anything else is not_found. */
export function serve(role: StaffRole, routes: Record<string, Reply | ((call: Call) => Reply)>) {
  const calls: Call[] = []
  const session: Session = { step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const [path = '', query = ''] = url.replace('/api/v1/admin', '').split('?')
    const body = typeof init?.body === 'string' ? JSON.parse(init.body) : undefined
    const call = { method: init?.method ?? 'GET', path, query, key: new Headers(init?.headers).get('Idempotency-Key'), body }
    calls.push(call)
    const route = routes[`${call.method} ${path}`] ?? (path === '/auth/session' ? { body: session } : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? route(call) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return (method: string, path: string) => calls.filter((call) => call.method === method && call.path === path)
}

export function open(path: string) {
  window.history.pushState(null, '', path)
  render(
    <ToastProvider>
      <App />
    </ToastProvider>,
  )
  return userEvent.setup()
}

/** What jsdom lacks, and a clean slate after each test. Call once at the top of a test file. */
export function prepare() {
  beforeAll(() => {
    Element.prototype.scrollTo = () => {}
    Element.prototype.scrollIntoView = () => {}
    Element.prototype.getAnimations ??= () => []
    window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
    globalThis.ResizeObserver ??= class {
      observe() {}
      unobserve() {}
      disconnect() {}
    } as unknown as typeof ResizeObserver
  })
  afterEach(() => {
    cleanup()
    sessionStorage.clear()
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
  })
}
