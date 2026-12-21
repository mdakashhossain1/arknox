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
  signUps: [],
  attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
  recent: [],
}

const months = (nets: number[]) => nets.map((net, i) => ({ month: `2026-${String(i + 1).padStart(2, '0')}`, net }))

const revenue: Revenue = {
  currencies: [
    { currency: 'INR', months: months([0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 31_000_000, 42_000_000]), thisMonth: 42_000_000, lastMonth: 31_000_000 },
    { currency: 'USD', months: months([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 120_000]), thisMonth: 120_000, lastMonth: 0 },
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
  expect(paths).toContain('/overview/revenue?months=12')

  const thisMonth = m.revenue_this_month({ amount: `\u2068${formatMoney(42_000_000, 'INR')}\u2069` })
  expect(await within(received).findByText(thisMonth)).toBeTruthy()
  // Never one total across currencies: each currency is its own tab.
  const currencies = within(received).getByRole('tablist', { name: m.revenue_currency() })
  expect(within(currencies).getAllByRole('tab').map((tab) => tab.textContent)).toEqual(['INR', 'USD'])
  fireEvent.click(within(currencies).getByRole('tab', { name: 'USD' }))
  expect(await within(received).findByText(m.revenue_this_month({ amount: `\u2068${formatMoney(120_000, 'USD')}\u2069` }))).toBeTruthy()
  expect(within(received).queryByText(thisMonth)).toBeNull()

  const range = within(received).getByRole('tablist', { name: m.chart_range() })
  expect(within(range).getAllByRole('tab')).toHaveLength(2)
  fireEvent.click(within(range).getAllByRole('tab')[1]!)
  // Twelve months were loaded once; switching the range asks for nothing new.
  expect(paths.filter((path) => path.startsWith('/overview/revenue'))).toHaveLength(1)
  expect(within(received).getByRole('link', { name: m.revenue_history_link() }).getAttribute('href')).toBe('/billing?tab=history')

  const collect = await card(m.collect_title())
  expect(within(collect).getByText(m.collect_due({ amount: `\u2068${formatMoney(8_000_000, 'INR')}\u2069` }))).toBeTruthy()
  expect(within(collect).getByText(m.collect_late({ amount: `\u2068${formatMoney(2_000_000, 'INR')}\u2069` }))).toBeTruthy()
  // USD has nothing late, so only INR shows a late line.
  expect(collect.querySelectorAll('li .text-destructive-foreground')).toHaveLength(1)
  expect(within(collect).getByRole('link', { name: m.collect_link() }).getAttribute('href')).toBe('/billing?tab=due')
})

test('with no payments both cards say so', { timeout: 15000 }, async () => {
  serve('owner', { 'GET /overview': overview, 'GET /overview/revenue': { currencies: [], due: [] } })
  window.history.pushState(null, '', '/')
  render(<App />)
  expect(await screen.findByText(m.revenue_empty(), {}, { timeout: 5000 })).toBeTruthy()
  expect(screen.getByText(m.collect_empty())).toBeTruthy()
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
