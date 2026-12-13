import type { Money } from './balance'
import { minorUnits, taxOf, today } from './projectMath'
import type { Client, PaymentMethod, Secret } from './types'

export type SiteConnection = 'healthy' | 'unhealthy' | 'unreachable'
export type HostingInvoiceStatus = 'accumulating' | 'pending' | 'unpaid' | 'paid'
export type Period = { year: number; month: number }

export type HostingInvoice = Period & {
  status: HostingInvoiceStatus
  paidAt?: string
  total: number
  baseRent: number
  requestCount: number
  freeQuota: number
  overageRequests: number
  overageAmount: number
  totalTimeMs: number
  avgResponseMs: number
  r2Overage: number
  r2Storage: number
  r2ClassA: number
  r2ClassB: number
  redisAmount: number
  redisCommand: number
  redisStorage: number
}

export type Cover = Period & { amount: number }

export type HostingPayment = {
  covers: Cover[]
  pid: string
  number: string
  date: string
  amount: number
  localTax: number
  taxRate: number
  method: PaymentMethod
  reference?: string
  by: string
  charged: { amount: number; expected: number; currency: string; rate: number }
  extra: number
}

export type HostingTransfer = {
  pid: string
  periods: Period[]
  amount: number
  currency: string
  rate: number
  taxRate: number
  reference: string
  submittedAt: string
  status: 'pending' | 'approved' | 'rejected'
  received?: number
  reason?: string
  decidedBy?: string
  decidedAt?: string
}

export type HostingTransferRow = HostingTransfer & { sitePid: string; url: string; client: string }

export type HostingSite = {
  pid: string
  client: Client
  url: string
  token: Secret
  currency: string
  graceDays: number
  clientCurrency: string
  connection: SiteConnection
  pingMs?: number
  syncedAt?: string
  daily: { date: string; requestCount: number }[]
  r2?: { storageGbUsed: number; withinFreeTier: boolean }
  redis?: { enabled: boolean; commandsUsed: number; total: number; commandCost: number; peakGbUsed: number; storageCost: number }
  invoices: HostingInvoice[]
  payments: HostingPayment[]
  transfers: HostingTransfer[]
}

export type HostingSiteView = HostingSite & { taxRate: number; balance: Money[] }

export type SiteSummary = Pick<HostingSite, 'pid' | 'url' | 'currency' | 'connection' | 'syncedAt'> & {
  client: string
  running: number
  unpaid: number
  received: number
  unconfirmed: number
  unrecorded: number
  partPaid: number
  balance: Money[]
  awaiting: number
  billing: Billing
}

export type Billing =
  | { state: 'clear' }
  | { state: 'grace' | 'stopped'; dueBy: string; daysLeft: number; months: number; amount: number }

export type SiteInput = { pid?: string; clientPid: string; url: string; token?: string }
export type HostingPaymentInput = Period & {
  method: PaymentMethod
  date: string
  reference: string
  currency: string
  received: number
}

export interface HostingApi {
  hostingSites(): Promise<SiteSummary[]>
  hostingSite(pid: string): Promise<HostingSiteView>
  testConnection(input: { pid?: string; url: string; token?: string }): Promise<{ status: SiteConnection; pingMs: number }>
  saveSite(input: SiteInput): Promise<string>
  syncSite(pid: string): Promise<void>
  exchangeRate(currency: string): Promise<number>
  recordHostingPayment(pid: string, input: HostingPaymentInput): Promise<void>
  retryMarkPaid(pid: string, period: Period): Promise<void>
  hostingTransfers(): Promise<HostingTransferRow[]>
  decideHostingTransfer(pid: string, decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string): Promise<void>
}

export const convert = (amount: number, from: string, to: string, rate: number) => Math.round((amount / minorUnits(from)) * rate * minorUnits(to))

export function charge(usd: number, currency: string, rate: number, taxRate: number) {
  const local = convert(usd, 'USD', currency, rate)
  const tax = taxOf(local, taxRate)
  return { local, tax, total: local + tax }
}

