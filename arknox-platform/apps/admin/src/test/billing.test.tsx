import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Project, Session, Staff } from '../data'
import { ledger } from '../data/projectMath'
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

const projectPid = '4d1c2b3a-0000-4000-8000-0000000000a1'
const clientPid = '4d1c2b3a-0000-4000-8000-0000000000c1'
const design = '4d1c2b3a-0000-4000-8000-0000000000b1'
const build = '4d1c2b3a-0000-4000-8000-0000000000b2'

const project = (): Project => ({
  pid: projectPid,
  name: 'Shop website',
  client: { pid: clientPid, name: 'Meera Traders', email: 'accounts@example.com', customer: true },
  currency: 'INR',
  status: 'ongoing',
  description: '',
  createdAt: '2026-11-01T06:00:00Z',
  createdBy: 'Asha Rao',
  agreedAmount: 3_000_000,
  taxRate: 1800,
  changes: [],
  instalments: [
    { pid: design, title: 'Design', amount: 1_000_000, due: '2026-11-20', held: false, overdue: false },
    { pid: build, title: 'Build', amount: 2_000_000, due: '2027-03-01', held: true, overdue: false },
  ],
  payments: [
    { pid: 'p1', number: 'PAY-7', date: '2026-11-20', amount: 1_000_000, tax: 180_000, taxRate: 1800, method: 'upi', reference: 'UPI1', by: 'Asha Rao', reversedBy: 'PAY-9' },
    { pid: 'p2', number: 'PAY-9', date: '2026-11-25', amount: -1_000_000, tax: -180_000, taxRate: 1800, method: 'upi', by: 'Asha Rao', reverses: 'PAY-7', reason: 'Wrong project' },
    { pid: 'p3', number: 'PAY-10', date: '2026-11-26', amount: 1_000_000, tax: 180_000, taxRate: 1800, method: 'cash', by: 'Asha Rao' },
  ],
  applications: [
    { paymentPid: 'p1', instalmentPid: design, amount: 1_000_000 },
    { paymentPid: 'p2', instalmentPid: design, amount: -1_000_000 },
    { paymentPid: 'p3', instalmentPid: design, amount: 1_000_000 },
  ],
  messages: [{ pid: 'n1', at: '2026-11-25T06:00:00Z', channel: 'notification', kind: 'payment_reversed', to: 'accounts@example.com', status: 'delivered' }],
})

type Call = { method: string; path: string; query: string; key: string | null; body?: unknown }
type Reply = { status?: number; body?: unknown }

