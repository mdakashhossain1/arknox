import cashfree from './assets/payment-brands/cashfree.png'
import razorpay from './assets/payment-brands/razorpay.png'

/** Payment gateways a payment can be recorded under, with their logos. Razorpay's live settings are read from the
 * API host (Settings › Payments); Cashfree stays a method staff can record by hand. */
export type GatewayDefinition = {
  id: string
  name: string
  logo: string
}

export const gateways = [
  { id: 'razorpay', name: 'Razorpay', logo: razorpay },
  { id: 'cashfree', name: 'Cashfree', logo: cashfree },
] as const satisfies readonly GatewayDefinition[]

export type GatewayId = (typeof gateways)[number]['id']
