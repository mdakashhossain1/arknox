import { ApiError } from './types'

const liveRates: Record<string, number> = { USD: 1, INR: 95, EUR: 0.92, GBP: 0.79, AED: 3.6725, SAR: 3.75, JPY: 150, CAD: 1.37, AUD: 1.52, SGD: 1.34 }

export const supportedCurrencies = Object.keys(liveRates)

export const hasRate = (currency: string) => currency in liveRates

export function liveRate(currency: string) {
  const rate = liveRates[currency]
  if (!rate) throw new ApiError('rate_unavailable')
  return rate
}
