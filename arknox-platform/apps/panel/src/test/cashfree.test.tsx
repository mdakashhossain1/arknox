import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { openCashfreeCheckout } from '../balance/cashfree'
import { Abandoned, CONFIRM_EVERY_MS, hasCheckout, payThroughGateway } from '../balance/gateway'
import { balanceSource } from '../balance/source'
import type { GatewayOrder, Wallet } from '../balance/types'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { serve, wallet as sampleWallet } from './billing'
import headers from '../../public/_headers?raw'

const path = '/o/o1/balance'
const both = (): Wallet => ({
  ...sampleWallet(),
  gateways: ['cashfree', 'razorpay'],
  gatewayCurrencies: ['INR'],
  gatewayOffers: [
    { gateway: 'cashfree', currencies: ['INR'], maxAmount: 50_000_000 },
    { gateway: 'razorpay', currencies: ['INR'], maxAmount: 50_000_000 },
  ],
})
const order = (paid = false): GatewayOrder => ({
  pid: '5b1c0e7a-6d2f-4c8b-9e31-0a4f7d2c8b66',
  gateway: 'cashfree',
  keyId: 'TEST10fakeapp0001',
  order: 'cf_5b1c0e7a6d2f4c8b9e310a4f7d2c8b66',
  amount: 500_000,
  currency: 'INR',
  paid,
  ...(paid ? {} : { session: 'session_fake1', mode: 'sandbox' }),
})

type Opened = { mode: string; session: string }

/** Cashfree's checkout, as a stand-in: remembers how it was started and answers `result`. */
function stubCashfree(result: Record<string, unknown>) {
  const opened: Opened[] = []
  vi.stubGlobal('Cashfree', (options: { mode: string }) => ({
    checkout: (checkout: { paymentSessionId: string; redirectTarget: string }) => {
      expect(checkout.redirectTarget).toBe('_modal')
      opened.push({ mode: options.mode, session: checkout.paymentSessionId })
      return Promise.resolve(result)
    },
  }))
  return opened
}

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('Cashfree opens its window with the order session and the mode, and a payment is only "done"', async () => {
  const opened = stubCashfree({ paymentDetails: { paymentMessage: 'ok' } })
  expect(await openCashfreeCheckout(order())).toBe('done')
  expect(opened).toEqual([{ mode: 'sandbox', session: 'session_fake1' }])
  stubCashfree({ error: { message: 'closed' } })
  expect(await openCashfreeCheckout(order())).toBe('closed')
  stubCashfree({ redirect: true })
  expect(await openCashfreeCheckout(order())).toBe('pending')
  stubCashfree({})
  expect(await openCashfreeCheckout(order())).toBe('closed')
})

test('a UPI or redirect result is not a closed window: the panel asks the server until it is paid', async () => {
  stubCashfree({ redirect: true })
  const confirming = vi.fn()
  const outcome = await payThroughGateway(
    'cashfree',
    () => Promise.resolve(order()),
    () => Promise.resolve(order(true)),
    'Arknox',
    { confirming, wait: () => Promise.resolve() },
  )
  expect(outcome).toBe('paid')
  expect(confirming).toHaveBeenCalledOnce()
})

test('an order without a session or a known mode opens nothing', async () => {
  const opened = stubCashfree({})
  await expect(openCashfreeCheckout({ ...order(), session: undefined })).rejects.toThrow()
  await expect(openCashfreeCheckout({ ...order(), mode: 'staging' })).rejects.toThrow()
  const stopped = new AbortController()
  stopped.abort()
  await expect(openCashfreeCheckout(order(), stopped.signal)).rejects.toBeInstanceOf(Abandoned)
  expect(opened).toHaveLength(0)
})

