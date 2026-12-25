import { screen, waitFor, within } from '@testing-library/react'
import { expect, test } from 'vitest'
import type { GatewayReversal, TakeBackPreview } from '../data'
import { formatDate, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { open, prepare, serve, type Reply } from './server'

prepare()

const refund: GatewayReversal = {
  pid: '7c1c2b3a-0000-4000-8000-0000000000e1',
  client: { pid: '5d1c2b3a-0000-4000-8000-0000000000c1', name: 'Asha Studio', email: 'asha@studio.example', customer: true },
  kind: 'refund',
  amount: 500_000,
  currency: 'INR',
  reference: 'rfnd_K7',
  reportedAt: '2026-12-24T04:35:00Z',
  payment: 'pay_A1',
  added: 600_000,
  addedAt: '2026-12-20T04:35:00Z',
  status: 'waiting',
}
const dispute: GatewayReversal = { ...refund, pid: '7c1c2b3a-0000-4000-8000-0000000000e2', kind: 'dispute', reference: 'disp_C3', payment: 'pay_C3', amount: 300_000, status: 'open' }

const bill: TakeBackPreview['bills'][number] = {
  pid: '7c1c2b3a-0000-4000-8000-0000000000b1',
  at: '2026-12-22T04:35:00Z',
  kind: 'project',
  currency: 'INR',
  amount: -450_000,
  after: 120_000,
  subject: 'Website: part 2',
  owed: true,
}
const withBill: TakeBackPreview = { take: 500_000, balance: 120_000, after: 70_000, bills: [bill] }
const enough: TakeBackPreview = { take: 500_000, balance: 900_000, after: 400_000, bills: [] }

const previewPath = `GET /gateway-payments/reversals/${refund.pid}/preview`
const takePath = `/gateway-payments/reversals/${refund.pid}/take-back`
const closePath = `/gateway-payments/reversals/${refund.pid}/close`

const billing = (reversals: () => GatewayReversal[]): Record<string, Reply | (() => Reply)> => ({
  'GET /billing': {
    body: { due: [], transfers: [], history: [], bankTransfer: { on: false, instructions: '', holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '' } },
  },
  'GET /bank-transfers/deposits': { body: [] },
  'GET /exchange-rates/holds': { body: [] },
  'GET /gateway-payments/uncredited': { body: [] },
  'GET /gateway-payments/reversals': () => ({ body: reversals() }),
})

const section = async () => (await screen.findByText(m.reversals_title(), {}, { timeout: 5000 })).closest('section') as HTMLElement
const inr = (amount: number) => formatMoney(amount, 'INR')
const signed = (amount: number) => formatMoney(amount, 'INR', { signDisplay: 'exceptZero' })

async function enterCode(user: ReturnType<typeof open>, dialog: HTMLElement) {
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
}

test('an Owner sees the bills owed again and takes the money back with a code', async () => {
  let reversals = [refund, dispute]
  const sent = serve('owner', {
    ...billing(() => reversals),
    [previewPath]: { body: withBill },
    [`POST ${takePath}`]: () => {
      reversals = [dispute, { ...refund, status: 'taken', taken: 500_000, decidedAt: '2026-12-24T06:00:00Z', decidedBy: 'Riya', note: 'Asked by phone' }]
      return { body: {} }
    },
  })
  const user = open('/billing?tab=approvals')
  const area = await section()
  expect(within(area).getAllByText(m.reversals_added({ amount: inr(600_000), date: formatDate(refund.addedAt) }))).toHaveLength(2)
  // An open dispute has nothing to press and is not counted.
  expect(within(area).getByText(m.reversals_dispute_open())).toBeDefined()
  expect(within(area).getByText(m.reversals_open_hint())).toBeDefined()
  expect(within(screen.getByRole('tab', { name: new RegExp(m.billing_approvals()) })).getByText('1')).toBeDefined()
  await user.click(within(area).getByRole('button', { name: m.reversals_take_action() }))

  const dialog = await screen.findByRole('dialog', { name: m.reversals_take_title() })
  expect(await within(dialog).findByText(inr(120_000))).toBeDefined()
  expect(within(dialog).getByText('Website: part 2')).toBeDefined()
  expect(within(dialog).getByText(m.reversals_bill_paid({ date: formatDate(bill.at) }))).toBeDefined()
  expect(within(dialog).getByText(signed(450_000))).toBeDefined()
  expect(within(dialog).getByText(signed(-500_000))).toBeDefined()
  expect(within(dialog).getByText(inr(70_000))).toBeDefined()
  expect(within(dialog).getByText(m.reversals_bills_warning({ count: 1 }))).toBeDefined()
  const submit = within(dialog).getByRole('button', { name: m.reversals_take_submit({ amount: inr(500_000) }) }) as HTMLButtonElement
  expect(submit.disabled).toBe(true)
  await user.type(within(dialog).getByLabelText(m.uncredited_note()), ' Asked by phone ')
  await enterCode(user, dialog)
  await user.click(submit)
  await waitFor(() =>
    expect(sent('POST', takePath).map((call) => call.body)).toEqual([{ take: 500_000, balance: 120_000, bills: [bill.pid], note: 'Asked by phone', code: '123456' }]),
  )
  expect(await screen.findByText(m.reversals_decided())).toBeDefined()
  expect(screen.getByText('Riya')).toBeDefined()
})

test('figures that changed meanwhile are shown again and need a new code', async () => {
  let preview = enough
  const sent = serve('owner', {
    ...billing(() => [refund]),
    [previewPath]: () => ({ body: preview }),
    [`POST ${takePath}`]: () => {
      preview = { ...withBill, take: 400_000, after: 170_000 }
      return { status: 409, body: { error: 'changed' } }
    },
  })
  const user = open('/billing?tab=approvals')
  await user.click(within(await section()).getByRole('button', { name: m.reversals_take_action() }))
  const dialog = await screen.findByRole('dialog', { name: m.reversals_take_title() })
  expect(await within(dialog).findByText(inr(400_000))).toBeDefined()
  expect(within(dialog).queryByText(m.reversals_bills_warning({ count: 1 }))).toBeNull()
  await enterCode(user, dialog)
  await user.click(within(dialog).getByRole('button', { name: m.reversals_take_submit({ amount: inr(500_000) }) }))
  expect(await within(dialog).findByText(m.error_changed())).toBeDefined()
  expect(await within(dialog).findByText('Website: part 2')).toBeDefined()
  expect(within(dialog).getByText(m.reversals_capped({ take: inr(400_000) }))).toBeDefined()
  expect((within(dialog).getByRole('button', { name: m.reversals_take_submit({ amount: inr(400_000) }) }) as HTMLButtonElement).disabled).toBe(true)
  expect(sent('POST', takePath)).toHaveLength(1)
})

test('money staff already took out can only be closed, with a reason', async () => {
  const sent = serve('owner', {
    ...billing(() => [refund]),
    [previewPath]: { body: { take: 500_000, balance: 100_000, bills: [], staffTook: { amount: 400_000, at: '2026-12-23T04:35:00Z' } } },
    [`POST ${closePath}`]: { body: {} },
  })
  const user = open('/billing?tab=approvals')
  const area = await section()
  await user.click(within(area).getByRole('button', { name: m.reversals_take_action() }))
  const dialog = await screen.findByRole('dialog', { name: m.reversals_take_title() })
  expect(await within(dialog).findByText(m.reversals_staff_took({ amount: inr(400_000), date: formatDate('2026-12-23T04:35:00Z') }))).toBeDefined()
  expect(within(dialog).queryByLabelText(m.uncredited_note())).toBeNull()
  await user.click(within(dialog).getByRole('button', { name: m.reversals_close_action() }))

  const close = await screen.findByRole('dialog', { name: m.reversals_close_title() })
  expect(within(close).getByText(m.reversals_close_hint())).toBeDefined()
  await enterCode(user, close)
  const submit = within(close).getByRole('button', { name: m.reversals_close_title() }) as HTMLButtonElement
  expect(submit.disabled).toBe(true)
  await user.type(within(close).getByLabelText(m.reason()), 'Settled in cash')
  await user.click(submit)
  await waitFor(() => expect(document.activeElement).toBe(within(area).getByRole('button', { name: m.reversals_take_action() })))
  await waitFor(() => expect(sent('POST', closePath).map((call) => call.body)).toEqual([{ reason: 'Settled in cash', code: '123456' }]))
  expect(sent('POST', takePath)).toHaveLength(0)
})

test('money staff may have returned, and a bill that is not owed again, are pointed out', async () => {
  const seen: TakeBackPreview = {
    ...withBill,
    bills: [bill, { ...bill, pid: '7c1c2b3a-0000-4000-8000-0000000000b2', subject: 'Order: sticker', owed: false }],
    staffTook: { amount: 90_000, at: '2026-12-23T04:35:00Z' },
  }
  serve('owner', { ...billing(() => [refund]), [previewPath]: { body: seen } })
  const user = open('/billing?tab=approvals')
  await user.click(within(await section()).getByRole('button', { name: m.reversals_take_action() }))
  const dialog = await screen.findByRole('dialog', { name: m.reversals_take_title() })
  expect(await within(dialog).findByText(m.reversals_staff_took_hint({ amount: inr(90_000), date: formatDate('2026-12-23T04:35:00Z') }))).toBeDefined()
  expect(within(dialog).getByText(m.reversals_bills({ count: 1 }))).toBeDefined()
  const settled = within(dialog).getByText(m.reversals_bills_not_owed()).parentElement!
  expect(within(settled).getByText('Order: sticker')).toBeDefined()
  expect(within(settled).queryByText('Website: part 2')).toBeNull()
})

test('a card decided by someone else says so and loads the list again', async () => {
  const sent = serve('owner', { ...billing(() => [refund]), [previewPath]: { status: 409, body: { error: 'already_decided' } } })
  const user = open('/billing?tab=approvals')
  await user.click(within(await section()).getByRole('button', { name: m.reversals_take_action() }))
  const dialog = await screen.findByRole('dialog', { name: m.reversals_take_title() })
  expect(await within(dialog).findByText(m.error_already_decided())).toBeDefined()
  expect(within(dialog).queryByRole('button', { name: m.retry() })).toBeNull()
  await waitFor(() => expect(sent('GET', '/gateway-payments/reversals').length).toBeGreaterThan(1))
})

test('Finance sees the cards and that an Owner decides', async () => {
  serve('finance', billing(() => [refund, { ...dispute, status: 'waiting' }]))
  open('/billing?tab=approvals')
  const area = await section()
  expect(within(area).getAllByText(m.reversals_owner_decides())).toHaveLength(2)
  expect(within(area).getByText(m.reversals_dispute_lost())).toBeDefined()
  expect(within(area).queryByRole('button', { name: m.reversals_take_action() })).toBeNull()
  expect(within(area).queryByRole('button', { name: m.reversals_close_action() })).toBeNull()
})

test('Home counts what can be decided', async () => {
  const home = {
    totals: { users: 1, organizations: 1, activeKeys: 0 },
    lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
    signUps: [],
    attention: { failedSignIns: 0, unverified: 0, suspended: 0, uncredited: 0, reversals: 3 },
    recent: [],
  }
  serve('finance', { 'GET /overview': { body: home } })
  open('/')
  const line = (await screen.findByText(m.attention_reversals({ count: 3 }), {}, { timeout: 5000 })).closest('a') as HTMLElement
  expect(line.getAttribute('href')).toBe('/billing?tab=approvals')
})
