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
  const link = await screen.findByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })
  expect(link.getAttribute('href')).toBe('/api/v1/auth/google/start?intent=sign_up&lang=en')
})

test('only the providers that are on get a button, one under the other', async () => {
  serve({ 'GET /platform': () => [200, { ...withGoogle, google: false, github: true, claude: true, chatgpt: false }] })
  window.history.pushState(null, '', '/login')
  render(<App />)
  const github = await screen.findByRole('link', { name: m.oauth_continue({ provider: 'GitHub' }) })
  expect(github.getAttribute('href')).toBe('/api/v1/auth/github/start?intent=sign_in&lang=en')
  const names = screen.getAllByRole('link').map((link) => link.textContent)
  expect(names).toContain(m.oauth_continue({ provider: 'Claude' }))
  expect(names).not.toContain(m.oauth_continue({ provider: 'Google' }))
  expect(names).not.toContain(m.oauth_continue({ provider: 'ChatGPT' }))
})

test('no button while a provider is off, and a problem from it is said in words', async () => {
  serve({ 'GET /platform': () => [200, { ...withGoogle, google: false }] })
  window.history.pushState(null, '', '/login?github_error=unverified_email')
  render(<App />)
  expect(await screen.findByText(m.oauth_error_unverified({ provider: 'GitHub' }))).toBeTruthy()
  expect(screen.queryByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })).toBeNull()
})

test('every provider has its own problem and no-account words', async () => {
  serve({ 'GET /platform': () => [200, withGoogle] })
  window.history.pushState(null, '', '/register?chatgpt=no_account')
  render(<App />)
  expect(await screen.findByText(m.oauth_no_account({ provider: 'ChatGPT' }))).toBeTruthy()
})

test('a made-up problem code in the address shows the general problem, not a crash', async () => {
  serve({ 'GET /platform': () => [200, withGoogle] })
  window.history.pushState(null, '', '/login?claude_error=constructor')
  render(<App />)
  expect(await screen.findByText(m.oauth_error_failed({ provider: 'Claude' }))).toBeTruthy()
})

test('an existing account is linked with its password', async () => {
  let sent: unknown
  serve({
    'GET /platform': () => [200, withGoogle],
    'GET /auth/github/link': () => [200, { email: 'a***@example.com' }],
    'POST /auth/github/link': (init) => {
      sent = JSON.parse(String(init?.body))
      return [200, { pid: 'u1', name: 'Asha', email: 'asha@example.com', email_verified: true, language: 'en' }]
    },
    'GET /organizations': () => [200, []],
  })
  window.history.pushState(null, '', '/login/github')
  render(<App />)
  const user = userEvent.setup()
  expect(await screen.findByText(m.oauth_link_text({ email: 'a***@example.com', provider: 'GitHub' }))).toBeTruthy()
  await user.type(screen.getByLabelText(m.field_password()), 'correct-horse-battery')
  await user.click(screen.getByRole('button', { name: m.oauth_link_button() }))
  expect((await screen.findAllByText(m.organization_none())).length).toBeGreaterThan(0)
  expect(sent).toEqual({ password: 'correct-horse-battery' })
})

test('an unknown provider in the address goes back to sign in', async () => {
  serve({ 'GET /platform': () => [200, withGoogle] })
  window.history.pushState(null, '', '/login/facebook')
  render(<App />)
  expect(await screen.findByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })).toBeTruthy()
  expect(window.location.pathname).toBe('/login')
})
