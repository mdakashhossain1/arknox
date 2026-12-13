import { currencyDigits } from '../format'
import { taxOn } from '../projects/totals'
import { periodKey } from './period'
import type { HostingPayment, InvoiceSummary, Site } from './types'

export type Line = {
  balance: number
  received: number
  byBalance: number
  extra: number
  owed: boolean
  confirming: boolean
}

const cents = (usd: number) => Math.round(usd * 100)

function fullCharge(usdCents: number, { exchangeRate, taxBasisPoints, charged }: HostingPayment) {
  const local = Math.round((usdCents / 100) * exchangeRate * 10 ** currencyDigits(charged.currency))
  return local + taxOn(local, taxBasisPoints)
}

const covers = (local: number, { exchangeRate, taxBasisPoints, charged }: HostingPayment) => {
  const usd = local / 10 ** currencyDigits(charged.currency) / (exchangeRate * (1 + taxBasisPoints / 10_000))
  return Math.floor(usd * 100 + 1e-6)
}

export function settle(site: Site, past: InvoiceSummary[]) {
  const lines = new Map<string, Line>()
  const credits = new Map<HostingPayment, number>()
  const extras = new Map<HostingPayment, number>()

  for (const invoice of past) {
    const key = periodKey(invoice.period)
    const payments = site.payments
      .filter((payment) => periodKey(payment.period) === key)
      .sort((a, b) => a.at.localeCompare(b.at))
    if (invoice.status === 'paid' && !payments.length) continue

    let balance = cents(invoice.total_usd)
    for (const payment of payments) {
      const full = fullCharge(balance, payment)
      const received = payment.charged.amount
      if (received >= full) {
        credits.set(payment, balance)
        if (received > full) extras.set(payment, received - full)
        balance = 0
      } else {
        const part = Math.min(balance - 1, covers(received, payment))
        credits.set(payment, part)
        balance -= part
      }
    }

    const total = (list: HostingPayment[], of: (payment: HostingPayment) => number) =>
      list.reduce((sum, payment) => sum + of(payment), 0)
    lines.set(key, {
      balance,
      received: total(payments, (payment) => payment.charged.amount),
      byBalance: total(
        payments.filter((payment) => payment.method === 'balance'),
        (payment) => payment.charged.amount,
      ),
      extra: total(payments, (payment) => extras.get(payment) ?? 0),
      owed: balance > 0,
      confirming: balance === 0 && invoice.status !== 'paid',
    })
  }

  return { lines, credits, extras }
}
