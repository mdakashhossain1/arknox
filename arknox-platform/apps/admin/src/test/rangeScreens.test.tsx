import { screen, waitFor, within } from '@testing-library/react'
import { expect, test } from 'vitest'
import type { Overview } from '../data'
import { forgetClock } from '../range/useScreenRange'
import { m } from '../paraglide/messages'
import { open, prepare, serve, type Reply } from './server'

prepare()

const range = { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' as const }

const overview = (signUps: number): Overview => ({
  totals: { users: 120, organizations: 80, activeKeys: 30 },
  lastDay: { signUps: 2, keysCreated: 1, keysRevoked: 0 },
  range,
  rangeTotals: { signUps, keysCreated: 7, keysRevoked: 2 },
  signUps: signUps ? [{ date: '2026-12-01', count: signUps }] : [],
  attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
  recent: [],
})

const platform = (month: number): Reply => ({ body: { time_zone: 'UTC', fiscal_year_start_month: month, maintenance: { on: false } } })

const picker = () => screen.findByRole('button', { name: /^Range:/ })

async function choose(user: ReturnType<typeof open>, name: string) {
  await user.click(await picker())
  await user.click(await screen.findByRole('radio', { name }))
}

test('home shows the server numbers for the range, not figures worked out in the browser', async () => {
  forgetClock()
  const calls = serve('owner', { 'GET /overview': { body: overview(40) }, 'GET /api/v1/platform': platform(1) })
  open('/')
  expect(await screen.findByText(m.stat_keys_created())).toBeTruthy()
  const tile = screen.getByText(m.stat_sign_ups(), { selector: 'dt' }).closest('div')!
  expect(within(tile).getByText('40')).toBeTruthy()
  expect(within(tile).getByText(m.stat_sign_ups_note({ count: '2' }))).toBeTruthy()
  expect(calls('GET', '/overview')[0]!.query).toBe('range=this_year')
})

test('a changed preset asks the server again and goes into the address', async () => {
  forgetClock()
  const calls = serve('owner', { 'GET /overview': { body: overview(40) }, 'GET /api/v1/platform': platform(1) })
  const user = open('/')
  await choose(user, m.range_last_year())
  await waitFor(() => expect(calls('GET', '/overview').map((call) => call.query)).toContain('range=last_year'))
  expect(window.location.search).toBe('?range=last_year')
})

test('a custom range is sent as its two days', async () => {
  forgetClock()
  const calls = serve('owner', { 'GET /overview': { body: overview(40) }, 'GET /api/v1/platform': platform(1) })
  open('/?from=2026-03-01&to=2026-03-31')
  await waitFor(() => expect(calls('GET', '/overview')[0]?.query).toBe('from=2026-03-01&to=2026-03-31'))
})

test('a financial year starting in April names the presets so and starts in April', async () => {
  forgetClock()
  serve('owner', { 'GET /overview': { body: overview(40) }, 'GET /api/v1/platform': platform(4) })
  open('/')
  const button = await picker()
  await waitFor(() => expect(button.getAttribute('aria-label')).toContain(m.range_this_financial_year()))
  expect(button.getAttribute('aria-label')).toMatch(/Apr/)
})

test('a range with no sign-ups says which days were searched and offers the wider ones', async () => {
  forgetClock()
  const calls = serve('owner', { 'GET /overview': { body: overview(0) }, 'GET /api/v1/platform': platform(1) })
  const user = open('/')
  expect(await screen.findByText(m.chart_empty())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.range_show_last_year() }))
  await waitFor(() => expect(calls('GET', '/overview').map((call) => call.query)).toContain('range=last_year'))
})

