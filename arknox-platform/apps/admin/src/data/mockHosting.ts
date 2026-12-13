import {
  allocate,
  balanceOf,
  charge,
  coveredUsd,
  hostingTotals,
  isDue,
  pendingTransferFor,
  samePeriod,
  type HostingApi,
  type HostingInvoice,
  type HostingPayment,
  type HostingSite,
  type Cover,
  type Period,
  type HostingTransfer,
  type SiteConnection,
} from './hosting'
import type { Money } from './balance'
import type { BalanceBook } from './mockBalance'
import { today } from './projectMath'
import { hasRate, liveRate } from './rates'
import { ApiError, type AuditAction, type Client } from './types'

type Context = {
  book: BalanceBook
  approvedAmount(claimed: number, received?: number, code?: string): number
  reply<T>(value: () => T, read?: boolean): Promise<T>
  uuid(): string
  now: number
  scenario(): string | null
  clients: Client[]
  actor(): string
  taxRate(): number
  log(entry: { action: AuditAction; target: string; organization?: { pid: string; name: string }; amount?: Money; claimed?: Money }): void
}

type Seed = {
  client: number
  url: string
  connection: SiteConnection
  syncedDaysAgo: number
  requests: number
  months: number
  unpaid: number[]
  waiting?: number
  redis?: boolean
  currency: string
  fromBalance?: boolean
}

const seeds: Seed[] = [
  { client: 0, url: 'https://shop.ashastudio.example/arknox-monitor', connection: 'healthy', syncedDaysAgo: 0, requests: 184_200, months: 6, unpaid: [1], redis: true, currency: 'INR' },
  { client: 0, url: 'https://blog.ashastudio.example/arknox-monitor', connection: 'healthy', syncedDaysAgo: 0, requests: 22_400, months: 4, unpaid: [], waiting: 1, currency: 'INR' },
  { client: 1, url: 'https://app.northwind.example/arknox-monitor', connection: 'unreachable', syncedDaysAgo: 2, requests: 96_800, months: 5, unpaid: [2], waiting: 1, redis: true, currency: 'EUR', fromBalance: true },
  { client: 2, url: 'https://portal.client.example/arknox-monitor', connection: 'unhealthy', syncedDaysAgo: 0, requests: 41_500, months: 3, unpaid: [1, 2], currency: 'AED' },
  { client: 3, url: 'https://new.client.example/arknox-monitor', connection: 'healthy', syncedDaysAgo: 0, requests: 0, months: 0, unpaid: [], currency: 'USD' },
]

const freeQuota = 50_000

