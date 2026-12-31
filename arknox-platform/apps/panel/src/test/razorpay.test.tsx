import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { ApiError } from '../api'
import {
  Abandoned,
  addThroughGateway,
  CONFIRM_EVERY_MS,
  CONFIRM_FOR_MS,
  payThroughGateway,
  waitForPaid,
} from '../balance/gateway'
import { openCheckout } from '../balance/razorpay'
import { balanceSource } from '../balance/source'
import type { GatewayOrder, Wallet } from '../balance/types'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import { projects as sampleProjects, serve, shop, wallet as sampleWallet } from './billing'

const path = '/o/o1/balance'
const offers = (gateway: string, currencies: string[]) => ({ gateways: [gateway], gatewayCurrencies: currencies, gatewayOffers: [{ gateway, currencies, maxAmount: 50_000_000 }] })
const offered = (): Wallet => ({ ...sampleWallet(), ...offers('razorpay', ['INR']) })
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
  const amount = dialog.getByLabelText(m.balance_add_label({ currency: 'INR' }))
  await user.clear(amount)
  await user.type(amount, '5000')

  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  expect(open).toHaveBeenCalledWith('o1', { gateway: 'razorpay', amount: 500_000, currency: 'INR' }, expect.any(String))
  expect(opened[0]).toMatchObject({ key: 'rzp_test_FakeKey000001', order_id: 'order_Fake1', amount: 500_000, currency: 'INR' })
  // Only the signed-in person's name and email are prefilled.
  expect(opened[0].prefill).toEqual({ name: 'Asha Sharma', email: 'asha@example.com' })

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
  await user.clear(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })))
  await user.type(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })), '5000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  opened[0].modal.ondismiss()

  expect((await dialog.findByText(m.pay_gateway_closed())).closest('[data-slot=dialog-footer]')).not.toBeNull()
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
  await user.clear(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })))
  await user.type(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })), '5000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  const unavailable = await dialog.findByText(m.pay_gateway_unavailable({ gateway: 'Razorpay' }))
  // In the sticky footer beside the button, so a phone never scrolls it out of sight.
  expect(unavailable.getAttribute('role')).toBe('alert')
  expect(unavailable.closest('[data-slot=dialog-footer]')).not.toBeNull()
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_gateway_amount({ gateway: 'Razorpay' }))).toBeTruthy()
  expect(open).toHaveBeenCalledTimes(2)
})

test('too many open Razorpay orders says so instead of the generic message', async () => {
  serve('owner', { wallet: offered() })
  stubCheckout()
  vi.spyOn(balanceSource, 'openGatewayOrder').mockRejectedValueOnce(new ApiError(409, '', 'too_many_open_orders'))
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.clear(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })))
  await user.type(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })), '5000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.error_too_many_open_orders())).toBeTruthy()
  expect(dialog.queryByText(m.error_generic())).toBeNull()
})

test('Razorpay is offered only in the currencies the server takes', async () => {
  serve('owner', { wallet: { ...offered(), ...offers('razorpay', ['USD']) } })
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

test('a project is paid in Razorpay, its instalment first, and reloads once confirmed', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ['setTimeout'] })
  const projects = sampleProjects().map((project) => ({ ...project, gateways: ['razorpay'] }))
  serve('owner', { projects })
  const opened = stubCheckout()
  const open = vi.spyOn(projectsSource, 'openGatewayOrder').mockResolvedValue({ ...order(), amount: 2_360_000 })
  const read = vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue({ ...order(true), amount: 2_360_000 })
  const reload = vi.spyOn(projectsSource, 'projects')
  window.history.pushState(null, '', `/o/o1/projects/${shop}`)
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const dialog = within(await screen.findByRole('dialog'))
  expect(dialog.getByText(m.pay_project_gateway_note())).toBeTruthy()
  // The total includes tax: 20,000.00 and 18% of it.
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(2_360_000, 'INR'), gateway: 'Razorpay' }) }))
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  expect(open).toHaveBeenCalledWith(
    'o1',
    shop,
    { gateway: 'razorpay', amount: 2_360_000, currency: 'INR', instalment: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b03' },
    expect.any(String),
  )
  expect(opened[0].prefill).toEqual({ name: 'Asha Sharma', email: 'asha@example.com' })
  const loads = reload.mock.calls.length

  opened[0].handler()
  expect(await dialog.findByText(m.pay_gateway_waiting())).toBeTruthy()
  await vi.advanceTimersByTimeAsync(CONFIRM_EVERY_MS)
  expect(await dialog.findByText(m.pay_project_paid({ amount: formatMoney(2_360_000, 'INR') }))).toBeTruthy()
  expect(read).toHaveBeenCalledWith('o1', order().pid)
  await vi.waitFor(() => expect(reload.mock.calls.length).toBeGreaterThan(loads))
})

