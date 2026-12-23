import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Session, Staff, StaffRole } from '../data'
import type { Service } from '../data/services'
import { formatDueDate, formatMoney } from '../format'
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

const service: Service = {
  pid: '5e0c2b3a-0000-4000-8000-0000000000a1',
  name: 'Monthly SEO',
  client: { pid: '5e0c2b3a-0000-4000-8000-0000000000c1', name: 'Meher Works', email: 'meher@example.org', customer: true },
  currency: 'INR',
  monthlyAmount: 1_000_000,
  taxRateBp: 1800,
  billingDay: 5,
  dueDays: 7,
  startsOn: '2026-11-05',
  nextBillOn: '2027-01-05',
  status: 'active',
  projectPid: '5e0c2b3a-0000-4000-8000-0000000000b1',
  owed: 1_180_000,
  openBills: 1,
  createdAt: '2026-11-05T00:00:00.000Z',
  by: 'Asha Rao',
  bills: [
    { pid: '5e0c2b3a-0000-4000-8000-0000000000d2', period: '2026-12-01', billOn: '2026-12-05', dueOn: '2026-12-12', amount: 1_000_000, gross: 1_180_000, paid: 0, status: 'open', instalmentPid: '5e0c2b3a-0000-4000-8000-0000000000e2' },
    { pid: '5e0c2b3a-0000-4000-8000-0000000000d1', period: '2026-11-01', billOn: '2026-11-05', dueOn: '2026-11-12', amount: 1_000_000, gross: 1_180_000, paid: 1_000_000, status: 'paid', instalmentPid: '5e0c2b3a-0000-4000-8000-0000000000e1' },
  ],
}

type Call = { method: string; path: string; search: string; body?: unknown }
type Reply = { status?: number; body?: unknown }

