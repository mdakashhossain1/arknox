import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { formatMoney, formatMonth } from '../format'
import { lastGraceDay, months, toLocal } from '../hosting/months'
import { hostingSource } from '../hosting/sample'
import { m } from '../paraglide/messages'

const shop = '4b8e1f02-6a3d-4c59-9e71-2d5f8a0c3b11'
const archive = 'd1f6b3c8-5a27-4e90-8b4c-0e9a2d7f1c33'

function open(path: string, role = 'owner') {
  vi.stubGlobal('fetch', async (url: string) => {
    const body = url.endsWith('/auth/current')
      ? { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true }
      : url.endsWith('/organizations')
        ? [{ pid: 'o1', name: 'Asha Studio', role }]
        : []
    return new Response(JSON.stringify(body), { status: 200 })
  })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return user
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

function monthAgo(ago: number) {
  const now = new Date()
  const date = new Date(Date.UTC(now.getFullYear(), now.getMonth() - ago))
  return { year: date.getUTCFullYear(), month: date.getUTCMonth() + 1 }
}
const lastMonth = formatMonth(monthAgo(1))
const thisMonth = formatMonth(monthAgo(0))

test('past unpaid months are owed with tax, in local integer minor units', async () => {
  const [site] = await hostingSource.sites('o1')
  const { pending, owed, past, received } = months(site)
  expect(owed.map((invoice) => invoice.status)).toEqual(['pending', 'unpaid'])
  expect(past.some((invoice) => invoice.status === 'accumulating')).toBe(false)
  const full = owed.map((invoice) => Math.round(toLocal(invoice.total_usd, site) * 1.18))
  expect(pending).toBeLessThan(full[0] + full[1])
  expect(pending).toBeGreaterThan(full[1])
  expect(Number.isInteger(pending)).toBe(true)
  expect(received.map((item) => !!item.payment)).toEqual([true, true, true, false])
})

test('a site stops after the last grace day and not before', async () => {
  const [, site] = await hostingSource.sites('o1')
  const [owed] = months(site).owed
  const grace = { ...site, graceDays: 5 }
  const last = lastGraceDay(owed.period, 5)
  expect(lastGraceDay({ year: 2026, month: 12 }, 5)).toBe('2027-01-05')
  expect(months(grace, `${last.slice(0, 8)}01`)).toMatchObject({ stopped: false, due: { by: last, daysLeft: 4 } })
  expect(months(grace, last)).toMatchObject({ stopped: false, due: { daysLeft: 0 } })
  expect(months(grace, `${last.slice(0, 8)}06`)).toMatchObject({ stopped: true, due: undefined })
  expect(months({ ...site, graceDays: null }, '2999-01-01')).toMatchObject({ stopped: false, due: undefined })
})

test('the list warns about a due date and marks a stopped site', async () => {
  open('/o/o1/hosting')
  const stopped = await screen.findByRole('region', { name: 'shop.example.com' })
  expect(within(stopped).getByRole('alert').textContent).toContain(m.hosting_restore_time())
  const warned = screen.getByRole('region', { name: 'booking.example.org' })
  expect(within(warned).getByRole('status').textContent).toMatch(/6/)
  expect(within(warned).queryByRole('alert')).toBeNull()
})

test('the pay step shows the dollar amount and the sample rate, history keeps what was charged', async () => {
  const user = open(`/o/o1/hosting/${shop}`)
  const [site] = await hostingSource.sites('o1')
  const [invoice] = months(site).owed
  const [payment] = site.payments
  expect(await screen.findAllByText(formatMoney(payment.charged.amount, 'INR'), { selector: 'li > bdi' })).toHaveLength(2)

  await user.click(screen.getByRole('button', { name: m.pay_named({ name: lastMonth }) }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(formatMoney(months(site).line(invoice.period)!.balance, 'USD'))).toBeTruthy()
  expect(within(dialog).getByText(m.payment_rate({ from: 'USD', rate: '95', to: 'INR' }))).toBeTruthy()
  expect(within(dialog).getByText(m.hosting_sample_rate())).toBeTruthy()
  const total = formatMoney(months(site).payable(invoice), 'INR')
  expect(within(dialog).getByText(m.pay_due_amount({ amount: total }))).toBeTruthy()
  expect(within(dialog).getByRole('button', { name: m.pay_amount({ amount: total }) })).toBeTruthy()
})

test('a stopped site is restored by paying every unpaid month at once', async () => {
  const submit = vi.spyOn(hostingSource, 'submitTransfer').mockResolvedValue()
  const user = open(`/o/o1/hosting/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.hosting_pay_all() }))
  const dialog = await screen.findByRole('dialog')
  await user.click(within(dialog).getByRole('radio', { name: m.method_bank_transfer() }))
  await user.type(within(dialog).getByLabelText(m.pay_reference()), 'REF-2')
  await user.click(within(dialog).getByRole('button', { name: m.pay_submit_approval() }))
  const [site] = await hostingSource.sites('o1')
  expect(submit).toHaveBeenCalledWith('o1', shop, {
    periods: [monthAgo(1), monthAgo(2)],
    amount: months(site).pending,
    reference: 'REF-2',
  })
})

test('the list says which site cannot be reached and keeps its payments', async () => {
  open('/o/o1/hosting')
  const card = await screen.findByRole('region', { name: 'archive.example.net' })
  expect(within(card).getByText(m.hosting_unreachable_text())).toBeTruthy()
  expect(within(card).getByText(formatMonth(monthAgo(2)))).toBeTruthy()
  expect(within(card).queryByText(m.hosting_this_month())).toBeNull()
  expect(screen.getByText(m.hosting_total_partial())).toBeTruthy()
})

test('the list shows loading, a retryable failure and an empty state', async () => {
  const sites = vi.spyOn(hostingSource, 'sites').mockRejectedValueOnce(new Error()).mockResolvedValue([])
  const user = open('/o/o1/hosting')
  await user.click(await screen.findByRole('button', { name: m.retry() }))
  expect(await screen.findByText(m.hosting_none())).toBeTruthy()

  cleanup()
  sites.mockReturnValue(new Promise(() => {}))
  open('/o/o1/hosting')
  expect(await screen.findByRole('status', { name: m.loading() })).toBeTruthy()
})

test('only a past unpaid month can be paid, and a transfer waits for approval', async () => {
  const user = open(`/o/o1/hosting/${shop}`)
  const pay = await screen.findByRole('button', { name: m.pay_named({ name: lastMonth }) })
  expect(screen.queryByRole('button', { name: m.pay_named({ name: thisMonth }) })).toBeNull()

  await user.click(pay)
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByRole('radio', { name: /Razorpay/ })).toBeTruthy()
  expect(within(dialog).queryByRole('slider')).toBeNull()
  await user.click(within(dialog).getByRole('radio', { name: m.method_bank_transfer() }))
  await user.type(within(dialog).getByLabelText(m.pay_reference()), 'REF-1')
  await user.click(within(dialog).getByRole('button', { name: m.pay_submit_approval() }))

  expect((await screen.findAllByText(m.hosting_waiting())).length).toBeGreaterThan(1)
  expect(screen.queryByRole('button', { name: m.pay_named({ name: lastMonth }) })).toBeNull()
})

test('a month shows the breakdown the monitor provides', async () => {
  const user = open(`/o/o1/hosting/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.hosting_breakdown_named({ month: lastMonth }) }))
  const [site] = await hostingSource.sites('o1')
  const [invoice] = site.monitor!.invoices
  expect(await screen.findByText(m.hosting_base_rent())).toBeTruthy()
  expect(screen.getAllByText(formatMoney(toLocal(invoice.total_usd, site), site.currency))).toHaveLength(1)
  expect(screen.getAllByText(formatMoney(months(site).payable(invoice), site.currency)).length).toBeGreaterThan(1)
})

