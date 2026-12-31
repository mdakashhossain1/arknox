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

const cashfreeOn: PaymentSettings['cashfree'] = {
  on: true,
  mode: 'sandbox',
  liveAllowed: false,
  appIdEnd: '0002',
  secretKeySet: true,
  webhookPath: '/api/v1/webhooks/cashfree',
  events: ['PAYMENT_SUCCESS_WEBHOOK', 'REFUND_STATUS_WEBHOOK'],
  currencies: ['INR', 'USD'],
  maxAmount: 10_000_000,
  lastCredited: new Date(Date.now() - 5 * 3_600_000).toISOString(),
}
const cashfreeOff: PaymentSettings['cashfree'] = {
  on: false,
  liveAllowed: false,
  secretKeySet: false,
  webhookPath: '/api/v1/webhooks/cashfree',
  events: [],
  currencies: [],
}

const turnedOn: PaymentSettings = {
  cashfree: cashfreeOn,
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
    uncredited: 2,
    projectUnpaid30d: 1,
  },
}

test('Settings › Payments shows what the API host has set, read only, with no secret field', async () => {
  serve('owner', { 'GET /settings/payments': { body: turnedOn } })
  open('/settings/payments')
  expect((await screen.findAllByText(m.payments_on_test(), {}, { timeout: 5000 })).length).toBe(2)
  expect(screen.getByText('…0001')).toBeDefined()
  expect(screen.getAllByText(m.payments_secret_set())).toHaveLength(2)
  expect(screen.getByText('/api/v1/webhooks/razorpay')).toBeDefined()
  // Cashfree has its own card, above Razorpay's, with its own address and events, and no secret.
  const cards = screen.getAllByRole('heading', { level: 2 }).map((heading) => heading.textContent)
  expect(cards.slice(0, 2)).toEqual(['Cashfree', 'Razorpay'])
  expect(screen.getByText('…0002')).toBeDefined()
  expect(screen.getByText(m.payments_app_id())).toBeDefined()
  expect(screen.getByText(m.payments_secret_key())).toBeDefined()
  expect(screen.getByText('/api/v1/webhooks/cashfree')).toBeDefined()
  expect(screen.getByText('PAYMENT_SUCCESS_WEBHOOK')).toBeDefined()
  expect(screen.getByText(m.payments_cashfree_events_hint())).toBeDefined()
  expect(screen.getByText(formatMoney(10_000_000, 'USD'))).toBeDefined()
  expect(screen.getAllByText(m.payments_webhook_path_hint())).toHaveLength(2)
  expect(screen.getByText('refund.processed')).toBeDefined()
  expect(screen.getByText(formatMoney(50_000_000, 'INR'))).toBeDefined()
  expect(screen.getByText(m.payments_live_blocked())).toBeDefined()
  const warning = screen.getByText(m.payments_uncredited({ count: 2 })).closest('[role=alert]') as HTMLElement
  const decide = within(warning).getByRole('link', { name: m.payments_open_approvals() })
  expect(decide.getAttribute('href')).toBe('/billing?tab=approvals')
  // Both ends: the Audit page reads a lone `from` as that one day.
  const unpaid = screen.getByText(m.payments_project_unpaid({ count: 1 })).closest('[role=alert]') as HTMLElement
  const href = new URL(within(unpaid).getByRole('link', { name: m.payments_open_audit() }).getAttribute('href')!, 'http://admin.test')
  expect(href.pathname).toBe('/audit')
  expect(href.searchParams.get('action')).toBe('gateway_project_unpaid')
  const day = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`
  expect(href.searchParams.get('to')).toBe(day(new Date()))
  expect(href.searchParams.get('from')).toBe(day(new Date(Date.now() - 30 * 86_400_000)))
  // Nothing on this screen can change a key.
  expect(document.querySelector('input')).toBeNull()
  expect(screen.queryByRole('switch')).toBeNull()
})

test('Settings › Payments says when Razorpay is off', async () => {
  const off: PaymentSettings = {
    cashfree: cashfreeOff,
    razorpay: { on: false, liveAllowed: false, webhookSecretSet: false, webhookPath: '/api/v1/webhooks/razorpay', events: [], currencies: [], uncredited: 0, projectUnpaid30d: 0 },
  }
  serve('owner', { 'GET /settings/payments': { body: off } })
  open('/settings/payments')
  expect(await screen.findByText(m.payments_off_title(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.getByText(m.payments_cashfree_off_title())).toBeDefined()
  expect(screen.getAllByText(m.payments_off_badge())).toHaveLength(2)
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
  expect(screen.getByText(m.schedule_jobs_started({ count: 2 }))).toBeDefined()
  expect(screen.getAllByText(m.schedule_never())).toHaveLength(2)
  const rows = await screen.findAllByText(m.job_kind_mail_quotation())
  expect(screen.queryByText('mail.quotation')).toBeNull()
  expect(asked).toContain('/jobs?page=1&status=failed')

  await user.click(rows[0]!)
  const sheet = await screen.findByRole('dialog')
  // Not one of the API's codes: shown as it came, under a "Technical detail" label.
  expect(within(sheet).getByText(m.job_error_detail())).toBeDefined()
  expect(within(sheet).getByText('smtp refused the message')).toBeDefined()
  expect(within(sheet).getByText(failed.pid)).toBeDefined()
  expect(within(sheet).getByRole('button', { name: m.job_retry() })).toBeDefined()
  expect(within(sheet).queryByText(m.job_error_check_mail())).toBeNull()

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
        lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0, failedSignIns: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
        signUps: [],
        attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
        recent: [],
      },
    },
    'GET /jobs/summary': { body: { ...summary, counts: { ...summary.counts, failed: 4 } } },
  })
  open('/')
  const line = (await screen.findByText(m.attention_failed_jobs({ count: 4 }), {}, { timeout: 5000 })).closest('a') as HTMLElement
  expect(line.getAttribute('href')).toBe('/operations')
  expect(within(line).getByText('4')).toBeDefined()
})

test('a known error code reads as words, never as its code', async () => {
  serve('owner', {
    'GET /jobs/summary': { body: summary },
    'GET /jobs': { body: { items: [{ ...failed, lastError: 'mail_send_failed' }], total: 1, page: 1, pageSize: 25 } },
  })
  const user = open('/operations')
  const rows = await screen.findAllByText(m.job_kind_mail_quotation(), {}, { timeout: 5000 })
  await user.click(rows[0]!)
  const sheet = await screen.findByRole('dialog')
  expect(within(sheet).getByText(m.job_error_mail_send_failed())).toBeDefined()
  expect(within(sheet).queryByText('mail_send_failed')).toBeNull()
  expect(within(sheet).queryByText(m.job_error_detail())).toBeNull()
  expect(within(sheet).getByRole('link', { name: m.job_error_mail_settings() }).getAttribute('href')).toBe('/settings/email')
})

test('with no daily run ever recorded, Operations says so plainly instead of warning about 26 hours', async () => {
  serve('owner', {
    'GET /jobs/summary': { body: { ...summary, runs: [] } },
    'GET /jobs': { body: { items: [], total: 0, page: 1, pageSize: 25 } },
  })
  open('/operations')
  expect(await screen.findByText(m.operations_no_daily_never(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.queryByText(m.operations_no_daily())).toBeNull()
})

test('a page number past the end moves to the last page, and a refused one to the first', async () => {
  const asked = serve('owner', {
    'GET /jobs/summary': { body: summary },
    'GET /jobs': (query) => {
      const page = Number(query.get('page'))
      if (page > 10_000) return { status: 400, body: { error: 'invalid_request' } }
      return { body: { items: page <= 2 ? [failed] : [], total: 30, page, pageSize: 25 } }
    },
  })
  open('/operations?page=99')
  await waitFor(() => expect(asked).toContain('/jobs?page=2&status=failed'), { timeout: 5000 })
  expect(new URLSearchParams(window.location.search).get('page')).toBe('2')
  cleanup()
  const capped = serve('owner', {
    'GET /jobs/summary': { body: summary },
    'GET /jobs': (query) => ({ body: { items: [], total: 30, page: Number(query.get('page')), pageSize: 25 } }),
  })
  open('/operations?page=999999999')
  await waitFor(() => expect(capped).toContain('/jobs?page=2&status=failed'), { timeout: 5000 })
  expect(capped.some((call) => call.includes('page=999999999'))).toBe(false)
})

test('counts in the new screens follow each language\'s plural forms', () => {
  expect(m.payments_uncredited({ count: 1 }, { locale: 'en' })).toBe('1 payment was taken but is not in a balance')
  expect(m.payments_uncredited({ count: 3 }, { locale: 'en' })).toMatch(/^3 payments were taken/)
  expect(m.payments_project_unpaid({ count: 1 }, { locale: 'en' })).toMatch(/^1 project payment .* stayed in the balance instead of paying its bill$/)
  expect(m.schedule_jobs_started({ count: 1 }, { locale: 'en' })).toBe('1 job started')
  expect(m.schedule_jobs_started({ count: 2 }, { locale: 'en' })).toBe('2 jobs started')
  expect(m.attention_failed_jobs({ count: 1 }, { locale: 'en' })).toBe('Failed background job')
  expect(m.payments_uncredited({ count: 1 }, { locale: 'hi' })).toContain('1 भुगतान लिया गया')
  expect(m.payments_uncredited({ count: 5 }, { locale: 'hi' })).toContain('5 भुगतान लिए गए')
  expect(m.schedule_jobs_started({ count: 1 }, { locale: 'hi' })).toBe('1 जॉब शुरू हुआ')
  // Arabic: one, two, a few (3–10), many (11–99) and the rest each read differently.
  const ar = [1, 2, 3, 11, 100].map((count) => m.schedule_jobs_started({ count }, { locale: 'ar' }))
  expect(ar).toEqual(['بدأت مهمة واحدة', 'بدأت مهمتان', 'بدأت 3 مهام', 'بدأت 11 مهمة', 'بدأت 100 مهمة'])
  expect(m.payments_uncredited({ count: 2 }, { locale: 'ar' })).toMatch(/^دفعتان /)
  expect(m.payments_project_unpaid({ count: 4 }, { locale: 'ar' })).toMatch(/^4 دفعات مشاريع /)
  expect(m.attention_failed_jobs({ count: 2 }, { locale: 'ar' })).toBe('مهمتان خلفيتان فاشلتان')
  expect(m.quote_opened_times({ count: 1, date: 'x' }, { locale: 'en' })).toBe('1 time, last x')
  expect(m.quote_opened_times({ count: 2, date: 'x' }, { locale: 'en' })).toBe('2 times, last x')
  expect(m.service_due_after({ days: 1 }, { locale: 'en' })).toBe('Due 1 day after')
  expect(m.service_due_after({ days: 15 }, { locale: 'ar' })).toBe('مستحقة بعد 15 يومًا')
  expect(m.clients_description({ count: 1 }, { locale: 'en' })).toBe('1 client.')
})

test('every kind of job the API runs has its own name', async () => {
  const kinds = ['activity.archive', 'activity.delete', 'activity.due', 'billing.autopay', 'billing.reminders', 'billing.services', 'birthdays', 'jobs.cleanup', 'mail.account_code', 'mail.account_reset', 'mail.account_verify', 'mail.bank_transfer', 'mail.birthday', 'mail.contact_message', 'mail.new_country', 'mail.organization_invitation', 'mail.payment_reminder', 'mail.project_notice', 'mail.quotation', 'mail.quotation_accepted', 'mail.quotation_code', 'mail.staff_code_locked', 'mail.staff_link', 'mail.store_order', 'sms.phone_code']
  const items = kinds.map((kind, index) => ({ ...failed, pid: `${failed.pid.slice(0, -2)}${10 + index}`, kind }))
  serve('owner', { 'GET /jobs/summary': { body: summary }, 'GET /jobs': { body: { items, total: items.length, page: 1, pageSize: 25 } } })
  open('/operations')
  expect((await screen.findAllByText(m.job_kind_mail_store_order())).length).toBeGreaterThan(0)
  expect(screen.queryByText(m.job_kind_other())).toBeNull()
})

test('a page the API refuses goes back to the first', async () => {
  const asked = serve('owner', {
    'GET /jobs/summary': { body: summary },
    'GET /jobs': (query) => (query.get('page') === '7' ? { status: 400, body: { error: 'invalid_request' } } : { body: { items: [failed], total: 1, page: 1, pageSize: 25 } }),
  })
  open('/operations?page=7')
  await waitFor(() => expect(asked).toContain('/jobs?page=1&status=failed'))
})
