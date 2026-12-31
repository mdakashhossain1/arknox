import { cleanup, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import headers from '../../public/_headers?raw'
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

const platform = {
  maintenance: { on: false },
  links: [],
  bot_check: null,
  google: true,
  google_one_tap: { client_id: 'client-1.apps.googleusercontent.com' },
}

type Options = { callback: (response: { credential?: string }) => void; nonce: string }
let options: Options | undefined
const identity = {
  initialize: vi.fn((given: Record<string, unknown>) => {
    options = given as Options
  }),
  prompt: vi.fn(),
  cancel: vi.fn(),
}

beforeEach(() => {
  options = undefined
  sessionStorage.clear()
  window.google = { accounts: { id: identity } }
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.clearAllMocks()
  delete window.google
})

test('One Tap starts with the public client id and a server nonce, never asks to auto select', async () => {
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  await waitFor(() => expect(identity.prompt).toHaveBeenCalled())
  expect(identity.initialize).toHaveBeenCalledWith(
    expect.objectContaining({
      client_id: 'client-1.apps.googleusercontent.com',
      nonce: 'n-1',
      auto_select: false,
      cancel_on_tap_outside: true,
      itp_support: true,
      context: 'signin',
    }),
  )
  expect(screen.getByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })).toBeTruthy()
})

test('a credential is sent to the server and signs the person in', async () => {
  let sent: unknown
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
    'POST /auth/google/one-tap': (init) => {
      sent = JSON.parse(String(init?.body))
      return [200, { result: 'signed_in', user: { pid: 'u1', name: 'Asha', email: 'asha@example.com', email_verified: true, language: 'en' } }]
    },
    'GET /organizations': () => [200, []],
  })
  window.history.pushState(null, '', '/register')
  render(<App />)
  await waitFor(() => expect(options).toBeDefined())
  expect(identity.initialize).toHaveBeenCalledWith(expect.objectContaining({ context: 'signup' }))
  options?.callback({ credential: 'the.id.token' })
  await waitFor(() => expect(sent).toEqual({ credential: 'the.id.token', intent: 'sign_up', lang: 'en' }))
  await waitFor(() => expect(window.location.pathname).toBe('/'))
})

test('an account that needs its password goes to the link screen', async () => {
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
    'POST /auth/google/one-tap': () => [200, { result: 'link_required' }],
    'GET /auth/google/link': () => [200, { email: 'a***@example.com' }],
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  await waitFor(() => expect(options).toBeDefined())
  options?.callback({ credential: 'the.id.token' })
  await waitFor(() => expect(window.location.pathname).toBe('/login/google'))
})

test('a refusal is said in words and the other sign-in ways stay', async () => {
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
    'POST /auth/google/one-tap': () => [400, { error: 'unverified_email' }],
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  await waitFor(() => expect(options).toBeDefined())
  options?.callback({ credential: 'the.id.token' })
  expect(await screen.findByText(m.oauth_error_unverified({ provider: 'Google' }))).toBeTruthy()
  expect(screen.getByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })).toBeTruthy()
})

test('a dismissed prompt is remembered for the session and not shown again', async () => {
  identity.prompt.mockImplementation((listener) =>
    listener({ isDismissedMoment: () => true, getDismissedReason: () => 'user_cancel' }),
  )
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
  })
  window.history.pushState(null, '', '/login')
  const first = render(<App />)
  await waitFor(() => expect(identity.prompt).toHaveBeenCalledTimes(1))
  first.unmount()
  render(<App />)
  await screen.findByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })
  expect(identity.prompt).toHaveBeenCalledTimes(1)
})

test('leaving the page cancels the prompt', async () => {
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
  })
  window.history.pushState(null, '', '/login')
  const page = render(<App />)
  await waitFor(() => expect(identity.prompt).toHaveBeenCalled())
  page.unmount()
  expect(identity.cancel).toHaveBeenCalled()
})

test('nothing of Google is loaded while Google is off, or when its script cannot load', async () => {
  const fetch = serve({
    'GET /platform': () => [200, { ...platform, google: false, google_one_tap: null }],
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  await screen.findByRole('button', { name: m.auth_login() })
  expect(identity.initialize).not.toHaveBeenCalled()
  expect(fetch.mock.calls.some(([url]) => String(url).includes('one-tap'))).toBe(false)
})

test('blocked Google script leaves email sign-in and the Google button working', async () => {
  delete window.google
  serve({
    'GET /platform': () => [200, platform],
    'POST /auth/google/one-tap/nonce': () => [200, { nonce: 'n-1' }],
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  const script = await waitFor(() => {
    const found = document.querySelector<HTMLScriptElement>('script[src^="https://accounts.google.com/gsi/client"]')
    expect(found).toBeTruthy()
    return found as HTMLScriptElement
  })
  expect(script.src).toContain('hl=en')
  script.onerror?.(new Event('error'))
  expect(await screen.findByRole('button', { name: m.auth_login() })).toBeTruthy()
  expect(screen.getByRole('link', { name: m.oauth_continue({ provider: 'Google' }) })).toBeTruthy()
})

test('the page policy allows only the exact Google Identity addresses, and inline only for style elements', () => {
  const policy = (directive: string) =>
    headers
      .split(';')
      .map((part: string) => part.trim().replace(/^Content-Security-Policy:\s*/, ''))
      .find((part: string) => part.startsWith(`${directive} `))
      ?.split(' ') ?? []
  expect(policy('script-src')).toContain('https://accounts.google.com/gsi/client')
  expect(policy('connect-src')).toContain('https://accounts.google.com/gsi/')
  expect(policy('frame-src')).toContain('https://accounts.google.com/gsi/')
  expect(policy('style-src')).toEqual(["style-src", "'self'", 'https://accounts.google.com/gsi/style'])
  expect(policy('script-src')).not.toContain("'unsafe-inline'")
  expect(policy('script-src')).not.toContain("'unsafe-eval'")
  expect(policy('style-src')).not.toContain("'unsafe-inline'")
  const inlineDirectives = headers
    .split(';')
    .map((part: string) => part.trim().replace(/^Content-Security-Policy:\s*/, ''))
    .filter((part: string) => part.includes("'unsafe-inline'"))
    .map((part: string) => part.split(' ')[0])
  expect(inlineDirectives).toEqual(['style-src-elem', 'style-src-attr'])
  expect(headers).not.toMatch(/\*\.google|https:\/\/accounts\.google\.com[ ;]/)
})
