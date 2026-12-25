import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { m } from '../paraglide/messages'
import { paymentsSource, reportFileName, toCsv, type PaymentRow } from '../payments/source'
import { serve, shop } from './billing'

const rows: PaymentRow[] = [
  {
    kind: 'payment',
    pid: '5e1a2b3c-0000-4000-8000-000000000001',
    date: '2026-12-20',
    projectPid: shop,
    project: 'Shop website',
    receipt: 'RCT-00007',
    method: 'bank_transfer',
    reference: 'UTR 55',
    amount: 1_180_000,
    tax: 180_000,
    currency: 'INR',
    reversed: false,
  },
  {
    kind: 'deposit',
    pid: '5e1a2b3c-0000-4000-8000-000000000002',
    date: '2026-12-18',
    method: 'razorpay',
    amount: 50_000,
    tax: 0,
    currency: 'INR',
    reversed: false,
  },
]

// jsdom has no object URLs.
beforeEach(() => {
  URL.createObjectURL = () => 'blob:file'
  URL.revokeObjectURL = () => {}
})
afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

const pick = async (user: ReturnType<typeof userEvent.setup>, name: string) => {
  await user.click(await screen.findByRole('button', { name: /^Range:/ }))
  await user.click(await screen.findByRole('radio', { name }))
}

test('the payment report lists payments with their receipts and follows the chosen range', async () => {
  const { calls } = serve('owner', { answers: { 'GET /organizations/o1/payments': { status: 200, body: rows } } })
  window.history.pushState(null, '', '/o/o1/payments')
  const user = userEvent.setup()
  render(<App />)
  expect(await screen.findByRole('button', { name: m.payments_receipt_named({ number: 'RCT-00007' }) })).toBeTruthy()
  expect(screen.getByText(m.payments_added_to_balance())).toBeTruthy()
  expect(calls.some((call) => call.path === '/organizations/o1/payments?range=all_time')).toBe(true)
  expect(screen.getByText(/payments_all_\d{4}-\d{2}-\d{2}\.csv/)).toBeTruthy()

  await pick(user, m.range_last_year())
  await waitFor(() => expect(calls.some((call) => call.path === '/organizations/o1/payments?range=last_year')).toBe(true))
  expect(window.location.search).toBe('?range=last_year')
})

test('a custom range from the address is sent as its two days', async () => {
  const { calls } = serve('owner', { answers: { 'GET /organizations/o1/payments': { status: 200, body: rows } } })
  window.history.pushState(null, '', '/o/o1/payments?from=2026-12-01&to=2026-12-20')
  render(<App />)
  expect(await screen.findByRole('button', { name: m.payments_receipt_named({ number: 'RCT-00007' }) })).toBeTruthy()
  expect(calls.some((call) => call.path === '/organizations/o1/payments?from=2026-12-01&to=2026-12-20')).toBe(true)
  expect(screen.getByText(/payments_2026-12-01_2026-12-20\.csv/)).toBeTruthy()
})

test('an empty range says which days were searched and offers a wider one', async () => {
  const { calls } = serve('owner', { answers: { 'GET /organizations/o1/payments': { status: 200, body: [] } } })
  window.history.pushState(null, '', '/o/o1/payments?range=this_year')
  const user = userEvent.setup()
  render(<App />)
  expect(await screen.findByText(m.payments_empty_range())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.range_show_all_time() }))
  await waitFor(() => expect(calls.some((call) => call.path === '/organizations/o1/payments?range=all_time')).toBe(true))
  expect(await screen.findByText(m.payments_empty())).toBeTruthy()
})

