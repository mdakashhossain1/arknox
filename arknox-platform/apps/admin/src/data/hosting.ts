import { minorUnits, taxOf, today } from './projectMath'
import { request } from './staffApi'
import type { Client } from './types'

// Hosted sites and their bills on the real API (docs/specs/hosting.md). The monitor keeps the
// invoices; a bill made here is an instalment of the site's project.

export type SiteConnection = 'healthy' | 'unhealthy' | 'unreachable'
export type HostingInvoiceStatus = 'accumulating' | 'pending' | 'unpaid' | 'paid' | 'other'
export type Period = { year: number; month: number }
export type HostingState = 'not_billed' | 'unpaid' | 'partly_paid' | 'paid' | 'removed'
export const siteStatuses = ['active', 'paused'] as const
export type SiteStatus = (typeof siteStatuses)[number]
export type DifferenceKind = 'paid_here_unpaid_there' | 'paid_there_unpaid_here' | 'paid_there_no_bill'

export type HostingBill = {
  pid: string
  instalmentPid: string
  currency: string
  amount: number
  taxRateBp: number
  gross: number
  paid: number
  paidGross: number
  paidAt?: string
  dueOn?: string
  usd: number
  rateMicros: number
  rateSource: string
  ratedAt: string
  remotePaidAt?: string
  mismatch?: DifferenceKind
}

export type HostingMonth = Period & {
  status: HostingInvoiceStatus
  state: HostingState
  totalUsd: number
  baseRentUsd?: number
  overageUsd?: number
  storageUsd?: number
  requestCount?: number
  bill?: HostingBill
}

export type HostingSite = {
  pid: string
  name: string
  host: string
  url: string
  client: Client
  currency: string
  rateMicros?: number
  taxRateBp: number
  graceDays: number
  status: SiteStatus
  projectPid?: string
  health?: { status: 'healthy' | 'unhealthy' | 'unknown'; pingMs?: number }
  usage?: { year: number; month: number; requestCount: number; avgResponseMs?: number; totalTimeMs?: number }
  daily: { date: string; requestCount: number }[]
  current?: HostingMonth
  history: HostingMonth[]
  cachedAt?: string
  unreachable: boolean
  billingFrom: string
  reconciledAt?: string
  differences: (Period & { kind: DifferenceKind })[]
}

export type NewSite = { clientPid: string; name: string; monitorUrl: string; secret: string; currency: string; billingFrom?: string }
export type SiteEdit = { name: string; monitorUrl: string; status: SiteStatus; secret?: string }

export type Billing =
  | { state: 'clear' }
  | { state: 'grace' | 'stopped'; dueBy: string; daysLeft: number; months: number; amount: number }

export const convert = (amount: number, from: string, to: string, rate: number) => Math.round((amount / minorUnits(from)) * rate * minorUnits(to))

export function charge(usd: number, currency: string, rate: number, taxRate: number) {
  const local = convert(usd, 'USD', currency, rate)
  const tax = taxOf(local, taxRate)
  return { local, tax, total: local + tax }
}

export const samePeriod = (a: Period, b: Period) => a.year === b.year && a.month === b.month

export const periodKey = ({ year, month }: Period) => `${year}-${String(month).padStart(2, '0')}`

/** The last day a month may be paid: the grace days of the month after it. */
export const dueBy = (period: Period, graceDays: number) => new Date(Date.UTC(period.year, period.month, graceDays)).toISOString().slice(0, 10)

export function connectionOf(site: Pick<HostingSite, 'health' | 'unreachable' | 'cachedAt'>): SiteConnection {
  if (site.unreachable || (!site.health && !site.cachedAt)) return 'unreachable'
  return site.health?.status === 'healthy' ? 'healthy' : 'unhealthy'
}

/** What a month still costs with tax: its bill, or an estimate at today's rate while it has none. */
export function owedOn(site: HostingSite, month: HostingMonth) {
  if (month.bill) return Math.max(0, month.bill.gross - month.bill.paidGross)
  if (!site.rateMicros) return 0
  const { total } = charge(month.totalUsd, site.currency, site.rateMicros / 1_000_000, site.taxRateBp)
  return total
}

/** A month the site still shows as unpaid and that was not paid in full here. */
export const isOwed = (month: HostingMonth) => (month.status === 'unpaid' || month.status === 'pending') && month.state !== 'paid'

export function billingOf(site: HostingSite, now = today()): Billing {
  const owed = site.history.filter(isOwed)
  const oldest = [...owed].sort((a, b) => periodKey(a).localeCompare(periodKey(b)))[0]
  if (!oldest) return { state: 'clear' }
  const by = dueBy(oldest, site.graceDays)
  const daysLeft = Math.round((Date.parse(by) - Date.parse(now)) / 86_400_000)
  return {
    state: by < now ? 'stopped' : 'grace',
    dueBy: by,
    daysLeft: Math.max(0, daysLeft),
    months: owed.length,
    amount: owed.reduce((sum, month) => sum + owedOn(site, month), 0),
  }
}

/** Months paid here that the site has not been told about yet. */
export const unconfirmed = (site: HostingSite) =>
  site.history.filter((month) => month.bill && month.state === 'paid' && !month.bill.remotePaidAt && month.status !== 'paid')

export type SiteSummary = {
  pid: string
  host: string
  client: string
  currency: string
  status: SiteStatus
  connection: SiteConnection
  syncedAt?: string
  runningUsd: number
  unpaid: number
  partPaid: number
  unconfirmed: number
  differences: number
  billing: Billing
}

export function summarize(site: HostingSite): SiteSummary {
  const owed = site.history.filter(isOwed)
  return {
    pid: site.pid,
    host: site.host,
    client: site.client.name,
    currency: site.currency,
    status: site.status,
    connection: connectionOf(site),
    syncedAt: site.cachedAt,
    runningUsd: site.current?.totalUsd ?? 0,
    unpaid: owed.reduce((sum, month) => sum + owedOn(site, month), 0),
    partPaid: owed.filter((month) => month.state === 'partly_paid').length,
    unconfirmed: unconfirmed(site).length,
    differences: site.differences.length,
    billing: billingOf(site),
  }
}

type Wire = Omit<HostingSite, 'url' | 'status' | 'billingFrom'> & {
  monitorUrl?: string
  status: string
  billingFrom?: string
}

const enc = encodeURIComponent
const one = (pid: string) => `/hosting/${enc(pid)}`

function site(wire: Wire): HostingSite {
  return {
    ...wire,
    url: wire.monitorUrl ?? '',
    status: wire.status === 'paused' ? 'paused' : 'active',
    billingFrom: wire.billingFrom ?? '',
    differences: wire.differences ?? [],
  }
}

export const hostingApi = {
  hostingSites: async (clientPid?: string) => {
    const query = clientPid ? `?client=${enc(clientPid)}` : ''
    return (await request<Wire[]>('GET', `/hosting${query}`)).map(site)
  },
  hostingSite: async (pid: string) => site(await request<Wire>('GET', one(pid))),
  assignSite: async (input: NewSite) => (await request<{ pid: string }>('POST', '/hosting', input)).pid,
  saveSite: async (pid: string, input: SiteEdit) => void (await request('PATCH', one(pid), input)),
  replaceSiteSecret: async (pid: string, secret: string) => void (await request('PUT', `${one(pid)}/secret`, { secret })),
  removeSite: async (pid: string) => void (await request('DELETE', one(pid))),
  refreshSite: async (pid: string) => site(await request<Wire>('POST', `${one(pid)}/refresh`, {})),
}
