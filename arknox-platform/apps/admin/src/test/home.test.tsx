import { cleanup, render, screen, within } from '@testing-library/react'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Overview, Session, Staff } from '../data'
import { m } from '../paraglide/messages'

const staff: Staff = {
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role: 'support',
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
}

const days = Array.from({ length: 90 }, (_, i) => ({ date: new Date(Date.UTC(2026, 8, 21 + i)).toISOString().slice(0, 10), count: i % 3 }))

const overview = (attention: Overview['attention']): Overview => ({
  totals: { users: 12, organizations: 9, activeKeys: 4 },
  lastDay: { signUps: 2, keysCreated: 1, keysRevoked: 0 },
  range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' },
  rangeTotals: { signUps: 40, keysCreated: 7, keysRevoked: 2 },
  signUps: days,
  attention,
  recent: [
    {
      pid: 'a1',
      at: new Date(Date.now() - 60_000).toISOString(),
      actor: { pid: staff.pid, name: 'Asha Rao', kind: 'staff' },
      action: 'sign_in',
    },
    {
      pid: 'a2',
      at: new Date(Date.now() - 120_000).toISOString(),
      actor: { pid: staff.pid, name: 'Asha Rao', kind: 'staff' },
      action: 'instalments_changed',
      target: 'Website; added Launch INR 25000.00 2026-12-30',
    },
  ],
})

/** The staff API: routes match "METHOD /path" without the query; anything else is not_found. */
function serve(routes: Record<string, unknown>) {
  const paths: string[] = []
  const session: Session = { step: 'ready', staff, expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '').split('?')[0]
    const key = `${init?.method ?? 'GET'} ${path}`
    paths.push(key)
    if (path === '/auth/session') return new Response(JSON.stringify(session))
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

test('home lists what needs attention from the server, each line opening its clients', { timeout: 15000 }, async () => {
  const paths = serve({ 'GET /overview': overview({ failedSignIns: 3, unverified: 5, suspended: 0 }) })
  window.history.pushState(null, '', '/')
  render(<App />)
  const card = (await screen.findByRole('heading', { name: m.attention_title() }, { timeout: 5000 })).closest('[data-slot="card"]') as HTMLElement
  const lines = within(card).getAllByRole('link')
  expect(lines.map((line) => line.getAttribute('href'))).toEqual(['/clients?attention=failed_sign_ins', '/clients?attention=unverified'])
  expect(within(lines[0]!).getByText('3')).toBeTruthy()
  expect(within(card).queryByText(m.attention_suspended())).toBeNull()
  expect(await screen.findByText(m.recent_title())).toBeTruthy()
  // Audit notes read in words here too, not as the server stores them.
  expect(document.body.textContent).not.toContain('INR 25000.00')
  expect(document.body.textContent).toContain('₹25,000.00')
  expect(paths).toContain('GET /overview')
})

test('home says when nothing needs attention', { timeout: 15000 }, async () => {
  serve({ 'GET /overview': overview({ failedSignIns: 0, unverified: 0, suspended: 0 }) })
  window.history.pushState(null, '', '/')
  render(<App />)
  expect(await screen.findByText(m.attention_empty(), {}, { timeout: 5000 })).toBeTruthy()
})
