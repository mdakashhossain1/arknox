import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Session, Staff } from '../data'
import { m } from '../paraglide/messages'
import { locales, setLocale } from '../paraglide/runtime'

const staff = (role: Staff['role']): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

type Route = unknown | { status: number; body: unknown }

/** Routes match "METHOD /path" without the query; anything else is not_found. */
function serve(role: Staff['role'], routes: Record<string, Route>) {
  const paths: string[] = []
  const session: Session = { step: 'ready', staff: staff(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '').split('?')[0]
    const key = `${init?.method ?? 'GET'} ${path}`
    paths.push(url.replace('/api/v1/admin', ''))
    if (path === '/auth/session') return new Response(JSON.stringify(session))
    const route = routes[key] as { status?: number; body?: unknown } | undefined
    if (route?.status) return new Response(JSON.stringify(route.body), { status: route.status })
    if (key in routes) return new Response(JSON.stringify(routes[key]))
    return new Response(JSON.stringify({ error: 'not_found' }), { status: 404 })
  })
  return paths
}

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
})


const real = {
  totals: { users: 27, organizations: 27, activeKeys: 0 },
  lastDay: { signUps: 1, keysCreated: 0, keysRevoked: 0 },
  range: { from: '2026-12-01', to: '2026-12-31', zone: 'UTC', preset: null, dateField: 'created_at', bucket: 'day' },
  rangeTotals: { signUps: 12, keysCreated: 0, keysRevoked: 0 },
  signUps: Array.from({ length: 12 }, (_, i) => ({ date: `2026-12-${String(i + 1).padStart(2, '0')}`, count: 1 })),
  attention: { failedSignIns: 0, unverified: 2, suspended: 0, uncredited: 0, reversals: 0 },
  recent: [
    { pid: 'a0000000-0000-4000-8000-000000000001', at: '2026-12-30T10:00:00.000Z', actor: { pid: 'b0000000-0000-4000-8000-000000000001', name: 'Asha Rao', kind: 'staff' }, action: 'sign_in', ip: '203.0.113.1' },
    { pid: 'a0000000-0000-4000-8000-000000000002', at: '2026-12-30T09:00:00.000Z', actor: { pid: 'b0000000-0000-4000-8000-000000000002', name: 'Ravi', kind: 'customer' }, action: 'oauth_signed_in', ip: null },
    { pid: 'a0000000-0000-4000-8000-000000000003', at: '2026-12-30T08:00:00.000Z', actor: { pid: 'b0000000-0000-4000-8000-000000000002', name: 'Ravi', kind: 'customer' }, action: 'oauth_unlinked_by_a_newer_api', ip: null },
    { pid: 'a0000000-0000-4000-8000-000000000004', at: '2026-12-30T07:00:00.000Z', actor: { pid: 'b0000000-0000-4000-8000-000000000003', name: '', kind: 'robot' }, action: 'brand_new_action', ip: null },
  ],
}

const realRevenue = {
  range: { from: '2026-12-01', to: '2026-12-31', zone: 'UTC', preset: null, dateField: 'paid_on', bucket: 'day' },
  currencies: [
    {
      currency: 'INR',
      months: [{ month: '2026-12', net: 4166667 }],
      buckets: Array.from({ length: 31 }, (_, i) => ({ start: `2026-12-${String(i + 1).padStart(2, '0')}`, net: 166667 })),
      total: 4166667,
      thisMonth: 4166667,
      lastMonth: 945833,
    },
  ],
  due: [{ currency: 'INR', due: 9631498, overdue: 9318998 }],
}

test.each([...locales])('home renders the real production payloads and unknown actions degrade to a generic label in %s', { timeout: 15000 }, async (locale) => {
  await setLocale(locale, { reload: false })
  serve('owner', { 'GET /overview': real, 'GET /overview/revenue': realRevenue, 'GET /api/v1/platform': { time_zone: 'Asia/Kolkata', fiscal_year_start_month: 4 } })
  window.history.pushState(null, '', '/')
  render(<App />)
  expect(await screen.findByText(m.attention_title(), {}, { timeout: 5000 })).toBeTruthy()
  expect(await screen.findByText(m.revenue_title(), {}, { timeout: 5000 })).toBeTruthy()
  expect(screen.queryByText(m.crash_title())).toBeNull()
  expect(screen.getAllByText(new RegExp(m.action_unknown())).length).toBe(2)
})