test('the audit log follows the range of its address and keeps it across tabs', async () => {
  forgetClock()
  const calls = serve('owner', {
    'GET /audit': { body: { items: [] } },
    'GET /staff': { body: [] },
    'GET /activity/months': { body: { items: [] } },
    'GET /activity': { body: { items: [] } },
    'GET /jobs/summary': { body: { counts: {}, runs: [], noDailyRun26h: false, kinds: [] } },
    'GET /api/v1/platform': platform(1),
  })
  const user = open('/audit?range=last_6_months')
  await waitFor(() => expect(calls('GET', '/audit')[0]?.query).toBe('range=last_6_months'))
  expect(await screen.findByText(m.audit_empty_range())).toBeTruthy()
  await user.click(screen.getByRole('tab', { name: new RegExp(m.audit_tab_activity()) }))
  await waitFor(() => expect(window.location.pathname).toBe('/audit/activity'))
  expect(window.location.search).toBe('?range=last_6_months')
  await waitFor(() => expect(calls('GET', '/activity').at(-1)?.query).toBe('range=last_6_months'))
})

test('the Owner sets the first month of the financial year with the authenticator code', async () => {
  forgetClock()
  const calls = serve('owner', {
    'GET /settings/platform': {
      body: {
        maintenance: { on: false, texts: { en: { title: 'Back soon', message: 'Soon.' } } },
        links: [],
        botCheck: { required: false, staffRequired: false, siteKey: '', secretKey: { set: false }, configured: false },
        google: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
        github: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
        claude: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
        chatgpt: { on: false, clientId: '', clientSecret: { set: false }, configured: false, redirectUri: '' },
        billing: { fiscalYearStartMonth: 1, timeZone: 'Asia/Kolkata' },
      },
    },
    'PUT /settings/fiscal-year': { body: {} },
  })
  const user = open('/settings')
  const card = (await screen.findByRole('heading', { name: m.fiscal_title() })).closest('section')!
  await user.click(within(card).getByRole('combobox'))
  await user.click(await screen.findByRole('option', { name: new Intl.DateTimeFormat('en', { month: 'long', timeZone: 'UTC' }).format(Date.UTC(2000, 3, 1)) }))
  await user.click(within(card).getByRole('button', { name: m.save() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(dialog.getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
  await user.click(dialog.getByRole('button', { name: m.save() }))
  await waitFor(() => expect(calls('PUT', '/settings/fiscal-year')).toHaveLength(1))
  expect(calls('PUT', '/settings/fiscal-year')[0]!.body).toEqual({ month: 4, code: '123456' })
})

const bank = { on: false, instructions: '', holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '' }

test('billing history asks the server for the range and says so when nothing was paid in it', async () => {
  forgetClock()
  const calls = serve('finance', {
    'GET /billing': { body: { due: [], transfers: [], history: [], bankTransfer: bank } },
    'GET /bank-transfers/deposits': { body: [] },
    'GET /exchange-rates/holds': { body: [] },
    'GET /gateway-payments/uncredited': { body: [] },
    'GET /gateway-payments/reversals': { body: [] },
    'GET /api/v1/platform': platform(1),
  })
  const user = open('/billing?tab=history&range=last_3_months')
  await waitFor(() => expect(calls('GET', '/billing')[0]?.query).toBe('range=last_3_months'))
  expect(await screen.findByText(m.payments_empty_range())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.range_show_all_time() }))
  await waitFor(() => expect(calls('GET', '/billing').map((call) => call.query)).toContain('range=all_time'))
  expect(await screen.findByText(m.payments_empty())).toBeTruthy()
})

test('a client balance shows opening, money in, money out and closing for the range', async () => {
  forgetClock()
  const client = { pid: 'c1', name: 'Asha Studio', email: 'asha@example.org', customer: true }
  const calls = serve('finance', {
    'GET /balances/c1': {
      body: {
        client,
        balances: [{ currency: 'INR', amount: 1_010_000 }],
        range: { from: null, to: '2026-12-25', zone: 'UTC', preset: 'all_time', dateField: 'created_at' },
        summary: [{ currency: 'INR', opening: 0, moneyIn: 7_500_000, out: 6_490_000, closing: 1_010_000 }],
        autoPay: { hosting: false, projects: true },
        entries: [],
      },
    },
    'GET /api/v1/platform': platform(1),
  })
  open('/billing/balances/c1')
  expect(await screen.findByText(m.balance_closing())).toBeTruthy()
  expect(screen.getByText(m.balance_money_out())).toBeTruthy()
  expect(calls('GET', '/balances/c1')[0]!.query).toBe('range=all_time')
})
