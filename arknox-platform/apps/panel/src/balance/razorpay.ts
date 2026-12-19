import { balanceSource } from './source'
import type { BalanceSource, GatewayOrder, NewGatewayOrder } from './types'

/** Razorpay's own checkout script; the payment happens in its window, never in ours. */
const CHECKOUT = 'https://checkout.razorpay.com/v1/checkout.js'
/** How often and how long to ask the server whether Razorpay has confirmed the payment. */
export const CONFIRM_EVERY_MS = 3_000
export const CONFIRM_FOR_MS = 60_000

type CheckoutOptions = {
  key: string
  order_id: string
  amount: number
  currency: string
  name: string
  handler: () => void
  modal: { ondismiss: () => void }
}

type Checkout = { open: () => void }

declare global {
  interface Window {
    Razorpay?: new (options: CheckoutOptions) => Checkout
  }
}

let loading: Promise<void> | undefined

/** Adds Razorpay's checkout script once. A failed load can be tried again. */
export function loadCheckout(): Promise<void> {
  if (window.Razorpay) return Promise.resolve()
  loading ??= new Promise<void>((resolve, reject) => {
    const script = document.createElement('script')
    script.src = CHECKOUT
    script.async = true
    script.onload = () => resolve()
    script.onerror = () => {
      loading = undefined
      script.remove()
      reject(new Error('Razorpay checkout did not load'))
    }
    document.head.append(script)
  })
  return loading
}

/**
 * Opens Razorpay's window for `order`. Answers `done` when Razorpay reports a payment and
 * `closed` when the client closes the window. Nothing about the client is prefilled; Razorpay
 * asks for what it needs.
 */
export async function openCheckout(order: GatewayOrder, name: string): Promise<'done' | 'closed'> {
  await loadCheckout()
  const Razorpay = window.Razorpay
  if (!Razorpay) throw new Error('Razorpay checkout is missing')
  return new Promise((resolve) => {
    new Razorpay({
      key: order.keyId,
      order_id: order.order,
      amount: order.amount,
      currency: order.currency,
      name,
      // The browser's word is not proof of payment: the server waits for Razorpay's webhook.
      handler: () => resolve('done'),
      modal: { ondismiss: () => resolve('closed') },
    }).open()
  })
}

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms))

/** Asks the server until the order is paid, for at most `CONFIRM_FOR_MS`. */
export async function waitForPaid(read: () => Promise<GatewayOrder>, wait = pause): Promise<'paid' | 'slow'> {
  for (let waited = 0; waited < CONFIRM_FOR_MS; waited += CONFIRM_EVERY_MS) {
    await wait(CONFIRM_EVERY_MS)
    const order = await read().catch(() => undefined)
    if (order?.paid) return 'paid'
  }
  return 'slow'
}

export type GatewayOutcome = 'paid' | 'slow' | 'closed'

type Steps = {
  /** Called once Razorpay reports a payment and the server is being asked to confirm it. */
  confirming: () => void
  source?: Pick<BalanceSource, 'openGatewayOrder' | 'gatewayOrder'>
  checkout?: typeof openCheckout
  wait?: typeof pause
}

/** Adds money through a gateway: opens the order, Razorpay's window, then waits for the server. */
export async function addThroughGateway(
  orgPid: string,
  request: NewGatewayOrder,
  key: string,
  name: string,
  { confirming, source = balanceSource, checkout = openCheckout, wait = pause }: Steps,
): Promise<GatewayOutcome> {
  if (request.gateway !== 'razorpay') throw new Error(`no checkout for ${request.gateway}`)
  const order = await source.openGatewayOrder(orgPid, request, key)
  if (order.paid) return 'paid'
  if ((await checkout(order, name)) === 'closed') return 'closed'
  confirming()
  return waitForPaid(() => source.gatewayOrder(orgPid, order.pid), wait)
}
