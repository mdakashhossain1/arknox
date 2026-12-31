import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { m } from '../paraglide/messages'

type Reply = [status: number, body?: unknown]

function serve(routes: Record<string, (init?: RequestInit) => Reply>) {
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const key = `${init?.method ?? 'GET'} ${url.replace('/api/v1', '').split('?')[0]}`
    const [status, body] = routes[key]?.(init) ?? [401, null]
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

const withGoogle = { maintenance: { on: false }, links: [], bot_check: null, google: true }

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('the Google button starts a page visit with the intent and language', async () => {
  serve({ 'GET /platform': () => [200, withGoogle] })
  window.history.pushState(null, '', '/register')
  render(<App />)
  const link = await screen.findByRole('link', { name: m.google_continue() })
  expect(link.getAttribute('href')).toBe('/api/v1/auth/google/start?intent=sign_up&lang=en')
})

test('no Google button while it is off, and a problem from Google is said in words', async () => {
  serve({ 'GET /platform': () => [200, { ...withGoogle, google: false }] })
  window.history.pushState(null, '', '/login?google_error=unverified_email')
  render(<App />)
  expect(await screen.findByText(m.google_error_unverified())).toBeTruthy()
  expect(screen.queryByRole('link', { name: m.google_continue() })).toBeNull()
})

test('a made-up problem code in the address shows the general problem, not a crash', async () => {
  serve({ 'GET /platform': () => [200, withGoogle] })
  window.history.pushState(null, '', '/login?google_error=constructor')
  render(<App />)
  expect(await screen.findByText(m.google_error_failed())).toBeTruthy()
})

test('an existing account is linked with its password', async () => {
  let sent: unknown
  serve({
    'GET /platform': () => [200, withGoogle],
    'GET /auth/google/link': () => [200, { email: 'a***@example.com' }],
    'POST /auth/google/link': (init) => {
      sent = JSON.parse(String(init?.body))
      return [200, { pid: 'u1', name: 'Asha', email: 'asha@example.com', email_verified: true, language: 'en' }]
    },
    'GET /organizations': () => [200, []],
  })
  window.history.pushState(null, '', '/login/google')
  render(<App />)
  const user = userEvent.setup()
  expect(await screen.findByText(m.google_link_text({ email: 'a***@example.com' }))).toBeTruthy()
  await user.type(screen.getByLabelText(m.field_password()), 'correct-horse-battery')
  await user.click(screen.getByRole('button', { name: m.google_link_button() }))
  expect((await screen.findAllByText(m.organization_none())).length).toBeGreaterThan(0)
  expect(sent).toEqual({ password: 'correct-horse-battery' })
})
