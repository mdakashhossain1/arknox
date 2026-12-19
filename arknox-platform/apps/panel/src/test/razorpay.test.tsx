import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { ApiError } from '../api'
import { Abandoned, addThroughGateway, CONFIRM_EVERY_MS, CONFIRM_FOR_MS, waitForPaid } from '../balance/razorpay'
import { balanceSource } from '../balance/source'
import type { GatewayOrder, Wallet } from '../balance/types'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { serve, wallet as sampleWallet } from './billing'

const path = '/o/o1/balance'
const offered = (): Wallet => ({ ...sampleWallet(), gateways: ['razorpay'], gatewayCurrencies: ['INR'] })
const order = (paid = false): GatewayOrder => ({
  pid: '5b1c0e7a-6d2f-4c8b-9e31-0a4f7d2c8b66',
  gateway: 'razorpay',
  keyId: 'rzp_test_FakeKey000001',
  order: 'order_Fake1',
  amount: 500_000,
  currency: 'INR',
  paid,
})

type Options = { key: string; order_id: string; handler: () => void; modal: { ondismiss: () => void } } & Record<string, unknown>

/** Razorpay's checkout, as a stand-in: remembers how it was opened. */
function stubCheckout() {
  const opened: Options[] = []
  vi.stubGlobal(
    'Razorpay',
    class {
      constructor(options: Options) {
        opened.push(options)
      }
      open() {}
    },
  )
  return opened
}

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('money is added in Razorpay, and the panel waits for the server to confirm it', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ['setTimeout'] })
  serve('owner', { wallet: offered() })
  const opened = stubCheckout()
  const open = vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  const read = vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue(order(true))
  window.history.pushState(null, '', path)
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const radios = dialog.getAllByRole('radio')
  expect(radios[0].closest('label')?.textContent).toContain('Razorpay')
  expect(dialog.getByText(m.pay_suggested())).toBeTruthy()
  expect(dialog.getByText(m.pay_gateway_opens({ gateway: 'Razorpay' }))).toBeTruthy()
  const amount = dialog.getByRole('spinbutton')
  await user.clear(amount)
  await user.type(amount, '5000')

  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  expect(open).toHaveBeenCalledWith('o1', { gateway: 'razorpay', amount: 500_000, currency: 'INR' }, expect.any(String))
  expect(opened[0]).toMatchObject({ key: 'rzp_test_FakeKey000001', order_id: 'order_Fake1', amount: 500_000, currency: 'INR' })
  // Nothing about the client is prefilled.
  expect(opened[0]).not.toHaveProperty('prefill')

  opened[0].handler()
  expect(await dialog.findByText(m.pay_gateway_waiting())).toBeTruthy()
  await vi.advanceTimersByTimeAsync(CONFIRM_EVERY_MS)
  expect(await dialog.findByText(m.pay_gateway_paid({ amount: formatMoney(500_000, 'INR') }))).toBeTruthy()
  expect(read).toHaveBeenCalledWith('o1', order().pid)
  expect(dialog.getByRole('button', { name: m.done() })).toBeTruthy()
})

test('a closed Razorpay window says so, and trying again reopens the same order', async () => {
  serve('owner', { wallet: offered() })
  const opened = stubCheckout()
  const open = vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue(order())
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.clear(dialog.getByRole('spinbutton'))
  await user.type(dialog.getByRole('spinbutton'), '5000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  opened[0].modal.ondismiss()

  expect(await dialog.findByText(m.pay_gateway_closed())).toBeTruthy()
  await user.click(dialog.getByRole('button', { name: m.retry() }))
  await vi.waitFor(() => expect(opened).toHaveLength(2))
  expect(open.mock.calls[1][2]).toBe(open.mock.calls[0][2])
})

test('a Razorpay failure says Razorpay could not be reached, and an amount it refuses says so', async () => {
  serve('owner', { wallet: offered() })
  stubCheckout()
  const open = vi
    .spyOn(balanceSource, 'openGatewayOrder')
    .mockRejectedValueOnce(new ApiError(503, '', 'gateway_unavailable'))
    .mockRejectedValueOnce(new ApiError(400, '', 'invalid_amount'))
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.clear(dialog.getByRole('spinbutton'))
  await user.type(dialog.getByRole('spinbutton'), '5000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_gateway_unavailable({ gateway: 'Razorpay' }))).toBeTruthy()
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_gateway_amount({ gateway: 'Razorpay' }))).toBeTruthy()
  expect(open).toHaveBeenCalledTimes(2)
})

test('Razorpay is offered only in the currencies the server takes', async () => {
  serve('owner', { wallet: { ...offered(), gatewayCurrencies: ['USD'] } })
  window.history.pushState(null, '', path)
  render(<App />)
  expect(await screen.findByText(m.balance_history())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.balance_add() })).toBeNull()
})

test('waiting gives up after a minute with the slow answer', async () => {
  const read = vi.fn().mockResolvedValue(order())
  const wait = vi.fn().mockResolvedValue(undefined)
  expect(await waitForPaid(read, wait)).toBe('slow')
  expect(read).toHaveBeenCalledTimes(CONFIRM_FOR_MS / CONFIRM_EVERY_MS)
})

test('an order the server already counts as paid needs no window', async () => {
  const checkout = vi.fn()
  const source = { openGatewayOrder: vi.fn().mockResolvedValue(order(true)), gatewayOrder: vi.fn() }
  const outcome = await addThroughGateway('o1', { gateway: 'razorpay', amount: 500_000, currency: 'INR' }, 'key', 'Arknox', {
    confirming: vi.fn(),
    source,
    checkout,
  })
  expect(outcome).toBe('paid')
  expect(checkout).not.toHaveBeenCalled()
})

test('a window closed after a UPI payment finished counts as paid', async () => {
  const source = { openGatewayOrder: vi.fn().mockResolvedValue(order()), gatewayOrder: vi.fn().mockResolvedValue(order(true)) }
  const outcome = await addThroughGateway('o1', { gateway: 'razorpay', amount: 500_000, currency: 'INR' }, 'key', 'Arknox', {
    confirming: vi.fn(),
    source,
    checkout: vi.fn().mockResolvedValue('closed'),
  })
  expect(outcome).toBe('paid')
})

test('a dialog closed while the order opens never opens the window', async () => {
  const controller = new AbortController()
  const checkout = vi.fn()
  const source = {
    openGatewayOrder: vi.fn().mockImplementation(async () => {
      controller.abort()
      return order()
    }),
    gatewayOrder: vi.fn(),
  }
  await expect(
    addThroughGateway('o1', { gateway: 'razorpay', amount: 500_000, currency: 'INR' }, 'key', 'Arknox', {
      confirming: vi.fn(),
      source,
      checkout,
      signal: controller.signal,
    }),
  ).rejects.toBeInstanceOf(Abandoned)
  expect(checkout).not.toHaveBeenCalled()
})
