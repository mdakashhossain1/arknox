import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Overview, Revenue, Session, Staff } from '../data'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'

const staff = (role: Staff['role']): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

const overview: Overview = {
  totals: { users: 1, organizations: 1, activeKeys: 0 },
  lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
  range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' },
  rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
  signUps: [],
  attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
  recent: [],
}

const buckets = (nets: number[]) => nets.map((net, i) => ({ start: `2026-${String(i + 1).padStart(2, '0')}-01`, net }))
const revenueRange = { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'paid_on', bucket: 'month' as const }

const revenue: Revenue = {
  range: revenueRange,
  currencies: [
    { currency: 'INR', buckets: buckets([0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 31_000_000, 42_000_000]), total: 73_000_100 },
    { currency: 'USD', buckets: buckets([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 120_000]), total: 120_000 },
  ],
  due: [
    { currency: 'INR', due: 8_000_000, overdue: 2_000_000 },
    { currency: 'USD', due: 120_000, overdue: 0 },
  ],
}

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

const card = async (title: string) =>
  (await screen.findByRole('heading', { name: title }, { timeout: 5000 })).closest('[data-slot="card"]') as HTMLElement

test('support never sees money on the home page', { timeout: 15000 }, async () => {
  const paths = serve('support', { 'GET /overview': overview, 'GET /overview/revenue': revenue })
  window.history.pushState(null, '', '/')
  render(<App />)
  expect(await screen.findByText(m.attention_title(), {}, { timeout: 5000 })).toBeTruthy()
  expect(screen.queryByText(m.revenue_title())).toBeNull()
  expect(screen.queryByText(m.collect_title())).toBeNull()
  expect(paths.some((path) => path.startsWith('/overview/revenue'))).toBe(false)
})

test('finance sees payments per currency and what is left to collect', { timeout: 15000 }, async () => {
  const paths = serve('finance', { 'GET /overview': overview, 'GET /overview/revenue': revenue })
  window.history.pushState(null, '', '/')
  render(<App />)
  const received = await card(m.revenue_title())
  expect(paths).toContain('/overview/revenue?range=this_year')

  const total = m.revenue_total({ amount: `\u2068${formatMoney(73_000_100, 'INR')}\u2069` })
  expect(await within(received).findByText(total)).toBeTruthy()
  // Never one total across currencies: each currency is its own tab.
  const currencies = within(received).getByRole('tablist', { name: m.revenue_currency() })
  expect(within(currencies).getAllByRole('tab').map((tab) => tab.textContent)).toEqual(['INR', 'USD'])
  fireEvent.click(within(currencies).getByRole('tab', { name: 'USD' }))
  expect(await within(received).findByText(m.revenue_total({ amount: `\u2068${formatMoney(120_000, 'USD')}\u2069` }))).toBeTruthy()
  expect(within(received).queryByText(total)).toBeNull()

  expect(within(received).getByRole('link', { name: m.revenue_history_link() }).getAttribute('href')).toBe('/billing?tab=history&range=this_year')

  // One page-level range replaces the card's own tabs: a new range asks the server again.
  fireEvent.click(await screen.findByRole('button', { name: /^Range:/ }))
  fireEvent.click(await screen.findByRole('radio', { name: m.range_last_year() }))
  await vi.waitFor(() => expect(paths).toContain('/overview/revenue?range=last_year'))

  const collect = await card(m.collect_title())
  expect(within(collect).getByText(m.collect_due({ amount: `\u2068${formatMoney(8_000_000, 'INR')}\u2069` }))).toBeTruthy()
  expect(within(collect).getByText(m.collect_late({ amount: `\u2068${formatMoney(2_000_000, 'INR')}\u2069` }))).toBeTruthy()
  // USD has nothing late, so only INR shows a late line.
  expect(collect.querySelectorAll('li .text-destructive-foreground')).toHaveLength(1)
  expect(within(collect).getByRole('link', { name: m.collect_link() }).getAttribute('href')).toBe('/billing?tab=due')
})

test('with no payments both cards say so', { timeout: 15000 }, async () => {
  serve('owner', { 'GET /overview': overview, 'GET /overview/revenue': { range: revenueRange, currencies: [], due: [] } })
  window.history.pushState(null, '', '/')
  render(<App />)
  expect(await screen.findByText(m.revenue_empty(), {}, { timeout: 5000 })).toBeTruthy()
  expect(screen.getByText(m.collect_empty())).toBeTruthy()
  expect(screen.getAllByRole('button', { name: m.range_show_last_year() }).length).toBeGreaterThan(0)
  const received = await card(m.revenue_title())
  expect(within(received).queryByRole('tablist')).toBeNull()
})

test('a failed load offers a retry in each card', { timeout: 15000 }, async () => {
  const routes: Record<string, Route> = { 'GET /overview': overview, 'GET /overview/revenue': { status: 500, body: { error: 'internal' } } }
  serve('owner', routes)
  window.history.pushState(null, '', '/')
  render(<App />)
  const received = await card(m.revenue_title())
  const retry = await within(received).findByRole('button', { name: m.retry() }, { timeout: 5000 })
  expect(within(await card(m.collect_title())).getByRole('button', { name: m.retry() })).toBeTruthy()
  routes['GET /overview/revenue'] = revenue
  fireEvent.click(retry)
  expect(await within(received).findByRole('tablist', { name: m.revenue_currency() })).toBeTruthy()
})
