import cashfree from './assets/payment-brands/cashfree.png'
import razorpay from './assets/payment-brands/razorpay.png'
import { m } from './paraglide/messages'

export type GatewayDefinition = {
  id: string
  name: string
  logo: string
  domestic: boolean
  international: boolean
  currencies: 'any' | readonly string[]
  fields: readonly { key: string; label: () => string }[]
}

const keys = [
  { key: 'keyId', label: () => m.gateway_key_id() },
  { key: 'keySecret', label: () => m.gateway_key_secret() },
]

export const gateways = [
  { id: 'razorpay', name: 'Razorpay', logo: razorpay, domestic: true, international: true, currencies: 'any', fields: keys },
  { id: 'cashfree', name: 'Cashfree', logo: cashfree, domestic: true, international: true, currencies: 'any', fields: keys },
] as const satisfies readonly GatewayDefinition[]

export type GatewayId = (typeof gateways)[number]['id']
