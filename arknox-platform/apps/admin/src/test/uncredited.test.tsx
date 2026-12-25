import { screen, waitFor, within } from '@testing-library/react'
import { expect, test } from 'vitest'
import type { UncreditedPayment } from '../data'
import { formatDate, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { open, prepare, serve, type Reply } from './server'

prepare()

const base: UncreditedPayment = {
  pid: '7c1c2b3a-0000-4000-8000-0000000000f1',
  client: { pid: '5d1c2b3a-0000-4000-8000-0000000000c1', name: 'Asha Studio', email: 'asha@studio.example', customer: true },
  amount: 500_000,
  currency: 'INR',
  why: 'order_paid',
  asked: 500_000,
  askedCurrency: 'INR',
  payment: 'pay_B2',
  paidBy: 'pay_A1',
  arrivedAt: '2026-12-24T04:35:00Z',
  refunded: 0,
  disputed: false,
  balance: 120_000,
  status: 'waiting',
}
const partRefunded: UncreditedPayment = {
  ...base,
  pid: '7c1c2b3a-0000-4000-8000-0000000000f2',
  why: 'amount_differs',
  amount: 400_000,
  payment: 'pay_C3',
  paidBy: undefined,
  refunded: 100_000,
  refundedAt: '2026-12-25T04:35:00Z',
  refund: 'rfnd_C3',
  disputed: true,
}

const overview = {
  due: [],
  transfers: [],
  history: [],
  bankTransfer: { on: false, instructions: '', holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '' },
}

const billing = (payments: () => UncreditedPayment[]): Record<string, Reply | (() => Reply)> => ({
  'GET /billing': { body: overview },
  'GET /bank-transfers/deposits': { body: [] },
  'GET /exchange-rates/holds': { body: [] },
  'GET /gateway-payments/reversals': { body: [] },
  'GET /gateway-payments/uncredited': () => ({ body: payments() }),
})

const section = async () => (await screen.findByText(m.uncredited_title(), {}, { timeout: 5000 })).closest('section') as HTMLElement

async function enterCode(user: ReturnType<typeof open>, dialog: HTMLElement) {
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
}

test('Finance sees why a payment was not credited and adds it to the balance with a code', async () => {
  let payments = [base]
  const path = `/gateway-payments/${base.pid}/credit`
  const sent = serve('finance', {
    ...billing(() => payments),
    [`POST ${path}`]: () => {
      payments = [{ ...base, status: 'credited', balance: undefined, credited: 500_000, decidedAt: '2026-12-24T06:00:00Z', decidedBy: 'Riya', note: 'By phone' }]
      return { body: {} }
    },
  })
  const user = open('/billing?tab=approvals')
  const area = await section()
  expect(within(area).getByText(m.uncredited_order_paid())).toBeDefined()
  expect(within(area).getByText('pay_A1')).toBeDefined()
  expect(within(area).getByRole('link', { name: 'Asha Studio' }).getAttribute('href')).toBe(`/clients/${base.client.pid}?tab=balance`)
  // The tab counts it, and it comes before the bank transfers.
  expect(within(screen.getByRole('tab', { name: new RegExp(m.billing_approvals()) })).getByText('1')).toBeDefined()
  expect(area.compareDocumentPosition(screen.getByText(m.transfers_hint())) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()

  await user.click(within(area).getByRole('button', { name: m.uncredited_add_action() }))
  const dialog = await screen.findByRole('dialog', { name: m.uncredited_add_title() })
  expect(within(dialog).getByText(formatMoney(120_000, 'INR'))).toBeDefined()
  expect(within(dialog).getByText(formatMoney(620_000, 'INR'))).toBeDefined()
  const submit = within(dialog).getByRole('button', { name: m.uncredited_add_title() }) as HTMLButtonElement
  expect(submit.disabled).toBe(true)
  await user.type(within(dialog).getByLabelText(m.uncredited_note()), ' By phone ')
  await enterCode(user, dialog)
  await user.click(submit)
  await waitFor(() => expect(sent('POST', path).map((call) => call.body)).toEqual([{ note: 'By phone', code: '123456' }]))
  expect(await screen.findByText(m.uncredited_decided())).toBeDefined()
  expect(screen.queryByText(m.uncredited_title())).toBeNull()
  expect(screen.getByText('Riya')).toBeDefined()
})

test('only what Razorpay has not refunded can be added, and a refund is marked by its id', async () => {
  const full: UncreditedPayment = { ...partRefunded, pid: '7c1c2b3a-0000-4000-8000-0000000000f3', refunded: 400_000, disputed: false }
  const path = `/gateway-payments/${full.pid}/refunded`
  let answer: Reply = { status: 400, body: { error: 'invalid_refund' } }
  const sent = serve('owner', { ...billing(() => [partRefunded, full]), [`POST ${path}`]: () => answer })
  const user = open('/billing?tab=approvals')
  const area = await section()
  expect(within(area).getByText(m.uncredited_refund_part({ amount: formatMoney(100_000, 'INR'), date: formatDate(partRefunded.refundedAt!) }))).toBeDefined()
  expect(within(area).getByText(m.uncredited_disputed())).toBeDefined()
  // Nothing is left of the second, so it can only be marked refunded.
  expect(within(area).getAllByRole('button', { name: m.uncredited_refunded_action() })).toHaveLength(2)
  await user.click(within(area).getByRole('button', { name: m.uncredited_add_action() }))
  const add = await screen.findByRole('dialog', { name: m.uncredited_add_title() })
  expect(within(add).getByText(m.uncredited_add_less({ refunded: formatMoney(100_000, 'INR') }))).toBeDefined()
  expect(within(add).getByText(formatMoney(420_000, 'INR'))).toBeDefined()
  await user.keyboard('{Escape}')

  await user.click(within(area).getAllByRole('button', { name: m.uncredited_refunded_action() })[1]!)
  const dialog = await screen.findByRole('dialog', { name: m.uncredited_refund_title() })
  const field = within(dialog).getByLabelText(m.uncredited_refund_id()) as HTMLInputElement
  expect(field.value).toBe('rfnd_C3')
  await enterCode(user, dialog)
  await user.click(within(dialog).getByRole('button', { name: m.uncredited_refund_submit() }))
  expect(await within(dialog).findByText(m.error_invalid_refund())).toBeDefined()
  answer = { body: {} }
  await user.click(within(dialog).getByRole('button', { name: m.uncredited_refund_submit() }))
  await waitFor(() => expect(sent('POST', path).at(-1)!.body).toEqual({ refund: 'rfnd_C3', code: '123456' }))
  expect(await screen.findByText(m.uncredited_refund_done())).toBeDefined()
})

test('a payment decided by someone else says so and loads the list again', async () => {
  const path = `/gateway-payments/${base.pid}/credit`
  const sent = serve('owner', { ...billing(() => [base]), [`POST ${path}`]: { status: 409, body: { error: 'already_decided' } } })
  const user = open('/billing?tab=approvals')
  await user.click(within(await section()).getByRole('button', { name: m.uncredited_add_action() }))
  const dialog = await screen.findByRole('dialog')
  await enterCode(user, dialog)
  await user.click(within(dialog).getByRole('button', { name: m.uncredited_add_title() }))
  expect(await within(dialog).findByText(m.error_already_decided())).toBeDefined()
  await waitFor(() => expect(sent('GET', '/gateway-payments/uncredited').length).toBeGreaterThan(1))
})

test('with nothing to decide the section is hidden, and a failure offers to load it again', async () => {
  let fail = true
  serve('owner', { ...billing(() => []), 'GET /gateway-payments/uncredited': () => (fail ? { status: 500, body: {} } : { body: [] }) })
  const user = open('/billing?tab=approvals')
  const retry = await screen.findByRole('button', { name: m.retry() }, { timeout: 5000 })
  fail = false
  await user.click(retry)
  await waitFor(() => expect(screen.queryByRole('button', { name: m.retry() })).toBeNull())
  expect(screen.queryByText(m.uncredited_title())).toBeNull()
  expect(screen.getByText(m.transfers_empty())).toBeDefined()
})

test('Home counts them for those who may see billing', async () => {
  const home = {
    totals: { users: 1, organizations: 1, activeKeys: 0 },
    lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
    signUps: [],
    attention: { failedSignIns: 0, unverified: 0, suspended: 0, uncredited: 2 },
    recent: [],
  }
  serve('finance', { 'GET /overview': { body: home } })
  open('/')
  const line = (await screen.findByText(m.attention_uncredited({ count: 2 }), {}, { timeout: 5000 })).closest('a') as HTMLElement
  expect(line.getAttribute('href')).toBe('/billing?tab=approvals')
  expect(within(line).getByText('2')).toBeDefined()
})

test('a payment refunded in part cannot be marked as refunded', async () => {
  serve('finance', billing(() => [partRefunded]))
  const user = open('/billing?tab=approvals')
  await user.click(within(await section()).getByRole('button', { name: m.uncredited_refunded_action() }))
  const dialog = await screen.findByRole('dialog', { name: m.uncredited_refund_title() })
  expect(within(dialog).getByText(m.uncredited_refund_unfinished({ refunded: formatMoney(100_000, 'INR'), amount: formatMoney(400_000, 'INR') }))).toBeDefined()
  expect((within(dialog).getByLabelText(m.uncredited_refund_id()) as HTMLInputElement).value).toBe('')
  await user.type(within(dialog).getByLabelText(m.uncredited_refund_id()), 'rfnd_C3')
  await enterCode(user, dialog)
  expect((within(dialog).getByRole('button', { name: m.uncredited_refund_submit() }) as HTMLButtonElement).disabled).toBe(true)
})
