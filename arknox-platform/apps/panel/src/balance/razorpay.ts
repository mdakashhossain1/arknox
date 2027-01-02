import { stopIfAbandoned } from './abandoned'
import type { GatewayOrder } from './types'

/** Razorpay's own checkout script; the payment happens in its window, never in ours. */
const CHECKOUT = 'https://checkout.razorpay.com/v1/checkout.js'

type CheckoutOptions = {
  key: string
  order_id: string
  amount: number
  currency: string
  name: string
  prefill?: Prefill
  handler: () => void
  modal: { ondismiss: () => void }
}

/** The only things about the client that are sent to Razorpay's window. */
export type Prefill = { name: string; email: string; contact?: string }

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
 * Opens Razorpay's window for `order`, unless `signal` says the dialog closed meanwhile. Answers
 * `done` when Razorpay reports a payment and `closed` when the client closes the window. Only
 * `prefill` (name, email and the saved phone) is given to it; Razorpay asks for the rest.
 */
export async function openCheckout(
  order: GatewayOrder,
  name: string,
  signal?: AbortSignal,
  prefill?: Prefill,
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
      ...(prefill && { prefill }),
      // The browser's word is not proof of payment: the server waits for Razorpay's webhook.
      handler: () => resolve('done'),
      modal: { ondismiss: () => resolve('closed') },
    }).open()
  })
}
