import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import { useState } from 'react'
import { expect, test } from 'vitest'
import { DateField } from '../components/DateField'
import type { Payment, Project } from '../data'
import type { ClientBalance } from '../data/balance'
import { formatDueDate, formatMoney, formatPeriod } from '../format'
import { m } from '../paraglide/messages'
import { open, prepare, serve } from './server'

prepare()

const projectPid = '4d1c2b3a-0000-4000-8000-0000000000a1'
const clientPid = '4d1c2b3a-0000-4000-8000-0000000000c1'
const instalment = '4d1c2b3a-0000-4000-8000-0000000000b1'
const wrong = '4d1c2b3a-0000-4000-8000-0000000000d1'
const reversal = '4d1c2b3a-0000-4000-8000-0000000000d2'
const good = '4d1c2b3a-0000-4000-8000-0000000000d3'
const path = `/projects/${projectPid}`

const payment = (changes: Partial<Payment>): Payment => ({ pid: good, number: 'PAY-10', receipt: 'RCT-00002', date: '2026-11-26', amount: 1_000_000, tax: 180_000, taxRate: 1800, method: 'cash', by: 'Asha Rao', ...changes })

const project = (changes: Partial<Project> = {}): Project => ({
  pid: projectPid,
  name: 'Shop website',
  billingDay: '2026-12-22',
  client: { pid: clientPid, name: 'Meera Traders', email: 'accounts@example.com', customer: true },
  currency: 'INR',
  status: 'ongoing',
  description: '',
  createdAt: '2026-11-01T06:00:00Z',
  createdBy: 'Asha Rao',
  agreedAmount: 3_000_000,
  taxRate: 1800,
  changes: [],
  instalments: [{ pid: instalment, title: 'Design', amount: 2_000_000, due: '2026-11-20', overdue: false }],
  payments: [
    payment({ pid: wrong, number: 'PAY-7', receipt: 'RCT-00001', reversedBy: reversal }),
    payment({ pid: reversal, number: 'PAY-9', receipt: undefined, amount: -1_000_000, tax: -180_000, reverses: wrong, reason: 'Wrong project' }),
    payment({}),
  ],
  applications: [{ paymentPid: good, instalmentPid: instalment, amount: 1_000_000 }],
  messages: [],
  ...changes,
})

const actions = (number: string) => m.row_actions({ name: number })

test('a reversal and its payment name each other by receipt or payment number, never by pid', async () => {
  serve('owner', { [`GET ${path}`]: { body: project() } })
  open(path)
  expect((await screen.findAllByText(m.payment_reversal_of({ number: 'RCT-00001' }))).length).toBeGreaterThan(0)
  expect(screen.getAllByText(m.payment_reversed_by({ number: 'PAY-9' })).length).toBeGreaterThan(0)
  expect(window.document.body.textContent).not.toMatch(/4d1c2b3a-0000/)
})

test('an Owner reverses a payment; a wrong code keeps the same key, and success reloads', async () => {
  let tries = 0
  const sent = serve('owner', {
    [`GET ${path}`]: { body: project() },
    [`POST ${path}/payments/${good}/reversal`]: () => (++tries === 1 ? { status: 400, body: { error: 'invalid_code' } } : { body: {} }),
  })
  const user = open(path)
  // Table and phone card both offer it, but only on the payment that can be reversed.
  expect(await screen.findAllByRole('button', { name: actions('RCT-00002') })).toHaveLength(2)
  expect(screen.queryByRole('button', { name: actions('RCT-00001') })).toBeNull()
  expect(screen.queryByRole('button', { name: actions('PAY-9') })).toBeNull()

  await user.click(screen.getAllByRole('button', { name: actions('RCT-00002') })[0]!)
  await user.click(await screen.findByRole('menuitem', { name: m.payment_reverse() }))
  const dialog = within(await screen.findByRole('dialog'))
  expect(dialog.getByText(m.payment_reverse_description())).toBeTruthy()
  const submit = dialog.getByRole('button', { name: m.payment_reverse_submit() })
  await user.type(dialog.getByLabelText(m.reason_label()), '  a ')
  await user.type(dialog.getAllByRole('textbox')[1]!, '123456')
  await user.click(submit)
  // Two characters and spaces are no reason: the server takes 3 to 500.
  expect(await dialog.findByText(m.reason_required())).toBeTruthy()
  expect(sent('POST', `${path}/payments/${good}/reversal`)).toHaveLength(0)
  await user.type(dialog.getByLabelText(m.reason_label()), 'wrong project')
  await user.click(submit)
  expect(await dialog.findByText(m.error_invalid_code())).toBeTruthy()
  const reads = sent('GET', path).length
  await user.click(submit)
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())

  const [first, second] = sent('POST', `${path}/payments/${good}/reversal`)
  expect(first!.key).toMatch(/^[0-9a-f-]{36}$/)
  expect(second!.key).toBe(first!.key)
  expect(second!.body).toEqual({ reason: 'a wrong project', code: '123456' })
  await waitFor(() => expect(sent('GET', path).length).toBeGreaterThan(reads))
})

