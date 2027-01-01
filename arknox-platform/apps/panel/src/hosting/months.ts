import { currencyDigits } from '../format'
import { taxOn, today } from '../projects/totals'
import { settle } from './ledger'
import { periodKey } from './period'
import type { MonthBill, Period, Site } from './types'

type Billing = Pick<Site, 'currency' | 'localPerUsd'>

export { periodKey }

export const toMinor = (value: number, currency: string) => Math.round(value * 10 ** currencyDigits(currency))

export const toLocal = (usd: number, { currency, localPerUsd }: Billing) => toMinor(usd * localPerUsd, currency)

export const lastGraceDay = ({ year, month }: Period, graceDays: number) =>
  new Date(Date.UTC(year, month, graceDays)).toISOString().slice(0, 10)

const daysBetween = (from: string, to: string) => Math.round((Date.parse(to) - Date.parse(from)) / 86_400_000)

export function months(site: Site, now = today()) {
  const past = [...(site.monitor?.invoices ?? [])].sort((a, b) => periodKey(b.period).localeCompare(periodKey(a.period)))
  const { lines, credits, extras } = settle(site, past)
  const line = (period: Period) => lines.get(periodKey(period))
  type Month = { period: Period; total_usd: number; bill?: MonthBill }
  const amount = (invoice: Month) => {
    const balance = line(invoice.period)?.balance
    return balance === undefined ? toLocal(invoice.total_usd, site) : toLocal(balance / 100, site)
  }
  const withTax = (value: number) => value + taxOn(value, site.taxBasisPoints)
  const payable = (invoice: Month) => (invoice.bill ? invoice.bill.due : withTax(amount(invoice)))
  const owed = past.filter((invoice) => line(invoice.period)?.owed)
  const sum = (invoices: typeof owed, of = amount) => invoices.reduce((total, invoice) => total + of(invoice), 0)
  const usd = (invoices: typeof owed) => invoices.reduce((total, invoice) => total + (line(invoice.period)?.balance ?? 0), 0)
  const waiting = (period: Period) =>
    site.transfers.some((item) => item.periods.some((other) => periodKey(other) === periodKey(period)))
  const { graceDays } = site
  const overdue = (period: Period) => graceDays !== null && lastGraceDay(period, graceDays) < now
  const oldest = owed.at(-1)
  const dueBy = oldest && graceDays !== null ? lastGraceDay(oldest.period, graceDays) : undefined
  const unsent = owed.filter((invoice) => !waiting(invoice.period))
  const recorded = new Set(site.payments.map((payment) => periodKey(payment.period)))
  const received = [
    ...site.payments.map((payment) => ({
      period: payment.period,
      ...payment.charged,
      payment,
      creditedUsd: credits.get(payment) ?? 0,
      extra: extras.get(payment) ?? 0,
    })),
    ...past
      .filter((invoice) => invoice.status === 'paid' && !recorded.has(periodKey(invoice.period)))
      .map((invoice) => ({
        period: invoice.period,
        amount: toMinor(invoice.total_usd, 'USD'),
        currency: 'USD',
        payment: undefined,
        creditedUsd: 0,
        extra: 0,
      })),
  ].sort((a, b) => periodKey(b.period).localeCompare(periodKey(a.period)))

  return {
    past,
    line,
    amount,
    payable,
    usd,
    owed,
    pending: sum(owed, payable),
    unsent: { periods: unsent.map((invoice) => invoice.period), amount: sum(unsent), total: sum(unsent, payable), amountUsd: usd(unsent) },
    waiting,
    confirming: (period: Period) => !!line(period)?.confirming,
    overdue,
    stopped: owed.some((invoice) => overdue(invoice.period)),
    due: dueBy && dueBy >= now ? { by: dueBy, daysLeft: daysBetween(now, dueBy) } : undefined,
    received,
  }
}
