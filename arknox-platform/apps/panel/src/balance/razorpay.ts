import { Abandoned, stopIfAbandoned } from './abandoned'
import { openCashfreeCheckout } from './cashfree'
import { balanceSource } from './source'
import type { BalanceSource, GatewayOrder, NewGatewayOrder } from './types'

export { Abandoned }

/** The gateways the panel can open a checkout for; any other is shown as coming soon. */
export const hasCheckout = (gateway: string) => gateway === 'razorpay' || gateway === 'cashfree'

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
    const failed = () => {
      loading = undefined
      script.remove()
      reject(new Error('Razorpay checkout did not load'))
    }
    // A script that loads without defining the checkout (a blocker, say) can be tried again.
    script.onload = () => (window.Razorpay ? resolve() : failed())
    script.onerror = failed
    document.head.append(script)
  })
  return loading
}

/**
 * Opens Razorpay's window for `order`, unless `signal` says the dialog closed meanwhile. Answers `done` when Razorpay reports a payment and
 * `closed` when the client closes the window. Nothing about the client is prefilled; Razorpay
 * asks for what it needs.
 */
export async function openCheckout(
  order: GatewayOrder,
  name: string,
  signal?: AbortSignal,
): Promise<'done' | 'closed'> {
  await loadCheckout()
  stopIfAbandoned(signal)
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

/** Opens the window of the gateway that opened `order`. */
export const openGatewayCheckout: typeof openCheckout = (order, name, signal) =>
  order.gateway === 'cashfree' ? openCashfreeCheckout(order, name, signal) : openCheckout(order, name, signal)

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
  /** Called once the gateway reports a payment and the server is being asked to confirm it. */
  confirming: () => void
  checkout?: typeof openCheckout
  wait?: typeof pause
  /**
   * Aborted when the dialog closes: no window opens after that. A window already open is
   * followed to the end, because the client may still pay in it.
   */
  signal?: AbortSignal
}

/**
 * Pays an order through a gateway: opens it with `open`, then the gateway's window, then asks
 * `read` until the server confirms it.
 */
export async function payThroughGateway(
  gateway: string,
  open: () => Promise<GatewayOrder>,
  read: (pid: string) => Promise<GatewayOrder>,
  name: string,
  { confirming, checkout = openGatewayCheckout, wait = pause, signal }: Steps,
): Promise<GatewayOutcome> {
  if (!hasCheckout(gateway)) throw new Error(`no checkout for ${gateway}`)
  const order = await open()
  if (order.paid) return 'paid'
  stopIfAbandoned(signal)
  const status = () => read(order.pid)
  if ((await checkout(order, name, signal)) === 'closed') {
    // Some ways to pay (a UPI app, say) finish before the window reports it; ask once.
    const now = await status().catch(() => undefined)
    return now?.paid ? 'paid' : 'closed'
  }
  confirming()
  return waitForPaid(status, wait)
}

/** Adds money through a gateway: opens the order, the gateway's window, then waits for the server. */
export function addThroughGateway(
  orgPid: string,
  request: NewGatewayOrder,
  key: string,
  name: string,
  { source = balanceSource, ...steps }: Steps & { source?: Pick<BalanceSource, 'openGatewayOrder' | 'gatewayOrder'> },
): Promise<GatewayOutcome> {
  return payThroughGateway(
    request.gateway,
    () => source.openGatewayOrder(orgPid, request, key),
    (pid) => source.gatewayOrder(orgPid, pid),
    name,
    steps,
  )
}