test('a receipt is saved as a file, and a refusal is said beside it', async () => {
  const saved: string[] = []
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    saved.push(this.download)
  })
  const receipt = `GET /organizations/o1/projects/${shop}/payments/${rows[0]!.pid}/receipt`
  const answers: Record<string, { status: number; body: unknown }> = {
    'GET /organizations/o1/payments': { status: 200, body: rows },
    [receipt]: { status: 503, body: { error: 'pdf_busy' } },
  }
  serve('owner', { answers })
  window.history.pushState(null, '', '/o/o1/payments')
  const user = userEvent.setup()
  render(<App />)
  const button = await screen.findByRole('button', { name: m.payments_receipt_named({ number: 'RCT-00007' }) })
  await user.click(button)
  expect((await screen.findByRole('alert')).textContent).toBe(m.error_pdf_busy())
  expect(saved).toEqual([])
  delete answers[receipt]
  await user.click(button)
  await waitFor(() => expect(saved).toEqual(['receipt.pdf']))
  expect(screen.queryByRole('alert')).toBeNull()
})

test('the CSV waits until the chosen filter has loaded', async () => {
  let answer = (_: PaymentRow[]) => {}
  const later = new Promise<PaymentRow[]>((resolve) => (answer = resolve))
  serve('owner')
  vi.spyOn(paymentsSource, 'report').mockImplementation((_, filter) => (filter?.range === 'last_year' ? later : Promise.resolve(rows)))
  window.history.pushState(null, '', '/o/o1/payments')
  const user = userEvent.setup()
  render(<App />)
  const download = await screen.findByRole<HTMLButtonElement>('button', { name: m.payments_download() })
  await waitFor(() => expect(download.disabled).toBe(false))
  await pick(user, m.range_last_year())
  await waitFor(() => expect(download.disabled).toBe(true))
  answer(rows.slice(0, 1))
  await waitFor(() => expect(download.disabled).toBe(false))
})

test('a member does not see the payment report', async () => {
  serve('member')
  window.history.pushState(null, '', '/o/o1/payments')
  render(<App />)
  await waitFor(() => expect(screen.queryByRole('heading', { name: m.menu_payments() })).toBeNull())
})

test('the CSV quotes every field and keeps formulas from running', () => {
  const csv = toCsv(['Date', 'For'], [['2026-12-20', '=SUM(A1)'], ['2026-12-21', 'Say "hi"']])
  expect(csv).toBe('\uFEFF"Date","For"\r\n"2026-12-20","\'=SUM(A1)"\r\n"2026-12-21","Say ""hi"""\r\n')
})

test('a reversal\'s negative amount stays a number in the CSV, while a formula after a minus does not run', () => {
  const csv = toCsv(['Amount', 'Reference'], [['-1180.00', '-2+3+cmd|calc'], ['-5', '-']])
  expect(csv).toBe('\uFEFF"Amount","Reference"\r\n"-1180.00","\'-2+3+cmd|calc"\r\n"-5","\'-"\r\n')
})

test('the report file is named by the days it covers', () => {
  expect(reportFileName({ preset: 'all_time', from: null, to: '2026-12-25' })).toBe('payments_all_2026-12-25.csv')
  expect(reportFileName({ preset: null, from: '2026-12-01', to: '2026-12-20' })).toBe('payments_2026-12-01_2026-12-20.csv')
})

test('the file takes every page from the export endpoint', async () => {
  const pages = [
    { rows: [{ pid: 'a' }], more: true },
    { rows: [{ pid: 'b' }], more: false },
  ]
  const fetched: string[] = []
  vi.stubGlobal('fetch', async (url: string) => {
    fetched.push(url)
    const page = pages[fetched.length - 1]!
    return new Response(JSON.stringify(page.rows), { headers: { 'x-has-more': String(page.more) } })
  })
  const all = await paymentsSource.exportAll('o1', { from: '2026-12-01' })
  vi.unstubAllGlobals()
  expect(all.map((row) => row.pid)).toEqual(['a', 'b'])
  expect(fetched).toEqual([
    '/api/v1/organizations/o1/payments/export?page=1&from=2026-12-01',
    '/api/v1/organizations/o1/payments/export?page=2&from=2026-12-01',
  ])
})