test('a payment someone else reversed meanwhile reloads the page and says so in the dialog', async () => {
  const sent = serve('owner', {
    [`GET ${path}`]: { body: project() },
    [`POST ${path}/payments/${good}/reversal`]: { status: 409, body: { error: 'already_reversed' } },
  })
  const user = open(path)
  await user.click((await screen.findAllByRole('button', { name: actions('RCT-00002') }))[0]!)
  await user.click(await screen.findByRole('menuitem', { name: m.payment_reverse() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.type(dialog.getByLabelText(m.reason_label()), 'Wrong project')
  await user.type(dialog.getAllByRole('textbox')[1]!, '123456')
  await user.click(dialog.getByRole('button', { name: m.payment_reverse_submit() }))
  await waitFor(() => expect(sent('GET', path)).toHaveLength(2))
  expect(await dialog.findByText(m.error_already_reversed())).toBeTruthy()
})

test('Finance sees that an Owner can reverse, without the action itself', async () => {
  serve('finance', { [`GET ${path}`]: { body: project() } })
  open(path)
  expect((await screen.findAllByText(m.payments_locked())).length).toBeGreaterThan(0)
  expect(screen.queryByRole('button', { name: actions('RCT-00002') })).toBeNull()
})

test("a payment starts on the company's billing day, and another currency leaves out the project's own", async () => {
  serve('finance', { [`GET ${path}`]: { body: project({ billingDay: '2026-03-05' }) } })
  const user = open(path)
  await user.click(await screen.findByRole('button', { name: m.payment_record() }))
  const dialog = within(await screen.findByRole('dialog'))
  expect(dialog.getByRole('button', { name: formatDueDate('2026-03-05') })).toBeTruthy()
  await user.click(dialog.getByRole('checkbox', { name: m.payment_other_currency() }))
  const currency = dialog.getByRole('combobox', { name: m.payment_charged_currency() })
  await user.click(currency)
  await user.clear(currency)
  const codes = (await screen.findAllByRole('option')).map((option) => option.textContent!.slice(0, 3))
  // The ten the server takes, less rupees.
  expect(codes.sort()).toEqual(['AED', 'AUD', 'CAD', 'EUR', 'GBP', 'JPY', 'SAR', 'SGD', 'USD'])
})

test("a store order's bill is named after the order and its amount and instalments stay fixed", async () => {
  serve('owner', { [`GET ${path}`]: { body: project({ name: 'Store order SO-00001', storeOrder: 'SO-00001' }) } })
  const user = open(path)
  expect(await screen.findByRole('heading', { level: 1, name: m.store_order_number({ number: 'SO-00001' }) })).toBeTruthy()
  expect(screen.getByText(m.error_store_order_bill())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.instalment_add() })).toBeNull()
  await user.click(screen.getAllByRole('button', { name: actions('Design') })[0]!)
  expect(await screen.findByRole('menuitem', { name: m.payment_record() })).toBeTruthy()
  for (const name of [m.instalment_edit(), m.instalment_split(), m.instalment_remove()]) expect(screen.queryByRole('menuitem', { name })).toBeNull()
  await user.keyboard('{Escape}')
  await user.click(screen.getByRole('tab', { name: m.tab_amount_changes() }))
  expect(await screen.findByText(m.error_store_order_bill())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.amount_change() })).toBeNull()
})

test('an amount change made for a monthly bill reads as that bill', async () => {
  const changes = [{ pid: 'x1', at: '2026-12-05T00:00:00Z', by: '', delta: 1_000_000, reason: 'Monthly bill 2027-01', billPeriod: '2027-01' }]
  serve('finance', { [`GET ${path}`]: { body: project({ changes }) } })
  open(`${path}?tab=changes`)
  expect((await screen.findAllByText(m.bill_for_month({ month: formatPeriod('2027-01') }))).length).toBeGreaterThan(0)
  expect(screen.queryByText('Monthly bill 2027-01')).toBeNull()
})

test('balance entries name store orders and monthly bills in words', async () => {
  const entry = { currency: 'INR', amount: -118_000, after: 0, at: '2026-12-20T06:00:00Z' }
  const balance: ClientBalance = {
    client: project().client,
    balances: [{ currency: 'INR', amount: 0 }],
    autoPay: { hosting: false, projects: true },
    entries: [
      { ...entry, pid: 'e1', kind: 'project', subject: 'Store order SO-00001', storeOrder: 'SO-00001' },
      { ...entry, pid: 'e2', kind: 'project', subject: 'Monthly SEO 2026-12', billPeriod: '2026-12' },
      { ...entry, pid: 'e3', kind: 'deposit' },
    ],
  }
  serve('finance', { [`GET /balances/${clientPid}`]: { body: balance } })
  open(`/billing/balances/${clientPid}`)
  expect((await screen.findAllByText(m.balance_kind_project({ subject: m.store_order_number({ number: 'SO-00001' }) }))).length).toBeGreaterThan(0)
  expect(screen.getAllByText(m.balance_kind_project({ subject: 'Monthly SEO December 2026' })).length).toBeGreaterThan(0)
  // No dangling separator without a reference.
  expect(screen.getAllByText(m.balance_kind_deposit()).length).toBeGreaterThan(0)
})