function serve(role: StaffRole, routes: Record<string, Reply | ((call: Call) => Reply)>) {
  const calls: Call[] = []
  const session: Session = { step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const [path, search = ''] = url.replace('/api/v1/admin', '').split('?')
    const call = { method: init?.method ?? 'GET', path: path!, search, body: init?.body && JSON.parse(init.body as string) }
    calls.push(call)
    const route = routes[`${call.method} ${path}`] ?? (path === '/auth/session' ? { body: session } : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? route(call) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return (method: string, path: string) => calls.filter((call) => call.method === method && call.path === path)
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

test('the list shows each service with what it owes and filters by status', async () => {
  const sent = serve('finance', { 'GET /services': { body: [service] } })
  open('/services?status=active')
  expect((await screen.findAllByText('Monthly SEO', {}, { timeout: 5000 })).length).toBeGreaterThan(0)
  expect(screen.getAllByText('Meher Works').length).toBeGreaterThan(0)
  expect(screen.getAllByText(formatMoney(1_180_000, 'INR')).length).toBeGreaterThan(0)
  expect(sent('GET', '/services')[0]!.search).toBe('status=active')
})

test('a service page lists its bills and pauses the service after a confirmation', async () => {
  let current = service
  const sent = serve('finance', {
    [`GET /services/${service.pid}`]: () => ({ body: current }),
    [`POST /services/${service.pid}/status`]: () => {
      current = { ...service, status: 'paused' }
      return { body: {} }
    },
  })
  const user = open(`/services/${service.pid}`)
  expect(await screen.findByRole('heading', { name: 'Monthly SEO' }, { timeout: 5000 })).toBeDefined()
  expect(screen.getAllByText(m.service_bill_open()).length).toBeGreaterThan(0)
  expect(screen.getAllByText(m.service_bill_paid()).length).toBeGreaterThan(0)
  expect(screen.getByRole('link', { name: m.service_open_project() }).getAttribute('href')).toBe(`/projects/${service.projectPid}`)
  // A billed service cannot be deleted, only ended.
  await user.click(screen.getByRole('button', { name: m.row_actions({ name: 'Monthly SEO' }) }))
  expect(await screen.findByRole('menuitem', { name: m.service_end() })).toBeDefined()
  expect(screen.queryByRole('menuitem', { name: m.service_delete() })).toBeNull()
  await user.keyboard('{Escape}')

  await user.click(screen.getByRole('button', { name: m.service_pause() }))
  const dialog = await screen.findByRole('dialog')
  await user.click(within(dialog).getByRole('button', { name: m.service_pause() }))
  await waitFor(() => expect(sent('POST', `/services/${service.pid}/status`)).toHaveLength(1))
  expect(sent('POST', `/services/${service.pid}/status`)[0]!.body).toEqual({ status: 'paused' })
  expect(await screen.findByRole('button', { name: m.service_resume() })).toBeDefined()
})

test('editing asks whether to change the open bill only when the amount changes', async () => {
  const sent = serve('finance', {
    [`GET /services/${service.pid}`]: { body: service },
    [`PATCH /services/${service.pid}`]: { body: {} },
  })
  const user = open(`/services/${service.pid}`)
  await screen.findByRole('heading', { name: 'Monthly SEO' }, { timeout: 5000 })
  await user.click(screen.getByRole('button', { name: m.service_edit() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).queryByText(m.service_apply_to_open())).toBeNull()
  const amount = within(dialog).getByRole('textbox', { name: m.service_monthly_before_tax() })
  await user.clear(amount)
  await user.type(amount, '12000')
  await user.tab()
  await user.click(await within(dialog).findByText(m.service_apply_to_open()))
  await user.click(within(dialog).getByRole('button', { name: m.save() }))
  await waitFor(() => expect(sent('PATCH', `/services/${service.pid}`)).toHaveLength(1))
  expect(sent('PATCH', `/services/${service.pid}`)[0]!.body).toEqual({ name: 'Monthly SEO', monthlyAmount: 1_200_000, billingDay: 5, applyToOpenBill: true })
})

test('support staff without billing cannot open services', async () => {
  serve('support', { 'GET /services': { body: [service] } })
  open('/services')
  expect(await screen.findByText(m.error_not_found(), {}, { timeout: 5000 })).toBeDefined()
})

test('an empty filter says nothing matches and can be cleared', async () => {
  const sent = serve('finance', { 'GET /services': (call) => ({ body: call.search ? [] : [service] }) })
  const user = open('/services?status=ended')
  expect(await screen.findByText(m.no_match())).toBeDefined()
  expect(screen.queryByText(m.services_empty())).toBeNull()
  await user.click(screen.getByRole('button', { name: m.clear_filters() }))
  expect((await screen.findAllByText('Monthly SEO')).length).toBeGreaterThan(0)
  expect(sent('GET', '/services').at(-1)!.search).toBe('')
})

test("a new service starts on the server's day, and a client list that failed to load can be tried again", async () => {
  let fail = true
  serve('finance', {
    'GET /services': { body: [] },
    'GET /clients': () => (fail ? { status: 500 } : { body: [service.client] }),
    'GET /quotations/defaults': { body: { taxRate: 1800, seller: { country: 'IN', state: 'TR' }, terms: '', companyName: 'Arknox', today: '2026-03-31' } },
  })
  const user = open('/services')
  await user.click((await screen.findAllByRole('button', { name: m.service_new() }))[0]!)
  const dialog = within(await screen.findByRole('dialog'))
  expect(await dialog.findByText(m.clients_load_failed())).toBeDefined()
  expect(await dialog.findByRole('button', { name: formatDueDate('2026-03-31') })).toBeDefined()
  // Billed on the start day, at most the 28th.
  expect((dialog.getByLabelText(m.service_billing_day()) as HTMLInputElement).value).toBe('28')
  fail = false
  await user.click(dialog.getByRole('button', { name: m.retry() }))
  await waitFor(() => expect(dialog.queryByText(m.clients_load_failed())).toBeNull())
})
