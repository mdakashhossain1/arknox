import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'

vi.setConfig({ testTimeout: 15_000 })
import { ToastProvider } from '@/components/ui/toast'
import App from '../App'
import type { Session, Staff } from '../data'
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
const platform = {
  maintenance: { on: false, texts: { en: { title: 'Back soon', message: 'We are updating Arknox.' } } },
  links: [{ pid: 'a0000000-0000-4000-8000-000000000001', platform: 'linkedin', url: 'https://www.linkedin.com/company/arknox', active: true }],
  botCheck: { required: false, staffRequired: false, siteKey: '', secretKey: { set: false }, configured: false },
  google: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: 'https://panel.example.org/api/v1/auth/google/callback' },
}

function serve(routes: Record<string, { status?: number; body?: unknown }>) {
  const calls: { method: string; path: string; body?: unknown }[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '')
    const method = init?.method ?? 'GET'
    calls.push({ method, path, body: init?.body && JSON.parse(init.body as string) })
    const reply = routes[`${method} ${path}`] ?? { status: 404, body: { error: 'not_found' } }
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

function open(path: string) {
  window.history.pushState(null, '', path)
  render(
    <ToastProvider>
      <App />
    </ToastProvider>,
  )
  return userEvent.setup()
}

test('the maintenance text is saved per language from the real settings', async () => {
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /settings/platform': { body: platform },
    'PUT /settings/maintenance': { body: {} },
  })
  const user = open('/settings')
  const heading = await screen.findByDisplayValue('Back soon', undefined, { timeout: 8000 })
  expect(heading).toBeTruthy()
  expect(screen.getByText('https://www.linkedin.com/company/arknox')).toBeTruthy()

  await user.click(screen.getByRole('tab', { name: new Intl.DisplayNames(['hi'], { type: 'language' }).of('hi')! }))
  const panel = screen.getByRole('tabpanel', { name: new Intl.DisplayNames(['hi'], { type: 'language' }).of('hi')! })
  expect(within(panel).getByText(m.maintenance_fallback())).toBeTruthy()
  await user.type(within(panel).getByLabelText(m.maintenance_heading()), 'जल्द लौटेंगे')
  await user.type(within(panel).getByLabelText(m.maintenance_message()), 'Arknox अपडेट हो रहा है।')
  await user.click(screen.getAllByRole('button', { name: m.save() })[0]!)

  await waitFor(() => expect(calls.some((call) => call.method === 'PUT')).toBe(true))
  expect(calls.find((call) => call.method === 'PUT')).toEqual({
    method: 'PUT',
    path: '/settings/maintenance',
    body: {
      on: false,
      texts: {
        en: { title: 'Back soon', message: 'We are updating Arknox.' },
        hi: { title: 'जल्द लौटेंगे', message: 'Arknox अपडेट हो रहा है।' },
      },
    },
  })
})

test('the bot check says whether it is configured', async () => {
  serve({
    'GET /auth/session': { body: ready() },
    'GET /settings/platform': { body: { ...platform, botCheck: { required: true, staffRequired: false, siteKey: '0x4AAA', secretKey: { set: true }, configured: true } } },
  })
  open('/settings/sign-in')
  expect(await screen.findByText(m.bot_configured(), undefined, { timeout: 8000 })).toBeTruthy()
})

test('the staff sign-in switch has its own state beside the client one', async () => {
  serve({
    'GET /auth/session': { body: ready() },
    'GET /settings/platform': { body: { ...platform, botCheck: { required: false, staffRequired: true, siteKey: '0x4AAA', secretKey: { set: true }, configured: true } } },
  })
  open('/settings/sign-in')
  const staff = await screen.findByRole('switch', { name: m.bot_staff_switch() }, { timeout: 8000 })
  expect(staff.getAttribute('aria-checked')).toBe('true')
  expect(screen.getByRole('switch', { name: m.bot_switch() }).getAttribute('aria-checked')).toBe('false')
})

test('saving a half-written translation opens its tab instead of doing nothing', async () => {
  const calls = serve({ 'GET /auth/session': { body: ready() }, 'GET /settings/platform': { body: platform } })
  const user = open('/settings')
  await screen.findByDisplayValue('Back soon')
  const name = (code: string) => new Intl.DisplayNames([code], { type: 'language' }).of(code)!
  const [english, hindi] = ['en', 'hi'].map((code) => screen.getByRole('tab', { name: name(code) }))
  const panel = () => within(screen.getByRole('tabpanel', { name: name('hi') }))
  await user.click(hindi!)
  await user.type(panel().getByLabelText(m.maintenance_heading()), 'जल्द लौटेंगे')
  await user.click(english!)
  await user.click(screen.getAllByRole('button', { name: m.save() })[0]!)
  expect(hindi!.getAttribute('aria-selected')).toBe('true')
  expect(panel().getByText(m.field_required())).toBeTruthy()
  expect(calls.some((call) => call.method === 'PUT')).toBe(false)
})