/** Opens Add money and pays 5,000 in Razorpay; the clock is a fake one that also runs by itself. */
async function payInBalance(typed = '5000') {
  vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ['setTimeout'] })
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })
  window.history.pushState(null, '', path)
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const amount = dialog.getByLabelText(m.balance_add_label({ currency: 'INR' }))
  await user.clear(amount)
  await user.type(amount, typed)
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  return user
}

test('after money is added, bills are read again too, and once more when auto-pay has run', async () => {
  serve('owner', { wallet: offered() })
  const opened = stubCheckout()
  vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue(order(true))
  const wallet = vi.spyOn(balanceSource, 'wallet')
  const projects = vi.spyOn(projectsSource, 'projects')
  await payInBalance()
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  const before = projects.mock.calls.length
  expect(wallet).toHaveBeenCalledTimes(before)
  opened[0].handler()
  await vi.advanceTimersByTimeAsync(CONFIRM_EVERY_MS)
  await vi.waitFor(() => expect(projects).toHaveBeenCalledTimes(before + 1))
  await vi.advanceTimersByTimeAsync(2_500)
  await vi.waitFor(() => expect(projects).toHaveBeenCalledTimes(before + 2))
  expect(wallet).toHaveBeenCalledTimes(before + 2)
})

test('a balance that cannot be read after the payment leaves the paid message open', async () => {
  serve('owner', { wallet: offered() })
  const opened = stubCheckout()
  vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue(order(true))
  const wallet = vi.spyOn(balanceSource, 'wallet')
  await payInBalance()
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  wallet.mockRejectedValueOnce(new ApiError(503, ''))
  opened[0].handler()
  await vi.advanceTimersByTimeAsync(CONFIRM_EVERY_MS)
  const paid = m.pay_gateway_paid({ amount: formatMoney(500_000, 'INR') })
  expect(await screen.findByText(paid)).toBeTruthy()
  const before = wallet.mock.calls.length
  await vi.advanceTimersByTimeAsync(2_500)
  await vi.waitFor(() => expect(wallet).toHaveBeenCalledTimes(before + 1))
  expect(screen.getByText(paid)).toBeTruthy()
})

test('an amount typed with a decimal comma is paid as typed, and the field is not rewritten', async () => {
  serve('owner', { wallet: offered() })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const amount = dialog.getByLabelText<HTMLInputElement>(m.balance_add_label({ currency: 'INR' }))
  await user.clear(amount)
  await user.type(amount, '1,50')
  expect(amount.value).toBe('1,50')
  expect(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(150, 'INR'), gateway: 'Razorpay' }) })).toBeTruthy()
  await user.clear(amount)
  await user.type(amount, '1.2.3')
  expect(dialog.getByRole<HTMLButtonElement>('button', { name: m.pay() }).disabled).toBe(true)
})

test('a dialog closed while the payment is confirmed still updates the page', async () => {
  serve('owner', { wallet: offered() })
  const opened = stubCheckout()
  vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  const read = vi.spyOn(balanceSource, 'gatewayOrder').mockResolvedValue(order())
  const wallet = vi.spyOn(balanceSource, 'wallet')
  const user = await payInBalance()
  await vi.waitFor(() => expect(opened).toHaveLength(1))
  opened[0].handler()
  expect(await screen.findByText(m.pay_gateway_waiting())).toBeTruthy()
  const before = wallet.mock.calls.length
  await user.keyboard('{Escape}')
  await vi.waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  await vi.waitFor(() => expect(wallet.mock.calls.length).toBeGreaterThan(before))
  await vi.advanceTimersByTimeAsync(2_500)
  const closed = wallet.mock.calls.length
  read.mockResolvedValue(order(true))
  await vi.advanceTimersByTimeAsync(CONFIRM_EVERY_MS)
  await vi.waitFor(() => expect(wallet.mock.calls.length).toBeGreaterThan(closed))
})

