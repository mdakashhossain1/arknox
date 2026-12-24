import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { formatDateTime } from '../format'
import { m } from '../paraglide/messages'

const asha: User = { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en' }
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }

type Reply = [status: number, body?: unknown]

function serve(signIns: () => Reply) {
  const routes: Record<string, () => Reply> = {
    'GET /auth/current': () => [200, asha],
    'GET /organizations': () => [200, [studio]],
    'GET /organizations/o1/api-keys': () => [200, []],
    'GET /auth/sign-ins': signIns,
  }
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const [status, body] = routes[`${init?.method ?? 'GET'} ${url.replace('/api/v1', '')}`]?.() ?? [404]
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

const row = (days: number, country: string | null, browser = 'chrome', system = 'windows') => ({
  at: new Date(Date.UTC(2026, 11, 20 - days, 9, 30)).toISOString(),
  country,
  device: { browser, system },
})

function open() {
  window.history.pushState(null, '', '/account')
  render(<App />)
  return userEvent.setup()
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('the list names the device, the country and the time, and never an address', async () => {
  serve(() => [200, [row(0, 'IN'), row(2, 'DE', 'safari', 'ios'), row(5, null, 'other', 'other')]])
  open()
  const list = await screen.findByRole('list', { name: m.recent_sign_ins() })
  const items = within(list).getAllByRole('listitem')
  expect(items).toHaveLength(3)
  expect(within(items[0]!).getByText(m.signins_device({ browser: 'Chrome', system: 'Windows' }))).toBeTruthy()
  expect(within(items[0]!).getByText(new Intl.DisplayNames('en', { type: 'region' }).of('IN')!)).toBeTruthy()
  expect(within(items[1]!).getByText(m.signins_device({ browser: 'Safari', system: 'iOS' }))).toBeTruthy()
  expect(within(items[2]!).getByText(m.signins_place_unknown())).toBeTruthy()
  expect(within(items[2]!).getByText(m.signins_device_other())).toBeTruthy()
  expect(list.textContent).not.toMatch(/\d+\.\d+\.\d+/)
})

test('the last sign-in line shows the one before this session and links to the list', async () => {
  serve(() => [200, [row(0, 'IN'), row(2, 'DE', 'safari', 'ios')]])
  open()
  const line = await screen.findByText(/Last sign-in:/)
  expect(line.textContent).toContain('Safari on iOS')
  expect(line.textContent).toContain('Germany')
  expect(line.textContent).toContain(formatDateTime(row(2, 'DE').at))
  const link = screen.getByRole('link', { name: m.last_sign_in_link() })
  expect(link.getAttribute('href')).toBe('#recent-sign-ins')
})

test('with only this sign-in there is no last sign-in line', async () => {
  serve(() => [200, [row(0, 'IN')]])
  open()
  await screen.findByRole('list', { name: m.recent_sign_ins() })
  expect(screen.queryByRole('link', { name: m.last_sign_in_link() })).toBeNull()
})

test('a person with no sign-ins sees the empty state', async () => {
  serve(() => [200, []])
  open()
  expect(await screen.findByText(m.signins_empty())).toBeTruthy()
  expect(screen.getByText(m.signins_empty_hint())).toBeTruthy()
})

test('a failed load says so and Try again reads the list again', async () => {
  let calls = 0
  serve(() => (++calls === 1 ? [500, { error: 'internal' }] : [200, [row(0, 'IN')]]))
  const user = open()
  const alert = await screen.findAllByRole('alert')
  expect(alert.length).toBeGreaterThan(0)
  const section = screen.getByRole('heading', { name: m.recent_sign_ins() }).closest('section')!
  await user.click(await within(section).findByRole('button', { name: m.retry() }))
  expect(await screen.findByRole('list', { name: m.recent_sign_ins() })).toBeTruthy()
  expect(calls).toBe(2)
})

test('Show more reveals the rest of a long list', async () => {
  serve(() => [200, Array.from({ length: 12 }, (_, index) => row(index, 'IN'))])
  const user = open()
  const list = await screen.findByRole('list', { name: m.recent_sign_ins() })
  expect(within(list).getAllByRole('listitem')).toHaveLength(5)
  await user.click(screen.getByRole('button', { name: m.signins_show_more() }))
  expect(within(list).getAllByRole('listitem')).toHaveLength(12)
  expect(screen.queryByRole('button', { name: m.signins_show_more() })).toBeNull()
})