test('billing history is found by receipt number, and approvals hold no sample hosting transfers', async () => {
  const bank = { on: false, instructions: '', holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '' }
  const item = { projectPid, project: 'Shop website', client: 'Meera Traders', currency: 'INR' }
  serve('finance', {
    'GET /billing': { body: { due: [], transfers: [], history: [{ ...item, payment: payment({}) }, { ...item, payment: payment({ pid: wrong, number: 'PAY-7', receipt: 'RCT-00001', amount: 500_000, tax: 0 }) }], bankTransfer: bank } },
    'GET /bank-transfers/deposits': { body: [] },
    'GET /exchange-rates/holds': { body: [] },
  })
  const user = open('/billing?tab=history')
  await user.type(await screen.findByPlaceholderText(m.billing_history_search()), 'rct-00001')
  await waitFor(() => expect(screen.queryAllByText('RCT-00002')).toHaveLength(0))
  expect(screen.getAllByText('RCT-00001')).toHaveLength(2)
  expect(screen.getAllByText(formatMoney(500_000, 'INR')).length).toBeGreaterThan(0)
  await user.click(screen.getByRole('tab', { name: m.billing_approvals() }))
  expect(await screen.findByText(m.transfers_empty())).toBeTruthy()
  expect(screen.queryByText(m.sample_data())).toBeNull()
})

test('reversing says where the money stays: an online payment, a bank transfer, or one staff recorded', async () => {
  const cases: [Partial<Payment>, string][] = [
    [{ method: 'razorpay', by: '' }, m.payment_reverse_description_online()],
    [{ method: 'bank_transfer' }, m.payment_reverse_description_transfer()],
    // Written down by staff: nothing went through the balance.
    [{ method: 'razorpay' }, m.payment_reverse_description()],
  ]
  for (const [changes, text] of cases) {
    serve('owner', { [`GET ${path}`]: { body: project({ payments: [payment(changes)] }) } })
    const user = open(path)
    await user.click((await screen.findAllByRole('button', { name: actions('RCT-00002') }))[0]!)
    await user.click(await screen.findByRole('menuitem', { name: m.payment_reverse() }))
    expect(await screen.findByText(text)).toBeTruthy()
    cleanup()
  }
})

test('the bill of a closed store order cannot be reopened, one still open can', async () => {
  const closed = project({ storeOrder: 'SO-00001', status: 'completed', payments: [], applications: [], pending: 0 })
  serve('owner', { [`GET ${path}`]: { body: closed } })
  open(path)
  const reopen = await screen.findByRole<HTMLButtonElement>('button', { name: m.project_reopen() })
  expect(reopen.disabled).toBe(true)
  expect(reopen.parentElement!.title).toBe(m.error_store_order_bill())
  cleanup()
  serve('owner', { [`GET ${path}`]: { body: { ...closed, pending: 3_000_000 } } })
  open(path)
  expect((await screen.findByRole<HTMLButtonElement>('button', { name: m.project_reopen() })).disabled).toBe(false)
})

test('a change nobody on staff made is by the system, and a store order of a deleted client says so', async () => {
  const changes = [{ pid: 'x1', at: '2026-12-05T00:00:00Z', by: '', delta: 1_000_000, reason: 'Monthly bill 2027-01', billPeriod: '2027-01' }]
  serve('finance', { [`GET ${path}`]: { body: project({ changes }) } })
  open(`${path}?tab=changes`)
  expect((await screen.findAllByText(m.by_system())).length).toBeGreaterThan(0)
  cleanup()
  serve('finance', { [`GET ${path}`]: { body: project({ createdBy: '', storeOrder: 'SO-00001' }) } })
  open(`${path}?tab=changes`)
  expect((await screen.findAllByText(m.deleted_account())).length).toBeGreaterThan(0)
})

test('choosing the selected day again keeps a required date and empties an optional one', async () => {
  serve('finance', { [`GET ${path}`]: { body: project({ billingDay: '2026-03-05' }) } })
  const user = open(path)
  await user.click(await screen.findByRole('button', { name: m.payment_record() }))
  const date = () => screen.getByRole('button', { name: formatDueDate('2026-03-05') })
  await user.click(date())
  await user.click(within(await screen.findByRole('grid')).getByRole('button', { name: /March 5/ }))
  await waitFor(() => expect(screen.queryByRole('grid')).toBeNull())
  expect(date()).toBeTruthy()
  cleanup()

  function Optional() {
    const [value, setValue] = useState<string | undefined>('2026-03-05')
    return <DateField label="Due" value={value} onValueChange={setValue} />
  }
  render(<Optional />)
  await user.click(date())
  await user.click(within(await screen.findByRole('grid')).getByRole('button', { name: /March 5/ }))
  expect(await screen.findByRole('button', { name: m.pick_date() })).toBeTruthy()
})
