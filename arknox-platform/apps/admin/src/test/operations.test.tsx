import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Job, JobsSummary, PaymentSettings, Session, Staff, StaffRole } from '../data'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'

const person = (role: StaffRole): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

type Reply = { status?: number; body?: unknown }

function serve(role: StaffRole, routes: Record<string, Reply | ((query: URLSearchParams) => Reply)>) {
  const asked: string[] = []
  const session: Session = { step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const [path, search] = url.replace('/api/v1/admin', '').split('?')
    asked.push(`${path}?${search ?? ''}`)
    const route = routes[`${init?.method ?? 'GET'} ${path}`] ?? (path === '/auth/session' ? { body: session } : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? route(new URLSearchParams(search)) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return asked
}

function open(path: string) {
  window.history.pushState(null, '', path)
  render(<App />)
  return userEvent.setup()
}

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

afterEach(() => {
  cleanup()
  sessionStorage.clear()
  vi.unstubAllGlobals()
})

const turnedOn: PaymentSettings = {
  razorpay: {
    on: true,
    mode: 'test',
    liveAllowed: false,
    keyIdEnd: '0001',
    webhookSecretSet: true,
    webhookPath: '/api/v1/webhooks/razorpay',
    events: ['payment.captured', 'order.paid', 'refund.processed'],
    currencies: ['INR'],
    maxAmount: 50_000_000,
    lastCredited: new Date(Date.now() - 2 * 3_600_000).toISOString(),
    uncredited30d: 2,
    projectUnpaid30d: 0,
  },
}

test('Settings › Payments shows what the API host has set, read only, with no secret field', async () => {
  serve('owner', { 'GET /settings/payments': { body: turnedOn } })
  open('/settings/payments')
  expect(await screen.findByText(m.payments_on_test(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.getByText('…0001')).toBeDefined()
  expect(screen.getByText(m.payments_secret_set())).toBeDefined()
  expect(screen.getByText('/api/v1/webhooks/razorpay')).toBeDefined()
  expect(screen.getByText(m.payments_webhook_path_hint())).toBeDefined()
  expect(screen.getByText('refund.processed')).toBeDefined()
  expect(screen.getByText(formatMoney(50_000_000, 'INR'))).toBeDefined()
  expect(screen.getByText(m.payments_live_blocked())).toBeDefined()
  const warning = screen.getByText(m.payments_uncredited({ count: '2' })).closest('[role=alert]') as HTMLElement
  const link = within(warning).getByRole('link', { name: m.payments_open_audit() })
  expect(link.getAttribute('href')).toMatch(/^\/audit\?action=gateway_payment_uncredited&from=\d{4}-\d{2}-\d{2}$/)
  expect(screen.queryByText(m.payments_project_unpaid({ count: '0' }))).toBeNull()
  // Nothing on this screen can change a key, and Cashfree is not listed.
  expect(document.querySelector('input')).toBeNull()
  expect(screen.queryByRole('switch')).toBeNull()
  expect(screen.queryByText('Cashfree')).toBeNull()
})

test('Settings › Payments says when Razorpay is off', async () => {
  const off: PaymentSettings = {
    razorpay: { on: false, liveAllowed: false, webhookSecretSet: false, webhookPath: '/api/v1/webhooks/razorpay', events: [], currencies: [], uncredited30d: 0, projectUnpaid30d: 0 },
  }
  serve('owner', { 'GET /settings/payments': { body: off } })
  open('/settings/payments')
  expect(await screen.findByText(m.payments_off_title(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.getByText(m.payments_off_badge())).toBeDefined()
  expect(screen.getByText(m.payments_keys_note())).toBeDefined()
  expect(screen.queryByText(m.payments_key_id())).toBeNull()
})

const summary: JobsSummary = {
  counts: { failed: 1, queued: 0, running: 0, done: 3 },
  runs: [{ name: 'daily', startedAt: '2026-12-21T00:30:00Z', finishedAt: '2026-12-21T00:30:05Z', outcome: 'ok', jobsStarted: 2 }],
  noDailyRun26h: true,
  kinds: ['billing.autopay', 'mail.quotation', 'mail.staff_link'],
}
const failed: Job = {
  pid: '4f2a9c1e-0000-4000-8000-00000000a001',
  kind: 'mail.quotation',
  status: 'failed',
  attempts: 5,
  createdAt: '2026-12-21T08:00:00Z',
  startedAt: '2026-12-21T08:10:00Z',
  finishedAt: '2026-12-21T08:10:02Z',
  lastError: 'smtp refused the message',
}

test('an Owner opens Operations from the rail and reads a failed job in its sheet', async () => {
  const asked = serve('owner', {
    'GET /jobs/summary': { body: summary },
    'GET /jobs': (query) => ({
      body: query.get('status') === 'failed' ? { items: [failed], total: 1, page: 1, pageSize: 25 } : { items: [], total: 0, page: 1, pageSize: 25 },
    }),
  })
  const user = open('/operations')
  expect(await screen.findByText(m.operations_no_daily(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.getAllByRole('link', { name: m.nav_operations() }).length).toBeGreaterThan(0)
  expect(screen.getByText(m.schedule_jobs_started({ count: '2' }))).toBeDefined()
  expect(screen.getAllByText(m.schedule_never())).toHaveLength(2)
  const rows = await screen.findAllByText(m.job_kind_mail_quotation())
  expect(screen.queryByText('mail.quotation')).toBeNull()
  expect(asked).toContain('/jobs?page=1&status=failed')

  await user.click(rows[0]!)
  const sheet = await screen.findByRole('dialog')
  expect(within(sheet).getByText('smtp refused the message')).toBeDefined()
  expect(within(sheet).getByText(failed.pid)).toBeDefined()
  expect(within(sheet).getByText(m.job_retry_later())).toBeDefined()
  expect(within(sheet).queryByRole('button', { name: /retry/i })).toBeNull()

  await user.keyboard('{Escape}')
  await user.click(screen.getByRole('tab', { name: new RegExp(m.job_status_done()) }))
  expect(await screen.findByText(m.jobs_empty_done())).toBeDefined()
  await waitFor(() => expect(asked).toContain('/jobs?page=1&status=done'))
})

test('Operations is the Owner\'s only', async () => {
  serve('finance', {})
  open('/operations')
  expect(await screen.findByText(m.not_found_hint(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.queryByRole('link', { name: m.nav_operations() })).toBeNull()
})

test('Home shows failed background jobs to an Owner', async () => {
  serve('owner', {
    'GET /overview': {
      body: {
        totals: { users: 1, organizations: 1, activeKeys: 0 },
        lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0, failedSignIns: 0 },
        signUps: [],
        attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
        recent: [],
      },
    },
    'GET /jobs/summary': { body: { ...summary, counts: { ...summary.counts, failed: 4 } } },
  })
  open('/')
  const line = (await screen.findByText(m.attention_failed_jobs(), {}, { timeout: 5000 })).closest('a') as HTMLElement
  expect(line.getAttribute('href')).toBe('/operations')
  expect(within(line).getByText('4')).toBeDefined()
})
