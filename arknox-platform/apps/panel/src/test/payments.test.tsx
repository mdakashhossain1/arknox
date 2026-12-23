import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { m } from '../paraglide/messages'
import { toCsv, type PaymentRow } from '../payments/source'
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

afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

test('the payment report lists payments with receipt links and filters by date', async () => {
  const { calls } = serve('owner', { answers: { 'GET /organizations/o1/payments': { status: 200, body: rows } } })
  window.history.pushState(null, '', '/o/o1/payments')
  const user = userEvent.setup()
  render(<App />)
  const link = await screen.findByRole('link', { name: m.payments_receipt_named({ number: 'RCT-00007' }) })
  expect(link.getAttribute('href')).toBe(`/api/v1/organizations/o1/projects/${shop}/payments/${rows[0]!.pid}/receipt`)
  expect(screen.getByText(m.payments_added_to_balance())).toBeTruthy()

  await user.type(screen.getByLabelText(m.payments_from()), '2026-12-01')
  await waitFor(() => expect(calls.some((call) => call.path === '/organizations/o1/payments?from=2026-12-01')).toBe(true))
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
