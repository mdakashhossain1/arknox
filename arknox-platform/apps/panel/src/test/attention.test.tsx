import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { moneyMovedEvent } from '../attention/source'
import type { AttentionItem } from '../attention/types'
import { formatMoney } from '../format'
import { hostingSource } from '../hosting/sample'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'
import { serve } from './billing'

const shop = '7c0f4a52-3c1e-4a8e-9a43-1f6f0f0a9b11'

const overdue: AttentionItem = {
  key: `instalment_overdue:${shop}:i1`,
  kind: 'instalment_overdue',
  severity: 'high',
  dismissible: false,
  projectPid: shop,
  projectName: 'Shop website',
  instalmentPid: 'i1',
  amount: 3_000_000,
  currency: 'INR',
  dueOn: '2026-12-05',
}
const due: AttentionItem = { ...overdue, key: 'payment_due:i2', kind: 'payment_due', severity: 'medium', dismissible: true, instalmentPid: 'i2', dueOn: '2026-12-26' }
const low: AttentionItem = {
  key: 'balance_low:INR',
  kind: 'balance_low',
  severity: 'medium',
  dismissible: true,
  currency: 'INR',
  available: 120_000,
  needed: 500_000,
  nextBillOn: '2027-01-01',
}
const ending: AttentionItem = { key: 'service_ending:s1', kind: 'service_ending', severity: 'low', dismissible: true, servicePid: 's1', name: 'Monthly SEO', endsOn: '2027-01-03' }

type Answers = NonNullable<Parameters<typeof serve>[1]>['answers']

function open(items: AttentionItem[] | number, role = 'owner', path = '/o/o1', answers: Answers = {}) {
  const served = serve(role, {
    answers: {
      'GET /auth/current/tour': { status: 200, body: { seenVersion: 1, steps: [] } },
      'GET /organizations/o1/attention': typeof items === 'number' ? { status: items, body: {} } : { status: 200, body: items },
      ...answers,
    },
  })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return { ...served, user }
}

const strip = () => screen.findByRole('region', { name: new RegExp(m.attention_title()) })
const asked = (calls: { method: string; path: string }[]) => calls.filter((call) => call.path === '/organizations/o1/attention')

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

test('Home shows the first two items in the server order and the rest behind Show more', async () => {
  const { user } = open([overdue, due, low])
  const region = within(await strip())
  const listed = region.getAllByRole('listitem')
  expect(listed).toHaveLength(2)
  expect(listed[0]!.textContent).toContain(m.attention_severity_high())
  expect(listed[0]!.textContent).toContain('Shop website')
  expect(listed[1]!.textContent).toContain('Shop website')
  expect(region.queryByText(new RegExp(m.attention_balance_low_action()))).toBeNull()

  const more = region.getByRole('button', { name: m.attention_more({ count: '1' }) })
  await user.click(more)
  expect(await region.findByRole('link', { name: m.attention_balance_low_action() })).toBeTruthy()
  expect(region.getByRole('button', { name: m.attention_less() })).toBeTruthy()
})

test('an overdue instalment cannot be dismissed and pays on the project page', async () => {
  open([overdue])
  const region = within(await strip())
  const pay = region.getByRole('link', { name: m.attention_instalment_overdue_action_named({ project: '\u2068Shop website\u2069', amount: formatMoney(3_000_000, 'INR') }) })
  expect(pay.getAttribute('href')).toBe(`/o/o1/projects/${shop}`)
  expect(region.queryByRole('button', { name: /Dismiss|खारिज/ })).toBeNull()
})

test('dismissing sends an empty body, so the server decides how long, and removes the item', async () => {
  const { user, calls } = open([overdue, low])
  const region = within(await strip())
  await user.click(region.getByRole('button', { name: new RegExp(`^${m.attention_dismiss_named({ item: '' })}`) }))
  await waitFor(() => expect(region.queryByRole('link', { name: m.attention_balance_low_action() })).toBeNull())
  const post = calls.find((call) => call.method === 'POST' && call.path.includes('/attention/'))
  expect(post?.path).toBe(`/organizations/o1/attention/${encodeURIComponent(low.key)}/dismiss`)
  expect(post?.body).toEqual({})
})

test('a failed dismissal keeps the item and says so beside it', async () => {
  const { user } = open([low], 'owner', '/o/o1', {
    [`POST /organizations/o1/attention/${encodeURIComponent(low.key)}/dismiss`]: { status: 500, body: {} },
  })
  const region = within(await strip())
  await user.click(region.getByRole('button', { name: new RegExp(`^${m.attention_dismiss_named({ item: '' })}`) }))
  expect(await region.findByText(m.attention_dismiss_failed())).toBeTruthy()
  expect(region.getByRole('link', { name: m.attention_balance_low_action() })).toBeTruthy()
})