test('a month we recorded a payment for is not owed while the monitor still says unpaid', async () => {
  const [, site] = await hostingSource.sites('o1')
  const { owed, pending, unsent, stopped, confirming, payable } = months(site)
  expect(site.monitor!.invoices.filter((invoice) => invoice.status !== 'paid')).toHaveLength(2)
  expect(owed.map((invoice) => invoice.period)).toEqual([monthAgo(1)])
  expect(unsent.periods).toEqual([monthAgo(1)])
  expect(pending).toBe(payable(owed[0]))
  expect(stopped).toBe(false)
  expect(confirming(monthAgo(3))).toBe(true)

  const month = formatMonth(monthAgo(3))
  const user = open(`/o/o1/hosting/${site.pid}`)
  await user.click(await screen.findByRole('button', { name: m.hosting_breakdown_named({ month }) }))
  expect(screen.queryByRole('button', { name: m.pay_named({ name: month }) })).toBeNull()
  expect((await screen.findAllByText(m.hosting_confirming())).length).toBeGreaterThan(1)
  expect(screen.queryByText(m.pay_breakdown_total())).toBeNull()
})

test('a month marked paid without our record stays listed and cannot be paid', async () => {
  const month = formatMonth(monthAgo(4))
  open(`/o/o1/hosting/${shop}`)
  expect(await screen.findByText(m.hosting_no_record())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.pay_named({ name: month }) })).toBeNull()
})