export function hostingApi(context: Context): HostingApi {
  const { book, reply, uuid, now, scenario, clients } = context
  const day = 86_400_000
  const stamp = (daysAgo: number) => new Date(now - daysAgo * day).toISOString()

  let receipt = 2000
  const graceDays = scenario() === 'grace' ? new Date(now).getDate() + 3 : 5

  function invoiceFor(seed: Seed, back: number): HostingInvoice {
    const today = new Date(now)
    const when = new Date(today.getFullYear(), today.getMonth() - back, 1)
    const share = back === 0 ? today.getDate() / 30 : 1 - (back % 3) * 0.12
    const requestCount = Math.round(seed.requests * share)
    const overageRequests = Math.max(0, requestCount - freeQuota)
    const overageAmount = Math.round(overageRequests * 0.02)
    const r2Storage = seed.redis ? 120 : 0
    const r2ClassA = seed.redis ? 45 : 0
    const r2ClassB = seed.redis ? 18 : 0
    const redisCommand = seed.redis ? 96 : 0
    const redisStorage = seed.redis ? 25 : 0
    const base = 700
    const status = back === 0 ? 'accumulating' : seed.unpaid.includes(back) || seed.waiting === back ? (back === 1 ? 'pending' : 'unpaid') : 'paid'
    const total = base + overageAmount + r2Storage + r2ClassA + r2ClassB + redisCommand + redisStorage
    return {
      year: when.getFullYear(),
      month: when.getMonth() + 1,
      status,
      paidAt: status === 'paid' ? stamp(back * 30 - 6) : undefined,
      total,
      baseRent: base,
      requestCount,
      freeQuota,
      overageRequests,
      overageAmount,
      totalTimeMs: requestCount * 118,
      avgResponseMs: requestCount ? 118 : 0,
      r2Overage: r2Storage + r2ClassA + r2ClassB,
      r2Storage,
      r2ClassA,
      r2ClassB,
      redisAmount: redisCommand + redisStorage,
      redisCommand,
      redisStorage,
    }
  }

  function payment(
    bills: Cover[],
    { currency, rate, taxRate }: { currency: string; rate: number; taxRate: number },
    input: Pick<HostingPayment, 'date' | 'method' | 'reference' | 'by'> & { received?: number },
  ): HostingPayment {
    const { received, ...details } = input
    const full = bills.reduce((total, bill) => total + charge(bill.amount, currency, rate, taxRate).total, 0)
    const amount = received ?? full
    const { covers, usd, expected, extra, localTax } = allocate(bills, amount, currency, rate, taxRate)
    return {
      pid: uuid(),
      number: `HST-${++receipt}`,
      amount: usd,
      covers,
      localTax,
      taxRate,
      charged: { amount, expected, currency, rate },
      extra,
      ...details,
    }
  }

  const billFor = (site: HostingSite, invoice: HostingInvoice): Cover => ({
    year: invoice.year,
    month: invoice.month,
    amount: balanceOf(site, invoice),
  })

  const terms = (currency: string, rate = liveRate(currency)) => ({ currency, rate, taxRate: context.taxRate() })

  const sites: HostingSite[] = seeds.map((seed) => {
    const invoices = Array.from({ length: seed.months }, (_, back) => invoiceFor(seed, back))
    const recorded = invoices.filter((invoice, back) => back > 0 && (seed.waiting === back || (invoice.status === 'paid' && back < 4)))
    return {
      pid: uuid(),
      client: clients[seed.client % clients.length]!,
      url: seed.url,
      token: { set: true, updatedAt: stamp(60) },
      currency: 'USD',
      graceDays,
      clientCurrency: seed.currency,
      connection: seed.connection,
      pingMs: seed.connection === 'unreachable' ? undefined : seed.connection === 'unhealthy' ? 1840 : 92,
      syncedAt: stamp(seed.syncedDaysAgo),
      daily: seed.requests
        ? Array.from({ length: 30 }, (_, index) => ({
            date: stamp(29 - index + seed.syncedDaysAgo).slice(0, 10),
            requestCount: Math.round((seed.requests / 30) * (0.7 + ((index * 7) % 11) / 16)),
          }))
        : [],
      r2: seed.requests ? { storageGbUsed: seed.redis ? 18.4 : 2.1, withinFreeTier: !seed.redis } : undefined,
      redis: seed.redis
        ? { enabled: true, commandsUsed: 482_000, total: 121, commandCost: 96, peakGbUsed: 0.24, storageCost: 25 }
        : seed.requests
          ? { enabled: false, commandsUsed: 0, total: 0, commandCost: 0, peakGbUsed: 0, storageCost: 0 }
          : undefined,
      invoices,
      transfers: [],
      payments: recorded.map((invoice, index) =>
        payment([{ year: invoice.year, month: invoice.month, amount: invoice.total }], terms(seed.currency, liveRate(seed.currency) * (1 - index * 0.004)), {
          date: stamp(index * 30 + 5).slice(0, 10),
          method: index % 2 ? 'bank_transfer' : 'razorpay',
          reference: index % 2 ? `UTR ${55120 + index}` : `pay_${8213 + index}`,
          by: context.actor(),
        }),
      ),
    }
  })

  const oldestDue = (site: HostingSite) =>
    site.invoices.filter((invoice) => isDue(invoice) && balanceOf(site, invoice) > 0).sort((a, b) => a.year - b.year || a.month - b.month)

  function submitted(site: HostingSite, reference: string, daysAgo: number): HostingTransfer {
    const owed = oldestDue(site)
    const { currency, rate, taxRate } = terms(site.clientCurrency)
    return {
      pid: uuid(),
      periods: owed.map(({ year, month }) => ({ year, month })),
      amount: owed.reduce((total, invoice) => total + charge(balanceOf(site, invoice), currency, rate, taxRate).total, 0),
      currency,
      rate,
      taxRate,
      reference,
      submittedAt: stamp(daysAgo),
      status: 'pending',
    }
  }

  const [, , northwind, portal] = sites
  portal!.transfers.push(submitted(portal!, 'TT-90417-AE', 0.3))
  northwind!.transfers.push({
    ...submitted(northwind!, 'SEPA 771204', 12),
    status: 'rejected',
    reason: 'The amount did not reach our account.',
    decidedBy: context.actor(),
    decidedAt: stamp(11),
  })

  const visible = () => (scenario() === 'empty' ? [] : sites)

  function checkToken(site: HostingSite, url: string, token?: string) {
    if (new URL(url).origin !== new URL(site.url).origin && !token) throw new ApiError('token_required')
  }

  function find(pid: string) {
    const site = sites.find((item) => item.pid === pid)
    if (!site) throw new ApiError('not_found')
    return site
  }

  function log(site: HostingSite, action: AuditAction, money?: { amount?: Money; claimed?: Money }) {
    const organization = site.client.customer ? { pid: site.client.pid, name: site.client.name } : undefined
    context.log({ action, target: new URL(site.url).host, organization, ...money })
  }

  function markPaid(site: HostingSite, period: Period) {
    const invoice = site.invoices.find((item) => samePeriod(item, period))
    if (!invoice || coveredUsd(site, invoice) < invoice.total || site.connection === 'unreachable') return false
    invoice.status = 'paid'
    invoice.paidAt = new Date().toISOString()
    return true
  }

  function settle(site: HostingSite, record: HostingPayment) {
    site.payments.push(record)
    record.covers.forEach((cover) => markPaid(site, cover))
    if (record.extra > 0) {
      book.post(site.client.pid, { kind: 'extra', currency: record.charged.currency, amount: record.extra, subject: new URL(site.url).host, by: record.by })
      book.settle(site.client.pid)
    }
  }

  function payFromBalance(site: HostingSite, invoice: HostingInvoice) {
    const client = site.client.pid
    for (const { currency, amount } of book.held(client)) {
      if (amount <= 0 || !hasRate(currency) || balanceOf(site, invoice) === 0) continue
      const used = Math.min(amount, charge(balanceOf(site, invoice), currency, liveRate(currency), context.taxRate()).total)
      const record = payment([billFor(site, invoice)], terms(currency), { date: today(), method: 'balance', by: '', received: used })
      if (record.amount <= 0) continue
      site.payments.push(record)
      book.post(client, { kind: 'hosting', currency, amount: -used, subject: new URL(site.url).host, period: { year: invoice.year, month: invoice.month } })
      markPaid(site, invoice)
    }
  }

  book.addBills((client) =>
    sites
      .filter((site) => site.client.pid === client)
      .flatMap((site) =>
        oldestDue(site)
          .filter((invoice) => !pendingTransferFor(site, invoice))
          .map((invoice) => ({
            on: new Date(Date.UTC(invoice.year, invoice.month, 1)).toISOString().slice(0, 10),
            kind: 'hosting' as const,
            pay: () => payFromBalance(site, invoice),
          })),
      ),
  )

  const funded = sites[seeds.findIndex((seed) => seed.fromBalance)]!
  const spent = funded.payments[0]!
  const period = { year: spent.covers[0]!.year, month: spent.covers[0]!.month }
  const { currency } = spent.charged
  Object.assign(spent, { method: 'balance', reference: undefined, by: '' })
  book.post(funded.client.pid, { at: `${spent.date}T08:00:00.000Z`, kind: 'deposit', currency, amount: spent.charged.amount + 15_000, subject: 'SEPA 640118' })
  book.post(funded.client.pid, { at: `${spent.date}T09:00:00.000Z`, kind: 'hosting', currency, amount: -spent.charged.amount, subject: new URL(funded.url).host, period })
  book.setAutoPay(funded.client.pid, { hosting: false, projects: true })

  return {
    hostingSites: () =>
      reply(
        () =>
          visible().map((site) => ({
            pid: site.pid,
            url: site.url,
            currency: site.currency,
            connection: site.connection,
            syncedAt: site.syncedAt,
            client: site.client.name,
            ...hostingTotals(site),
            balance: book.held(site.client.pid).filter((item) => item.amount > 0),
          })),
        true,
      ),

    hostingSite: (pid) => reply(() => ({
      ...structuredClone(find(pid)),
      taxRate: context.taxRate(),
      balance: book.held(find(pid).client.pid).filter((item) => item.amount > 0),
    }), true),

    testConnection: ({ pid, url, token }) =>
      reply(() => {
        if (pid) checkToken(find(pid), url, token)
        if (new URL(url).hostname.startsWith('down.')) throw new ApiError('network')
        return { status: 'healthy' as const, pingMs: 92 }
      }),

    saveSite: ({ pid, clientPid, url, token }) =>
      reply(() => {
        const reachable = !new URL(url).hostname.startsWith('down.')
        const secret = token ? { set: true, updatedAt: new Date().toISOString() } : undefined
        if (pid) {
          const site = find(pid)
          checkToken(site, url, token)
          Object.assign(site, { url, token: secret ?? site.token, connection: reachable ? 'healthy' : 'unreachable' })
          if (reachable) Object.assign(site, { syncedAt: new Date().toISOString(), pingMs: 92 })
          log(site, 'site_updated')
          return site.pid
        }
        const client = clients.find((item) => item.pid === clientPid)
        if (!client || !secret) throw new ApiError('not_found')
        const site: HostingSite = {
          pid: uuid(),
          client,
          url,
          token: secret,
          currency: 'USD',
          graceDays,
          clientCurrency: 'USD',
          connection: reachable ? 'healthy' : 'unreachable',
          pingMs: reachable ? 92 : undefined,
          syncedAt: reachable ? new Date().toISOString() : undefined,
          daily: [],
          invoices: [],
          payments: [],
          transfers: [],
        }
        sites.unshift(site)
        log(site, 'site_added')
        return site.pid
      }),

    syncSite: (pid) =>
      reply(() => {
        const site = find(pid)
        if (site.connection === 'unreachable') throw new ApiError('network')
        site.syncedAt = new Date().toISOString()
        book.settle(site.client.pid)
      }),

    exchangeRate: (currency) => reply(() => liveRate(currency), true),

    recordHostingPayment: (pid, input) =>
      reply(() => {
        const site = find(pid)
        const invoice = site.invoices.find((item) => samePeriod(item, input))
        if (!invoice || !isDue(invoice)) throw new ApiError('not_payable')
        if (balanceOf(site, invoice) === 0) throw new ApiError('already_paid')
        if (pendingTransferFor(site, invoice)) throw new ApiError('transfer_pending')
        if (!Number.isInteger(input.received) || input.received <= 0) throw new ApiError('invalid_amount')
        if (input.method !== 'cash' && !input.reference) throw new ApiError('reference_required')
        const record = payment([billFor(site, invoice)], terms(input.currency), {
          date: input.date,
          method: input.method,
          reference: input.reference || undefined,
          by: context.actor(),
          received: input.received,
        })
        log(site, 'payment_recorded', { amount: { currency: input.currency, amount: input.received } })
        settle(site, record)
      }),

    hostingTransfers: () =>
      reply(
        () => visible().flatMap((site) => site.transfers.map((transfer) => ({ ...transfer, sitePid: site.pid, url: site.url, client: site.client.name }))),
        true,
      ),

    decideHostingTransfer: (pid, decision, reason, received, code) =>
      reply(() => {
        const site = sites.find((item) => item.transfers.some((transfer) => transfer.pid === pid))
        const transfer = site?.transfers.find((item) => item.pid === pid)
        if (!site || !transfer) throw new ApiError('not_found')
        if (transfer.status !== 'pending') throw new ApiError('not_pending')
        const amount = decision === 'approved' ? context.approvedAmount(transfer.amount, received, code) : undefined
        if (amount) {
          const bills = transfer.periods
            .map((period) => site.invoices.find((item) => samePeriod(item, period)))
            .filter((invoice) => invoice !== undefined && isDue(invoice) && balanceOf(site, invoice) > 0)
            .map((invoice) => billFor(site, invoice!))
            .sort((a, b) => a.year - b.year || a.month - b.month)
          if (bills.length === 0) throw new ApiError('already_paid')
          settle(
            site,
            payment(bills, transfer, {
              date: transfer.submittedAt.slice(0, 10),
              method: 'bank_transfer',
              reference: transfer.reference,
              by: context.actor(),
              received: amount,
            }),
          )
        }
        Object.assign(transfer, { status: decision, received: amount, reason, decidedBy: context.actor(), decidedAt: new Date().toISOString() })
        log(site, decision === 'approved' ? 'transfer_approved' : 'transfer_rejected', {
          amount: amount ? { currency: transfer.currency, amount } : undefined,
          claimed: { currency: transfer.currency, amount: transfer.amount },
        })
        book.settle(site.client.pid)
      }),

    retryMarkPaid: (pid, period) =>
      reply(() => {
        const site = find(pid)
        log(site, 'mark_paid_retried')
        if (!markPaid(site, period)) throw new ApiError('network')
      }),
  }
}
