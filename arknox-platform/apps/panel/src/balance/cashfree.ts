import { stopIfAbandoned } from './abandoned'
import type { GatewayOrder } from './types'

/** Cashfree's own checkout script; the payment happens in its window, never in ours. */
const CHECKOUT = 'https://sdk.cashfree.com/js/v3/cashfree.js'

type Mode = 'sandbox' | 'production'

type Result = { error?: unknown; redirect?: boolean; paymentDetails?: unknown }

type Checkout = { checkout: (options: { paymentSessionId: string; redirectTarget: '_modal' }) => Promise<Result> }

declare global {
  interface Window {
    Cashfree?: (options: { mode: Mode }) => Checkout
  }
}

let loading: Promise<void> | undefined

/** Adds Cashfree's checkout script once. A failed load can be tried again. */
export function loadCashfree(): Promise<void> {
  if (window.Cashfree) return Promise.resolve()
  loading ??= new Promise<void>((resolve, reject) => {
    const script = document.createElement('script')
    script.src = CHECKOUT
    script.async = true
    const failed = () => {
      loading = undefined
      script.remove()
      reject(new Error('Cashfree checkout did not load'))
    }
    script.onload = () => (window.Cashfree ? resolve() : failed())
    script.onerror = failed
    document.head.append(script)
  })
  return loading
}

const isMode = (mode: string | undefined): mode is Mode => mode === 'sandbox' || mode === 'production'

/**
 * Opens Cashfree's window for `order`, unless `signal` says the dialog closed meanwhile. Answers
 * `done` when Cashfree reports a finished attempt and `closed` when the client closes the window
 * or the attempt failed. Either way the server's webhook decides whether money arrived.
 */
export async function openCashfreeCheckout(
  order: GatewayOrder,
  _name: string,
  signal?: AbortSignal,
): Promise<'done' | 'closed'> {
  const { session, mode } = order
  if (!session || !isMode(mode)) throw new Error('Cashfree order has no checkout session')
  await loadCashfree()
  stopIfAbandoned(signal)
  const Cashfree = window.Cashfree
  if (!Cashfree) throw new Error('Cashfree checkout is missing')
  const result = await Cashfree({ mode }).checkout({ paymentSessionId: session, redirectTarget: '_modal' })
  return result.paymentDetails && !result.error ? 'done' : 'closed'
}
