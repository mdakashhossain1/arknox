import type { BankAccount } from '../projects/types'
import type { HostingPayment, HostingSource, Invoice, InvoiceStatus, Monitor, Period, Site } from './types'

const cents = (value: number) => Math.round(value * 100) / 100

function monthsAgo(ago: number) {
  const now = new Date()
  const date = new Date(Date.UTC(now.getFullYear(), now.getMonth() - ago))
  return { year: date.getUTCFullYear(), month: date.getUTCMonth() + 1 }
}

const dayAfter = ({ year, month }: Period) => new Date(Date.UTC(year, month, 3, 8)).toISOString()

type Seed = {
  ago: number
  status: InvoiceStatus
  requests: number
  files?: [storage: number, classA: number, classB: number]
  redis?: [commands: number, storage: number]
}

function invoice({ ago, status, requests, files = [0, 0, 0], redis = [0, 0] }: Seed): Invoice {
  const period = monthsAgo(ago)
  const free_quota = 100_000
  const base_rent_usd = 7
  const overage_requests = Math.max(0, requests - free_quota)
  const overage_amount = cents(overage_requests * 0.0002)
  const r2_overage_amount = cents(files[0] + files[1] + files[2])
  const redis_amount = cents(redis[0] + redis[1])
  return {
    period,
    status,
    paid_at: status === 'paid' ? dayAfter(period) : undefined,
    request_count: requests,
    free_quota,
    overage_requests,
    base_rent_usd,
    overage_amount,
    total_time_ms: requests * 184,
    avg_response_ms: 184,
    r2_overage_amount,
    r2_storage_cost: files[0],
    r2_class_a_cost: files[1],
    r2_class_b_cost: files[2],
    redis_amount,
    redis_command_cost: redis[0],
    redis_storage_cost: redis[1],
    total_usd: cents(base_rent_usd + overage_amount + r2_overage_amount + redis_amount),
  }
}

const daily = (base: number) =>
  Array.from({ length: 30 }, (_, index) => ({
    date: new Date(Date.now() - index * 86_400_000).toISOString().slice(0, 10),
    request_count: base + ((index * 977) % 4100),
  }))

const shop = '4b8e1f02-6a3d-4c59-9e71-2d5f8a0c3b11'
const booking = '9c2d7a45-1e8f-4b36-a0d4-7f3b6c9e5a22'
const archive = 'd1f6b3c8-5a27-4e90-8b4c-0e9a2d7f1c33'
const blog = '6a0c9e52-3f71-4d8b-bc25-81e4d7a9f604'

const bills: Record<string, Invoice[]> = {
  [shop]: [
    invoice({ ago: 0, status: 'accumulating', requests: 182_400, files: [0.7, 0.3, 0.2], redis: [0.6, 0.25] }),
    invoice({ ago: 1, status: 'pending', requests: 341_200, files: [0.9, 0.4, 0.3], redis: [1.1, 0.25] }),
    invoice({ ago: 2, status: 'unpaid', requests: 265_000, files: [0.8, 0.3, 0.2], redis: [0.9, 0.25] }),
    invoice({ ago: 3, status: 'paid', requests: 190_000 }),
    invoice({ ago: 4, status: 'paid', requests: 88_000 }),
  ],
  [booking]: [
    invoice({ ago: 0, status: 'accumulating', requests: 42_900 }),
    invoice({ ago: 1, status: 'pending', requests: 118_500 }),
    invoice({ ago: 2, status: 'paid', requests: 97_300 }),
    invoice({ ago: 3, status: 'unpaid', requests: 150_000 }),
  ],
  [blog]: [
    invoice({ ago: 0, status: 'accumulating', requests: 30_000 }),
    invoice({ ago: 1, status: 'paid', requests: 64_000 }),
  ],
}

function monitor(pid: string, health: Monitor['health'], base: number): Monitor {
  const [current, ...invoices] = bills[pid]
  return {
    health,
    usage: {
      request_count: current.request_count,
      total_time_ms: current.total_time_ms,
      avg_response_ms: current.avg_response_ms,
    },
    daily: daily(base),
    current,
    invoices,
  }
}

const terms = {
  currency: 'INR',
  localPerUsd: 95,
  taxBasisPoints: 1800,
  gateways: ['cashfree', 'razorpay'],
  international: false,
  transfers: [],
}

function record(ago: number, received: number, exchangeRate: number, method: string) {
  const period = monthsAgo(ago)
  return {
    period,
    exchangeRate,
    taxBasisPoints: terms.taxBasisPoints,
    at: dayAfter(period),
    method,
    charged: { amount: received, currency: terms.currency },
  }
}

let sites: Site[] = [
  {
    ...terms,
    pid: shop,
    address: 'shop.example.com',
    monitor: monitor(shop, { status: 'healthy', ping_ms: 142 }, 12_000),
    graceDays: 5,
    payments: [
      record(3, 275_530, 93.4, 'razorpay'),
      record(2, 200_000, 94.1, 'bank_transfer'),
      { ...record(1, 320_000, 95, 'balance'), at: dayAfter(monthsAgo(1)) },
    ],
  },
  {
    ...terms,
    pid: booking,
    address: 'booking.example.org',
    monitor: monitor(booking, { status: 'healthy', ping_ms: 210 }, 1_400),
    graceDays: new Date().getDate() + 6,
    payments: [record(2, 77_727, 94.1, 'bank_transfer'), record(3, 187_360, 93.4, 'razorpay')],
  },
  {
    ...terms,
    pid: archive,
    address: 'archive.example.net',
    monitor: null,
    graceDays: 5,
    payments: [record(2, 77_727, 94.1, 'cashfree')],
  },
  {
    ...terms,
    pid: blog,
    address: 'blog.example.com',
    monitor: monitor(blog, { status: 'healthy', ping_ms: 96 }, 600),
    graceDays: 5,
    payments: [record(1, 180_000, 94.1, 'razorpay')],
  },
]

export function recordPayment(sitePid: string, payment: HostingPayment) {
  sites = sites.map((site) => (site.pid === sitePid ? { ...site, payments: [...site.payments, payment] } : site))
}

/** The sample sites exist in development and demo builds only (`VITE_SAMPLE_DATA=true` keeps them in a production build). */
export const showSamples = () => !import.meta.env.PROD || import.meta.env.VITE_SAMPLE_DATA === 'true'

export const hostingSource: HostingSource = {
  sites: async () => (showSamples() ? sites : []),
  invoice: async (_orgPid, sitePid, { year, month }) => {
    const found = bills[sitePid]?.find((item) => item.period.year === year && item.period.month === month)
    if (!found) throw new Error('unknown_invoice')
    return found
  },
  submitTransfer: async (_orgPid, sitePid, transfer) => {
    const added = { pid: crypto.randomUUID(), ...transfer }
    sites = sites.map((site) => (site.pid === sitePid ? { ...site, transfers: [...site.transfers, added] } : site))
  },
}

// Hosting is still sample data, so its bank transfer shows sample account details.
export const sampleBankAccount = async (): Promise<BankAccount> => bankAccount

const bankAccount: BankAccount = {
  on: true,
  transfers: true,
  holder: 'Sample Company (not a real account)',
  bankName: 'Example Bank (sample)',
  accountNumber: '000000000000',
  ifsc: 'XXXX0000000',
  upiId: 'sample@example',
  swift: 'XXXXXXXX',
  instructions:
    '<p><strong>Sample details.</strong> Do not send money to this account.</p><ul><li>Put your reference on the transfer.</li><li><a href="https://example.com/bank-transfer">How transfers work</a></li></ul>',
}
