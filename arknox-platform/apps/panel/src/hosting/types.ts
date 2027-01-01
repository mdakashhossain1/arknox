import type { Payment } from '../projects/types'

export type Period = { year: number; month: number }

export type InvoiceStatus = 'accumulating' | 'pending' | 'unpaid' | 'paid'

/** The bill made here for a finished month; it is an instalment of the site's project. */
export type MonthBill = {
  projectPid: string | undefined
  instalmentPid: string
  /** What is still to pay, with tax, in the site's currency. */
  due: number
  settled: boolean
}

export type InvoiceSummary = {
  period: Period
  status: InvoiceStatus
  bill?: MonthBill
  request_count: number
  base_rent_usd: number
  overage_amount: number
  r2_overage_amount: number
  total_usd: number
}

export type Invoice = InvoiceSummary & {
  paid_at?: string
  free_quota: number
  overage_requests: number
  total_time_ms: number
  avg_response_ms: number
  r2_storage_cost: number
  r2_class_a_cost: number
  r2_class_b_cost: number
  redis_amount: number
  redis_command_cost: number
  redis_storage_cost: number
}

export type Monitor = {
  health: { status: 'healthy' | 'unhealthy'; ping_ms: number | null }
  usage: { request_count: number; total_time_ms: number; avg_response_ms: number }
  daily: { date: string; request_count: number }[]
  current: InvoiceSummary
  invoices: InvoiceSummary[]
}

export type HostingPayment = Payment & { period: Period; exchangeRate: number; taxBasisPoints: number }

export type HostingTransfer = { pid: string; periods: Period[]; amount: number; reference: string }

export type Site = {
  pid: string
  address: string
  monitor: Monitor | null
  currency: string
  localPerUsd: number
  taxBasisPoints: number
  graceDays: number | null
  gateways: string[]
  international: boolean
  payments: HostingPayment[]
  transfers: HostingTransfer[]
  projectPid?: string
  unreachable?: boolean
  cachedAt?: string
}

export interface HostingSource {
  sites: (orgPid: string) => Promise<Site[]>
  site: (orgPid: string, sitePid: string) => Promise<Site>
  invoice: (orgPid: string, sitePid: string, period: Period) => Promise<Invoice>
}