test('a failed read leaves no strip and no error, and Home still works', async () => {
  open(500)
  expect(await screen.findByRole('heading', { name: /Asha$/ })).toBeTruthy()
  await new Promise((done) => setTimeout(done, 300))
  expect(screen.queryByRole('region', { name: new RegExp(m.attention_title()) })).toBeNull()
  expect(screen.queryByRole('alert')).toBeNull()
})

test('nothing to show leaves no strip', async () => {
  const { calls } = open([])
  expect(await screen.findByRole('heading', { name: /Asha$/ })).toBeTruthy()
  await waitFor(() => expect(asked(calls)).toHaveLength(1))
  await new Promise((done) => setTimeout(done, 100))
  expect(screen.queryByRole('region', { name: new RegExp(m.attention_title()) })).toBeNull()
})

test('a member gets no strip and the panel does not even ask', async () => {
  const { calls } = open([overdue], 'member')
  expect(await screen.findByRole('heading', { name: /Asha$/ })).toBeTruthy()
  await new Promise((done) => setTimeout(done, 300))
  expect(screen.queryByRole('region', { name: new RegExp(m.attention_title()) })).toBeNull()
  expect(asked(calls)).toHaveLength(0)
})

test('the list is read again when money moves and once more two seconds later', async () => {
  const { calls } = open([overdue])
  await strip()
  expect(asked(calls)).toHaveLength(1)
  window.dispatchEvent(new Event(moneyMovedEvent))
  await waitFor(() => expect(asked(calls)).toHaveLength(2))
  await waitFor(() => expect(asked(calls)).toHaveLength(3), { timeout: 3500 })
}, 10_000)

test('an overdue instalment also shows as one line on other pages, but not on payment pages', async () => {
  open([overdue, due], 'owner', '/o/o1/services')
  const line = await screen.findByRole('region', { name: m.attention_line_label() })
  expect(line.textContent).toContain('Shop website')
  expect(within(line).getAllByRole('link')).toHaveLength(1)
  expect(screen.queryByRole('region', { name: new RegExp(m.attention_title()) })).toBeNull()

  cleanup()
  open([overdue], 'owner', `/o/o1/projects/${shop}`)
  await screen.findByRole('heading', { name: /Shop website/ })
  await new Promise((done) => setTimeout(done, 300))
  expect(screen.queryByRole('region', { name: m.attention_line_label() })).toBeNull()

  cleanup()
  open([overdue], 'owner', '/o/o1/balance')
  await screen.findByRole('heading', { name: m.menu_balance() })
  await new Promise((done) => setTimeout(done, 300))
  expect(screen.queryByRole('region', { name: m.attention_line_label() })).toBeNull()
})

test('a kind the panel does not know yet is left out', async () => {
  open([{ key: 'support_ending:p', kind: 'support_ending', severity: 'low', dismissible: true }, ending])
  const region = within(await strip())
  expect(region.getAllByRole('listitem')).toHaveLength(1)
  expect(region.getByRole('link', { name: m.attention_service_ending_action() }).getAttribute('href')).toBe('/o/o1/services')
})

test('empty pages offer a way forward to owners and nothing to members', async () => {
  const contact = siteLink('contact')
  const empty = { 'GET /organizations/o1/projects': { status: 200, body: [] }, 'GET /organizations/o1/services': { status: 200, body: [] } }

  open([], 'owner', '/o/o1/projects', empty)
  const ask = await screen.findByRole('link', { name: m.projects_none_action() })
  expect(ask.getAttribute('href')).toBe(contact)
  expect(screen.getByRole('link', { name: m.empty_browse_store() }).getAttribute('href')).toBe('/o/o1/store')

  cleanup()
  open([], 'owner', '/o/o1/services', empty)
  expect((await screen.findByRole('link', { name: m.services_none_action() })).getAttribute('href')).toBe(contact)

  cleanup()
  vi.spyOn(hostingSource, 'sites').mockResolvedValue([])
  open([], 'owner', '/o/o1/hosting')
  expect(await screen.findByText(m.hosting_none())).toBeTruthy()
  expect((await screen.findByRole('link', { name: m.hosting_none_action() })).getAttribute('href')).toBe(contact)
})

test('an empty balance history offers Add money when money can be added', async () => {
  const wallet = {
    balances: [],
    autoPay: { hosting: false, projects: true },
    gateways: ['razorpay'],
    gatewayCurrencies: ['INR'],
    gatewayOffers: [{ gateway: 'razorpay', currencies: ['INR'], maxAmount: 50_000_000 }],
    international: false,
    deposits: [],
    billingDay: '2026-12-13',
    entries: [],
  }
  const { user } = open([], 'owner', '/o/o1/balance', { 'GET /organizations/o1/balance': { status: 200, body: wallet } })
  expect(await screen.findByText(m.balance_empty())).toBeTruthy()
  const buttons = screen.getAllByRole('button', { name: m.balance_empty_action() })
  await user.click(buttons.at(-1)!)
  expect(await screen.findByRole('dialog')).toBeTruthy()
})
