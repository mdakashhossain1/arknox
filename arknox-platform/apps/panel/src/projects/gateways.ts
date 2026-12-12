import cashfree from '../assets/brands/cashfree.png'
import razorpay from '../assets/brands/razorpay.png'

export type Gateway = {
  name: string
  logo: string
  currencies: 'any' | string[]
  domestic: boolean
  international: boolean
}

export const gateways: Record<string, Gateway> = {
  razorpay: { name: 'Razorpay', logo: razorpay, currencies: 'any', domestic: true, international: true },
  cashfree: { name: 'Cashfree', logo: cashfree, currencies: 'any', domestic: true, international: true },
}

type Charge = { currency: string; international: boolean }

export const offeredGateways = (order: string[], { currency, international }: Charge, registry = gateways) =>
  order.filter((key) => {
    const gateway = registry[key]
    if (!gateway) return false
    const takesCurrency = gateway.currencies === 'any' || gateway.currencies.includes(currency)
    return takesCurrency && (international ? gateway.international : gateway.domestic)
  })
