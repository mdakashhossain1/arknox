import { cleanup, render, screen, waitFor } from '@testing-library/react'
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

const quiet = { maintenance: { on: false }, links: [], bot_check: null }

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  delete window.turnstile
})

test('maintenance shows its notice on every page, in the language asked for', async () => {
  const fetch = serve({
    'GET /platform': () => [200, { ...quiet, maintenance: { on: true, title: 'Back soon', message: 'We are updating Arknox.' } }],
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  expect(await screen.findByRole('heading', { name: 'Back soon' })).toBeTruthy()
  expect(screen.getByText('We are updating Arknox.')).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.auth_login() })).toBeNull()
  expect(fetch.mock.calls[0]![0]).toBe('/api/v1/platform?lang=en')
})

test('a maintenance answer from the server switches to the notice', async () => {
  let on = false
  const fetch = serve({
    'GET /platform': () => [200, on ? { ...quiet, maintenance: { on: true, title: 'Back soon', message: 'Soon.' } } : quiet],
    'POST /auth/login': () => {
      on = true
      return [503, { error: 'maintenance' }]
    },
  })
  window.history.pushState(null, '', '/login')
  render(<App />)
  const user = userEvent.setup()
  await user.type(await screen.findByLabelText(m.field_email()), 'a@example.com')
  await user.type(screen.getByLabelText(m.field_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.auth_login() }))
  expect(await screen.findByRole('heading', { name: 'Back soon' })).toBeTruthy()
  // The browser may still hold the earlier answer; the notice must not wait for it to age.
  const status = () => fetch.mock.calls.filter(([url]) => url.startsWith('/api/v1/platform'))
  expect(status().map(([, init]) => init?.cache)).toEqual([undefined, 'reload'])
  on = false
  await user.click(screen.getByRole('button', { name: m.retry() }))
  expect(await screen.findByRole('button', { name: m.auth_login() })).toBeTruthy()
  expect(status().at(-1)![1]?.cache).toBe('reload')
})

test('a required bot check is shown and its token goes as a header, not in the body', async () => {
  const rendered: Record<string, unknown>[] = []
  window.turnstile = {
    render: (element, options) => {
      rendered.push(options)
      const input = document.createElement('input')
      input.type = 'hidden'
      input.name = 'cf-turnstile-response'
      input.value = 'token-from-cloudflare'
      element.append(input)
      return 'widget-1'
    },
    remove: () => {},
  }
  const fetch = serve({
    'GET /platform': () => [200, { ...quiet, bot_check: { site_key: '0x4AAA' } }],
    'POST /auth/forgot': () => [200, null],
  })
  window.history.pushState(null, '', '/forgot-password')
  render(<App />)
  const user = userEvent.setup()
  await user.type(await screen.findByLabelText(m.field_email()), 'a@example.com')
  await waitFor(() => expect(rendered).toHaveLength(1))
  expect(rendered[0]).toMatchObject({ sitekey: '0x4AAA', language: 'en' })
  await user.click(screen.getByRole('button', { name: m.auth_send_link() }))
  expect(await screen.findByText(m.auth_reset_sent())).toBeTruthy()
  const [, init] = fetch.mock.calls.find(([url]) => url === '/api/v1/auth/forgot')!
  expect(JSON.parse(String(init?.body))).toEqual({ email: 'a@example.com' })
  const headers = (init?.headers ?? {}) as Record<string, string>
  expect(headers['cf-turnstile-response']).toBe('token-from-cloudflare')
})

test('no bot check is drawn while it is off', async () => {
  serve({ 'GET /platform': () => [200, quiet] })
  window.history.pushState(null, '', '/login')
  render(<App />)
  expect(await screen.findByRole('button', { name: m.auth_login() })).toBeTruthy()
  expect(screen.queryByTestId('bot-check')).toBeNull()
})
