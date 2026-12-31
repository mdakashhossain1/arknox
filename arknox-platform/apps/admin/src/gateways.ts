import cashfree from './assets/payment-brands/cashfree.png'
import razorpay from './assets/payment-brands/razorpay.png'

/** Payment gateways a payment can be recorded under, with their logos, Cashfree first. Both gateways' live settings
 * are read from the API host (Settings › Payments). */
export type GatewayDefinition = {
  id: string
  name: string
  logo: string
}

export const gateways = [
  { id: 'cashfree', name: 'Cashfree', logo: cashfree },
  { id: 'razorpay', name: 'Razorpay', logo: razorpay },
] as const satisfies readonly GatewayDefinition[]

export type GatewayId = (typeof gateways)[number]['id']
