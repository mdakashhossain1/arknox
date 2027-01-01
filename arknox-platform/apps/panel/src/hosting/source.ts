import { api } from '../api'
import type { HostingPayment, HostingSource, Invoice, InvoiceSummary, Period, Site } from './types'

type ApiBill = {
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
  rateMicros: number
  ratedAt: string
}

type ApiMonth = {
  year: number
  month: number
  status: string
  state: 'not_billed' | 'unpaid' | 'partly_paid' | 'paid' | 'removed'
  totalUsd: number
  baseRentUsd?: number
  overageUsd?: number
  storageUsd?: number
  requestCount?: number
  bill?: ApiBill
}

export type ApiSite = {
  pid: string
  name: string
  host: string
  currency: string
  rateMicros?: number
  taxRateBp: number
  graceDays: number
  status: string
  projectPid?: string
  health?: { status: string; pingMs?: number }
  usage?: { year: number; month: number; requestCount: number; avgResponseMs?: number; totalTimeMs?: number }
  daily: { date: string; requestCount: number }[]
  current?: ApiMonth
  history: ApiMonth[]
  cachedAt?: string
  unreachable: boolean
}

type ApiInvoice = {
  year: number
  month: number
  status: string
  paidAt?: string
  totalUsd: number
  baseRentUsd: number
  requestCount: number
  freeQuota: number
  overageRequests: number
  overageUsd: number
  totalTimeMs: number
  avgResponseMs: number
  storageUsd: number
  storageCostUsd: number
  classAUsd: number
  classBUsd: number
  cacheUsd: number
  cacheCommandsUsd: number
  cacheStorageUsd: number
}

const dollars = (cents: number | undefined) => (cents ?? 0) / 100
const perUsd = (micros: number) => micros / 1_000_000
const statuses = ['accumulating', 'pending', 'unpaid', 'paid'] as const

function summary(month: ApiMonth, projectPid?: string): InvoiceSummary {
  const status = statuses.find((known) => known === month.status) ?? 'pending'
  const { bill } = month
  return {
    period: { year: month.year, month: month.month },
    status,
    request_count: month.requestCount ?? 0,
    base_rent_usd: dollars(month.baseRentUsd),
    overage_amount: dollars(month.overageUsd),
    r2_overage_amount: dollars(month.storageUsd),
    total_usd: dollars(month.totalUsd),
    bill: bill && {
      projectPid,
      instalmentPid: bill.instalmentPid,
      due: Math.max(0, bill.gross - bill.paidGross),
      settled: month.state === 'paid',
    },
  }
}

function payments(months: ApiMonth[]): HostingPayment[] {
  return months.flatMap(({ year, month, bill }) =>
    bill && bill.paidGross > 0
      ? [
          {
            period: { year, month },
            exchangeRate: perUsd(bill.rateMicros),
            taxBasisPoints: bill.taxRateBp,
            at: bill.paidAt ?? bill.ratedAt,
            method: 'other',
            charged: { amount: bill.paidGross, currency: bill.currency },
          },
        ]
      : [],
  )
}

export function toSite(site: ApiSite): Site {
  const billed = site.history.find((month) => month.bill)?.bill
  const invoices = site.history.map((month) => summary(month, site.projectPid))
  const now = new Date()
  const current = summary(
    site.current ?? {
      year: site.usage?.year ?? now.getUTCFullYear(),
      month: site.usage?.month ?? now.getUTCMonth() + 1,
      status: 'accumulating',
      state: 'not_billed',
      totalUsd: 0,
    },
  )
  const reachable = !!(site.health || site.usage || site.history.length)
  return {
    pid: site.pid,
    address: site.host,
    monitor: reachable
      ? {
          health: {
            status: site.health?.status === 'healthy' ? 'healthy' : 'unhealthy',
            ping_ms: site.health?.pingMs ?? null,
          },
          usage: {
            request_count: site.usage?.requestCount ?? 0,
            total_time_ms: site.usage?.totalTimeMs ?? 0,
            avg_response_ms: site.usage?.avgResponseMs ?? 0,
          },
          daily: [...site.daily].reverse().map((day) => ({ date: day.date, request_count: day.requestCount })),
          current,
          invoices,
        }
      : null,
    currency: site.currency,
    localPerUsd: perUsd(site.rateMicros ?? billed?.rateMicros ?? 0),
    taxBasisPoints: site.taxRateBp,
    graceDays: site.graceDays,
    gateways: [],
    international: false,
    payments: payments(site.history),
    transfers: [],
    projectPid: site.projectPid,
    unreachable: site.unreachable,
    cachedAt: site.cachedAt,
  }
}

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}/hosting`

export const hostingSource: HostingSource = {
  sites: async (orgPid) => (await api<ApiSite[]>(base(orgPid))).map(toSite),
  site: async (orgPid, sitePid) => toSite(await api<ApiSite>(`${base(orgPid)}/${encodeURIComponent(sitePid)}`)),
  invoice: async (orgPid, sitePid, { year, month }: Period) => {
    const found = await api<ApiInvoice>(
      `${base(orgPid)}/${encodeURIComponent(sitePid)}/invoice?year=${year}&month=${month}`,
    )
    const invoice: Invoice = {
      period: { year: found.year, month: found.month },
      status: statuses.find((known) => known === found.status) ?? 'pending',
      paid_at: found.paidAt,
      request_count: found.requestCount,
      free_quota: found.freeQuota,
      overage_requests: found.overageRequests,
      base_rent_usd: dollars(found.baseRentUsd),
      overage_amount: dollars(found.overageUsd),
      total_time_ms: found.totalTimeMs,
      avg_response_ms: found.avgResponseMs,
      r2_overage_amount: dollars(found.storageUsd),
      r2_storage_cost: dollars(found.storageCostUsd),
      r2_class_a_cost: dollars(found.classAUsd),
      r2_class_b_cost: dollars(found.classBUsd),
      redis_amount: dollars(found.cacheUsd),
      redis_command_cost: dollars(found.cacheCommandsUsd),
      redis_storage_cost: dollars(found.cacheStorageUsd),
      total_usd: dollars(found.totalUsd),
    }
    return invoice
  },
}