/** The staff API: routes match "METHOD /path" without the query; anything else is not_found. */
function serve(routes: Record<string, Reply | ((call: Call) => Reply)>) {
  const calls: Call[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const [path, query = ''] = url.replace('/api/v1/admin', '').split('?')
    const headers = new Headers(init?.headers)
    const call = {
      method: init?.method ?? 'GET',
      path,
      query,
      key: headers.get('Idempotency-Key'),
      body: init?.body && JSON.parse(init.body as string),
    }
    calls.push(call)
    const route = routes[`${call.method} ${path}`] ?? (path === '/auth/session' ? { body: ready() } : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? route(call) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return { calls, sent: (method: string, path: string) => calls.filter((call) => call.method === method && call.path === path) }
}

function open(path: string) {
  window.history.pushState(null, '', path)
  render(<App />)
  return userEvent.setup()
}

const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/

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

test('the project list asks the server for one page and shows no sample marker', async () => {
  const api = serve({
    'GET /projects': {
      body: {
        items: [{ pid: projectPid, name: 'Shop website', currency: 'INR', status: 'ongoing', client: 'Meera Traders', total: 3_000_000, paid: 1_000_000, pending: 2_000_000, overdue: 0, nextDue: '2027-03-01' }],
        total: 1,
        counts: { ongoing: 1, on_hold: 0, completed: 0 },
      },
    },
  })
  open('/projects')
  // The first render loads the lazy route chunks, which can take over a second on a busy machine.
  expect((await screen.findAllByText('Shop website', {}, { timeout: 5000 })).length).toBeGreaterThan(0)
  const [list] = api.sent('GET', '/projects')
  expect(Object.fromEntries(new URLSearchParams(list.query))).toMatchObject({ status: 'ongoing', page: '1', descending: 'false' })
  expect(screen.queryByText(m.sample_data())).toBeNull()
})

test('an instalment is overdue when the server says so, whatever the browser date', () => {
  const [design, build] = project().instalments
  const late = ledger({ ...project(), instalments: [design, { ...build, due: '2999-01-01', overdue: true }] })
  expect(late.lines.find((line) => line.pid === build.pid)?.state).toBe('overdue')
  expect(late.overdue).toBe(2_000_000)
  const onTime = ledger({ ...project(), instalments: [design, { ...build, due: '2020-01-01', overdue: false }] })
  expect(onTime.lines.find((line) => line.pid === build.pid)?.state).toBe('due')
  expect(onTime.overdue).toBe(0)
})

test('a held instalment can be released, and reminders stay hidden until email exists', async () => {
  const api = serve({ [`GET /projects/${projectPid}`]: { body: project() }, [`POST /projects/${projectPid}/instalments/${build}/release`]: { body: {} } })
  const user = open(`/projects/${projectPid}`)
  expect((await screen.findAllByText(m.instalment_held())).length).toBeGreaterThan(0)
  await user.click(screen.getAllByRole('button', { name: m.row_actions({ name: 'Build' }) })[0])
  expect(screen.queryByRole('menuitem', { name: m.instalment_remind() })).toBeNull()
  await user.click(await screen.findByRole('menuitem', { name: m.instalment_release() }))
  await waitFor(() => expect(api.sent('POST', `/projects/${projectPid}/instalments/${build}/release`)).toHaveLength(1))
})

test('a reversal and the payment it undoes point at each other', async () => {
  serve({ [`GET /projects/${projectPid}`]: { body: project() } })
  open(`/projects/${projectPid}`)
  expect((await screen.findAllByText(m.payment_reversal_of({ number: 'PAY-7' }))).length).toBeGreaterThan(0)
  expect(screen.getAllByText(m.payment_reversed_by({ number: 'PAY-9' })).length).toBeGreaterThan(0)
})

test('recording a bank transfer needs a reference and sends one key however often it is retried', async () => {
  let attempts = 0
  const api = serve({
    [`GET /projects/${projectPid}`]: { body: project() },
    [`POST /projects/${projectPid}/payments`]: () => (++attempts === 1 ? { status: 409, body: { error: 'reference_used' } } : { body: {} }),
  })
  const user = open(`/projects/${projectPid}`)
  await user.click(await screen.findByRole('button', { name: m.payment_record() }))
  const dialog = within(await screen.findByRole('dialog'))
  const submit = dialog.getByRole('button', { name: m.payment_record() }) as HTMLButtonElement
  expect(submit.disabled).toBe(true)
  expect(dialog.queryByLabelText(m.digit_of({ digit: '1' }))).toBeNull()

  await user.type(dialog.getByLabelText(m.payment_reference()), 'UTR-1')
  await user.click(submit)
  expect(await dialog.findByText(m.error_reference_used())).toBeTruthy()
  await user.click(submit)
  await waitFor(() => expect(api.sent('POST', `/projects/${projectPid}/payments`)).toHaveLength(2))

  const [first, second] = api.sent('POST', `/projects/${projectPid}/payments`)
  expect(first.key).toMatch(uuid)
  expect(second.key).toBe(first.key)
  expect(first.body).toMatchObject({ amount: 2_000_000, method: 'bank_transfer', reference: 'UTR-1', instalmentPid: build })
  expect(first.body).not.toHaveProperty('code')
})

test('a payment above what is owed asks for the code', async () => {
  serve({ [`GET /projects/${projectPid}`]: { body: project() } })
  const user = open(`/projects/${projectPid}`)
  await user.click(await screen.findByRole('button', { name: m.payment_record() }))
  const dialog = within(await screen.findByRole('dialog'))
  const amount = dialog.getByLabelText(m.amount_before_tax())
  await user.clear(amount)
  await user.type(amount, '25000')
  await user.tab()
  expect(await dialog.findByText(m.payment_code_hint({ amount: '₹5,900.00' }))).toBeTruthy()
  expect((dialog.getByRole('button', { name: m.payment_record() }) as HTMLButtonElement).disabled).toBe(true)
})

test('billing hides bank transfer settings and reminders', async () => {
  serve({
    'GET /billing': {
      body: {
        due: [{ projectPid, project: 'Shop website', client: 'Meera Traders', currency: 'INR', instalmentPid: build, title: 'Build', due: '2027-03-01', remaining: 2_000_000, overdue: false }],
        transfers: [],
        history: [],
        bankTransfer: { on: false, instructions: '', holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '' },
      },
    },
  })
  open('/billing')
  expect((await screen.findAllByText('Build')).length).toBeGreaterThan(0)
  expect(screen.queryByRole('tab', { name: m.billing_bank() })).toBeNull()
  expect(screen.queryByRole('button', { name: m.instalment_remind() })).toBeNull()
  expect(screen.queryByText(m.sample_data())).toBeNull()
})