export const samePeriod = (a: Period, b: Period) => a.year === b.year && a.month === b.month

export const pendingTransferFor = (site: HostingSite, invoice: Period) =>
  site.transfers.find((transfer) => transfer.status === 'pending' && transfer.periods.some((period) => samePeriod(period, invoice)))

export const isDue = (invoice: HostingInvoice) => invoice.status === 'pending' || invoice.status === 'unpaid'

export const dueBy = (period: Period, graceDays: number) => new Date(Date.UTC(period.year, period.month, graceDays)).toISOString().slice(0, 10)

const sum = (items: { total: number }[]) => items.reduce((total, item) => total + item.total, 0)

export const coveredUsd = (site: HostingSite, period: Period) =>
  site.payments.reduce((total, payment) => total + payment.covers.reduce((part, cover) => part + (samePeriod(cover, period) ? cover.amount : 0), 0), 0)

export const balanceOf = (site: HostingSite, invoice: HostingInvoice) =>
  invoice.status === 'paid' ? 0 : Math.max(0, invoice.total - coveredUsd(site, invoice))

export const isPartPaid = (site: HostingSite, invoice: HostingInvoice) => coveredUsd(site, invoice) > 0 && balanceOf(site, invoice) > 0

export const unconfirmedMonths = (site: HostingSite) =>
  site.invoices.filter((invoice) => invoice.status !== 'paid' && coveredUsd(site, invoice) > 0 && balanceOf(site, invoice) === 0)

export function allocate(bills: Cover[], received: number, currency: string, rate: number, taxRate: number) {
  const usdFor = (local: number) => Math.floor((local / minorUnits(currency) / rate / (1 + taxRate / 10_000)) * minorUnits('USD') + 1e-6)
  const covers: Cover[] = []
  let left = received
  let expected = 0
  let tax = 0
  for (const bill of bills) {
    const full = charge(bill.amount, currency, rate, taxRate)
    expected += full.total
    if (left >= full.total) {
      covers.push(bill)
      left -= full.total
      tax += full.tax
    } else if (left > 0) {
      covers.push({ ...bill, amount: Math.min(usdFor(left), bill.amount - 1) })
      left = 0
    }
  }
  const usd = covers.reduce((total, cover) => total + cover.amount, 0)
  const applied = received - left
  const localTax = applied === expected ? tax : applied - Math.round((applied * 10_000) / (10_000 + taxRate))
  return { covers, usd, expected, extra: left, short: Math.max(0, expected - received), localTax }
}

export function billingOf(site: HostingSite): Billing {
  const due = site.invoices.filter(isDue)
  if (due.length === 0) return { state: 'clear' }
  const first = due.map((invoice) => dueBy(invoice, site.graceDays)).sort()[0]!
  const daysLeft = Math.round((Date.parse(first) - Date.parse(today())) / 86_400_000)
  return {
    state: daysLeft >= 0 ? 'grace' : 'stopped',
    dueBy: first,
    daysLeft: Math.max(0, daysLeft),
    months: due.length,
    amount: due.reduce((total, invoice) => total + balanceOf(site, invoice), 0),
  }
}

export function hostingTotals(site: HostingSite) {
  return {
    running: sum(site.invoices.filter((invoice) => invoice.status === 'accumulating')),
    unpaid: site.invoices.filter(isDue).reduce((total, invoice) => total + balanceOf(site, invoice), 0),
    received: site.payments.reduce((total, payment) => total + payment.amount, 0),
    partPaid: site.invoices.filter((invoice) => isPartPaid(site, invoice)).length,
    unconfirmed: unconfirmedMonths(site).length,
    unrecorded: site.invoices.filter((invoice) => invoice.status === 'paid' && coveredUsd(site, invoice) === 0).length,
    awaiting: site.transfers.filter((transfer) => transfer.status === 'pending').length,
    billing: billingOf(site),
  }
}