test('a dialog closed while the checkout script loads never opens the window', async () => {
  const opened = stubCheckout()
  const controller = new AbortController()
  const waiting = openCheckout(order(), 'Arknox', controller.signal)
  controller.abort()
  await expect(waiting).rejects.toBeInstanceOf(Abandoned)
  expect(opened).toHaveLength(0)
})

test('a bill paid meanwhile says so and the project is read again', async () => {
  const projects = sampleProjects().map((project) => ({ ...project, gateways: ['razorpay'] }))
  serve('owner', { projects })
  stubCheckout()
  vi.spyOn(projectsSource, 'openGatewayOrder').mockRejectedValueOnce(new ApiError(409, '', 'already_paid'))
  const read = vi.spyOn(projectsSource, 'projects')
  window.history.pushState(null, '', `/o/o1/projects/${shop}`)
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const before = read.mock.calls.length
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(2_360_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_already_paid())).toBeTruthy()
  await vi.waitFor(() => expect(read.mock.calls.length).toBeGreaterThan(before))
})

test('an amount typed in Arabic digits is read as the same amount', async () => {
  serve('owner', { wallet: offered() })
  stubCheckout()
  const open = vi.spyOn(balanceSource, 'openGatewayOrder').mockResolvedValue(order())
  await payInBalance('٥٠٠٠')
  await vi.waitFor(() => expect(open).toHaveBeenCalledOnce())
  expect(open.mock.calls[0][1].amount).toBe(500_000)
})

test('a gateway the panel has no checkout for opens no order', async () => {
  const open = vi.fn()
  await expect(payThroughGateway('paypal', open, vi.fn(), 'Arknox', { confirming: vi.fn() })).rejects.toThrow(
    'no checkout for paypal',
  )
  expect(open).not.toHaveBeenCalled()
})

test('a project completed meanwhile says it can no longer be paid online', async () => {
  const projects = sampleProjects().map((project) => ({ ...project, gateways: ['razorpay'] }))
  serve('owner', { projects })
  stubCheckout()
  vi.spyOn(projectsSource, 'openGatewayOrder').mockRejectedValueOnce(new ApiError(409, '', 'project_closed'))
  window.history.pushState(null, '', `/o/o1/projects/${shop}`)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(2_360_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_project_closed())).toBeTruthy()
})

test('a bill a waiting bank transfer reserved says it cannot be paid online now', async () => {
  const projects = sampleProjects().map((project) => ({ ...project, gateways: ['razorpay'] }))
  serve('owner', { projects })
  stubCheckout()
  vi.spyOn(projectsSource, 'openGatewayOrder').mockRejectedValueOnce(new ApiError(409, '', 'transfer_pending'))
  window.history.pushState(null, '', `/o/o1/projects/${shop}`)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(2_360_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_gateway_reserved())).toBeTruthy()
})

test('another amount opens a new order under a new key, and a too large one is refused before asking', async () => {
  serve('owner', { wallet: offered() })
  stubCheckout()
  const open = vi
    .spyOn(balanceSource, 'openGatewayOrder')
    .mockRejectedValueOnce(new ApiError(503, '', 'gateway_unavailable'))
    .mockRejectedValueOnce(new ApiError(409, '', 'idempotency_mismatch'))
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)

  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const field = dialog.getByLabelText(m.balance_add_label({ currency: 'INR' }))
  await user.clear(field)
  await user.type(field, '5000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(500_000, 'INR'), gateway: 'Razorpay' }) }))
  await dialog.findByText(m.pay_gateway_unavailable({ gateway: 'Razorpay' }))
  await user.clear(field)
  await user.type(field, '6000')
  await user.click(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(600_000, 'INR'), gateway: 'Razorpay' }) }))
  expect(await dialog.findByText(m.pay_gateway_changed())).toBeTruthy()
  expect(open.mock.calls[0][2]).not.toBe(open.mock.calls[1][2])

  await user.clear(field)
  await user.type(field, '999999999')
  expect(await dialog.findByText(m.pay_amount_most({ amount: formatMoney(50_000_000, 'INR') }))).toBeTruthy()
  expect(open).toHaveBeenCalledTimes(2)
})
