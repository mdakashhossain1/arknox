import { Abandoned, stopIfAbandoned } from './abandoned'
import { openCashfreeCheckout } from './cashfree'
import { openCheckout, type Prefill } from './razorpay'
import { balanceSource } from './source'
import type { BalanceSource, GatewayOrder, NewGatewayOrder } from './types'

export { Abandoned }

/** The gateways the panel can open a checkout for; any other is shown as coming soon. */
export const hasCheckout = (gateway: string) => gateway === 'razorpay' || gateway === 'cashfree'

/** How often and how long to ask the server whether the gateway has confirmed the payment. */
export const CONFIRM_EVERY_MS = 3_000
export const CONFIRM_FOR_MS = 60_000

/** `pending`: the payment may still finish outside the window (a UPI app, a redirect). */
export type CheckoutResult = 'done' | 'pending' | 'closed'

/** Opens the window of the gateway that opened `order`. */
export const openGatewayCheckout = (
  order: GatewayOrder,
  name: string,
  signal?: AbortSignal,
  prefill?: Prefill,
): Promise<CheckoutResult> =>
  order.gateway === 'cashfree' ? openCashfreeCheckout(order, signal) : openCheckout(order, name, signal, prefill)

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
  checkout?: typeof openGatewayCheckout
  wait?: typeof pause
  /**
   * Aborted when the dialog closes: no window opens after that. A window already open is
   * followed to the end, because the client may still pay in it.
   */
  signal?: AbortSignal
  /** The signed-in person's name and email, so the gateway does not ask for them again. */
  prefill?: Prefill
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
  { confirming, checkout = openGatewayCheckout, wait = pause, signal, prefill }: Steps,
): Promise<GatewayOutcome> {
  if (!hasCheckout(gateway)) throw new Error(`no checkout for ${gateway}`)
  const order = await open()
  if (order.paid) return 'paid'
  stopIfAbandoned(signal)
  const status = () => read(order.pid)
  if ((await checkout(order, name, signal, prefill)) === 'closed') {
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