async function billed(payments: { received: number; rate?: number }[], usd = 10) {
  const [base] = await hostingSource.sites('o1')
  const [template] = base.monitor!.invoices
  const bill = (ago: number) => ({ ...template, period: monthAgo(ago), status: 'unpaid' as const, total_usd: usd })
  return months({
    ...base,
    localPerUsd: 100,
    monitor: { ...base.monitor!, current: { ...bill(0), status: 'accumulating' as const }, invoices: [bill(1), bill(2)] },
    payments: payments.map(({ received, rate = 100 }, index) => ({
      period: monthAgo(2),
      at: `2026-01-0${index + 1}T00:00:00Z`,
      method: 'razorpay',
      exchangeRate: rate,
      taxBasisPoints: 1800,
      charged: { amount: received, currency: 'INR' },
    })),
    transfers: [],
  })
}

test('a short payment leaves the balance owed, pending and stopping the site', async () => {
  const state = await billed([{ received: 59_000 }])
  expect(state.line(monthAgo(2))).toMatchObject({ balance: 500, received: 59_000, owed: true, confirming: false })
  expect(state.owed).toHaveLength(2)
  expect(state.pending).toBe(59_000 + 118_000)
  expect(state.stopped).toBe(true)
})

test('a partial credit is rounded down, so tiny repeated payments gain nothing', async () => {
  const state = await billed(Array.from({ length: 10 }, () => ({ received: 70 })))
  expect(state.line(monthAgo(2))).toMatchObject({ balance: 1000, received: 700, owed: true })
})

test('the full charged amount covers the month with no remainder at any rate', async () => {
  const state = await billed([{ received: Math.round(Math.round(10.01 * 93.37 * 100) * 1.18), rate: 93.37 }], 10.01)
  expect(state.line(monthAgo(2))).toMatchObject({ balance: 0, owed: false, confirming: true })
  expect(state.owed).toHaveLength(1)
})

test('two part payments can cover a month between them', async () => {
  const state = await billed([{ received: 59_000 }, { received: 59_000 }])
  expect(state.line(monthAgo(2))).toMatchObject({ balance: 0, owed: false })
})

test('money above the bill is extra that goes to the balance, not onto the next bill', async () => {
  const state = await billed([{ received: 177_000 }])
  expect(state.line(monthAgo(2))).toMatchObject({ balance: 0, extra: 59_000 })
  expect(state.line(monthAgo(1))).toMatchObject({ balance: 1000, owed: true })
  expect(state.pending).toBe(118_000)
})

test('a part paid month can be paid for its balance', async () => {
  const user = open(`/o/o1/hosting/${shop}`)
  const [site] = await hostingSource.sites('o1')
  const state = months(site)
  const partial = state.owed.at(-1)!
  expect((await screen.findAllByText(m.hosting_part_paid())).length).toBe(2)
  await user.click(screen.getByRole('button', { name: m.pay_named({ name: formatMonth(partial.period) }) }))
  const dialog = await screen.findByRole('dialog')
  const balance = formatMoney(state.payable(partial), 'INR')
  expect(within(dialog).getByRole('button', { name: m.pay_amount({ amount: balance }) })).toBeTruthy()
})

test('an unreachable site page has no invoices and no pay button', async () => {
  open(`/o/o1/hosting/${archive}`)
  expect(await screen.findByText(m.hosting_unreachable_text())).toBeTruthy()
  expect(screen.queryByText(m.hosting_invoices())).toBeNull()
  expect(screen.queryByRole('button', { name: m.pay() })).toBeNull()
})

test.each(['/o/o1/hosting', `/o/o1/hosting/${shop}`])('a member gets not found at %s', async (path) => {
  const sites = vi.spyOn(hostingSource, 'sites')
  open(path, 'member')
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
  expect(sites).not.toHaveBeenCalled()
})

test('a member sees no hosting on Home', async () => {
  open('/o/o1', 'member')
  expect(await screen.findByText('Booking')).toBeTruthy()
  expect(screen.queryByText(m.menu_hosting())).toBeNull()
})
