import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'

vi.setConfig({ testTimeout: 15_000 })
import { ToastProvider } from '@/components/ui/toast'
import App from '../App'
import type { MailSettings, Session, Staff } from '../data'
import { m } from '../paraglide/messages'

const owner: Staff = {
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role: 'owner',
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
}
const ready = (): Session => ({ step: 'ready', staff: owner, expiresAt: Date.now() + 30 * 60_000 })
const connection = 'c0000000-0000-4000-8000-000000000001'
const sender = 'd0000000-0000-4000-8000-000000000001'
const mail: MailSettings = {
  connections: [
    {
      pid: connection,
      name: 'Main server',
      host: 'smtp.mail.example',
      port: 465,
      encryption: 'ssl',
      username: 'no-reply@arknox.example',
      password: { set: true, updatedAt: '2026-12-01T00:00:00.000Z' },
    },
  ],
  senders: [
    { pid: sender, fromName: 'Arknox', fromAddress: 'no-reply@arknox.example', replyTo: '', connection, isDefault: true, on: true },
  ],
  purposes: {},
}

// The settings page reads the platform settings for every tab.
const fallback: Record<string, { status?: number; body?: unknown }> = {
  'GET /settings/platform': {
    body: {
      maintenance: { on: false, texts: { en: { title: 'Back soon', message: 'Soon.' } } },
      links: [],
      botCheck: { required: false, staffRequired: false, siteKey: '', secretKey: { set: false }, configured: false },
      google: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
      github: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
      claude: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
      chatgpt: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
    },
  },
}

function serve(routes: Record<string, { status?: number; body?: unknown }>) {
  const calls: { method: string; path: string; body?: unknown }[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '')
    const method = init?.method ?? 'GET'
    calls.push({ method, path, body: init?.body && JSON.parse(init.body as string) })
    const reply = routes[`${method} ${path}`] ?? fallback[`${method} ${path}`] ?? { status: 404, body: { error: 'not_found' } }
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return calls
}

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('the email settings come from the API, and a test goes to the signed-in staff member', async () => {
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /settings/email': { body: mail },
    [`POST /settings/email/senders/${sender}/test`]: { body: {} },
  })
  window.history.pushState(null, '', '/settings/email')
  render(
    <ToastProvider>
      <App />
    </ToastProvider>,
  )
  const user = userEvent.setup()

  const [test] = await screen.findAllByRole('button', { name: m.mail_test_label({ address: 'no-reply@arknox.example' }) }, { timeout: 8000 })
  await user.click(test!)
  expect(await screen.findByText(m.mail_test_sent({ email: owner.email }))).toBeTruthy()
  const sent = calls.find((call) => call.path.endsWith('/test'))
  expect(sent).toEqual({ method: 'POST', path: `/settings/email/senders/${sender}/test`, body: undefined })
  await waitFor(() => expect(calls.filter((call) => call.path === '/settings/email').length).toBeGreaterThan(1))
})

test('a refused test shows the message for its code', async () => {
  serve({
    'GET /auth/session': { body: ready() },
    'GET /settings/email': { body: mail },
    [`POST /settings/email/senders/${sender}/test`]: { status: 502, body: { error: 'send_failed' } },
  })
  window.history.pushState(null, '', '/settings/email')
  render(
    <ToastProvider>
      <App />
    </ToastProvider>,
  )
  const user = userEvent.setup()
  const [test] = await screen.findAllByRole('button', { name: m.mail_test_label({ address: 'no-reply@arknox.example' }) }, { timeout: 8000 })
  await user.click(test!)
  expect(await screen.findByText(m.error_send_failed())).toBeTruthy()
})