test('both gateways have a checkout, and an order goes to the gateway that opened it', async () => {
  expect(hasCheckout('cashfree')).toBe(true)
  expect(hasCheckout('razorpay')).toBe(true)
  expect(hasCheckout('paypal')).toBe(false)
  const opened = stubCashfree({ paymentDetails: {} })
  const confirming = vi.fn()
  const outcome = await payThroughGateway(
    'cashfree',
    () => Promise.resolve(order()),
    () => Promise.resolve(order(true)),
    'Arknox',
    { confirming, wait: () => Promise.resolve() },
  )
  expect(outcome).toBe('paid')
  expect(confirming).toHaveBeenCalledOnce()
  expect(opened).toHaveLength(1)
})

test('with both gateways on, money is added in Cashfree first and the panel waits for the server', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ['setTimeout'] })
  serve('owner', { wallet: both() })
  const opened = stubCashfree({ paymentDetails: {} })
  const open = vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  const read = vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue(order(true))
  window.history.pushState(null, '', path)
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const radios = dialog.getAllByRole('radio')
  expect(radios[0].closest('label')?.textContent).toContain('Cashfree')
  expect(radios[1].closest('label')?.textContent).toContain('Razorpay')
  expect(radios[0].getAttribute('aria-checked')).toBe('true')
  expect(dialog.getByText(m.pay_gateway_opens({ gateway: 'Cashfree' }))).toBeTruthy()
  const amount = dialog.getByLabelText(m.balance_add_label({ currency: 'INR' }))
  await user.clear(amount)
  await user.type(amount, '5000')

  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Cashfree' }) }))
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  expect(open).toHaveBeenCalledWith('o1', { gateway: 'cashfree', amount: 500_000, currency: 'INR' }, expect.any(String))
  expect(opened[0]).toEqual({ mode: 'sandbox', session: 'session_fake1' })

  expect(await dialog.findByText(m.pay_gateway_waiting())).toBeTruthy()
  await vi.advanceTimersByTimeAsync(CONFIRM_EVERY_MS)
  expect(await dialog.findByText(m.pay_gateway_paid({ amount: formatMoney(500_000, 'INR') }))).toBeTruthy()
  expect(read).toHaveBeenCalledWith('o1', order().pid)
})

test('only Razorpay is offered, and chosen, when Cashfree is off', async () => {
  serve('owner', {
    wallet: {
      ...both(),
      gateways: ['razorpay'],
      gatewayOffers: [{ gateway: 'razorpay', currencies: ['INR'], maxAmount: 50_000_000 }],
    },
  })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const radios = dialog.getAllByRole('radio')
  expect(radios).toHaveLength(1)
  expect(radios[0].closest('label')?.textContent).toContain('Razorpay')
})

test('the page policy lets Cashfree load its script, open its window and call its API, and nothing wider', () => {
  const policy = (directive: string) =>
    headers
      .split(';')
      .map((part: string) => part.trim().replace(/^Content-Security-Policy:\s*/, ''))
      .find((part: string) => part.startsWith(`${directive} `))
      ?.split(/\s+/) ?? []
  expect(policy('script-src')).toContain('https://sdk.cashfree.com')
  expect(policy('frame-src')).toEqual(
    expect.arrayContaining([
      'https://sandbox.cashfree.com',
      'https://api.cashfree.com',
      'https://payments.cashfree.com',
      'https://payments-test.cashfree.com',
    ]),
  )
  expect(policy('form-action')).toEqual(
    expect.arrayContaining(["'self'", 'https://sandbox.cashfree.com', 'https://api.cashfree.com']),
  )
  expect(policy('style-src')).not.toContain("'unsafe-inline'")
  expect(policy('style-src-elem')).toContain("'unsafe-inline'")
  // The Cashfree and Razorpay checkout scripts set style attributes when they open their window.
  expect(policy('style-src-attr')).toEqual(['style-src-attr', "'unsafe-inline'"])
  expect(policy('connect-src')).toEqual(
    expect.arrayContaining(['https://api.cashfree.com', 'https://sandbox.cashfree.com']),
  )
  expect(headers).not.toMatch(/\*\.cashfree\.com/)
})
