import { afterEach, describe, expect, it, vi } from 'vitest'
import { months } from '../hosting/months'
import { hostingSource, toSite, type ApiSite } from '../hosting/source'

const bill = (over: Record<string, unknown> = {}) => ({
  pid: 'bill-pid',
  instalmentPid: 'instalment-pid',
  currency: 'INR',
  amount: 80_750,
  taxRateBp: 1800,
  gross: 95_285,
  paid: 0,
  paidGross: 0,
  rateMicros: 95_000_000,
  ratedAt: '2027-01-01T00:00:00.000Z',
  ...over,
})

const site = (over: Record<string, unknown> = {}): ApiSite => ({
  pid: 'site-pid',
  name: 'Shop',
  host: 'shop.example.com',
  currency: 'INR',
  rateMicros: 95_000_000,
  taxRateBp: 1800,
  graceDays: 5,
  status: 'active',
  projectPid: 'project-pid',
  health: { status: 'healthy', pingMs: 12 },
  usage: { year: 2027, month: 1, requestCount: 1200, avgResponseMs: 90, totalTimeMs: 108_000 },
  daily: [
    { date: '2027-01-01', requestCount: 5 },
    { date: '2027-01-02', requestCount: 9 },
  ],
  current: { year: 2027, month: 1, status: 'accumulating', state: 'not_billed', totalUsd: 700, requestCount: 1200 },
  history: [
    { year: 2026, month: 12, status: 'unpaid', state: 'unpaid', totalUsd: 850, bill: bill() },
    { year: 2026, month: 11, status: 'paid', state: 'paid', totalUsd: 700 },
  ],
  unreachable: false,
  ...over,
}) as ApiSite

afterEach(() => vi.unstubAllGlobals())

describe('toSite', () => {
  it('turns cents into dollars and keeps the chart newest first', () => {
    const mapped = toSite(site())
    expect(mapped.address).toBe('shop.example.com')
    expect(mapped.monitor?.current.total_usd).toBe(7)
    expect(mapped.monitor?.invoices[0].total_usd).toBe(8.5)
    expect(mapped.monitor?.daily.map((day) => day.date)).toEqual(['2027-01-02', '2027-01-01'])
    expect(mapped.localPerUsd).toBe(95)
    expect(mapped.projectPid).toBe('project-pid')
  })

  it('has no monitor when the site never answered', () => {
    const mapped = toSite(site({ health: undefined, usage: undefined, current: undefined, history: [], unreachable: true }))
    expect(mapped.monitor).toBeNull()
    expect(mapped.unreachable).toBe(true)
  })

  it('never carries a secret', () => {
    expect(JSON.stringify(toSite(site())).toLowerCase()).not.toContain('secret')
  })

  it('shows what a bill still costs, with tax, and where to pay it', () => {
    const mapped = toSite(site())
    const december = mapped.monitor!.invoices[0]
    expect(december.bill).toMatchObject({ projectPid: 'project-pid', instalmentPid: 'instalment-pid', due: 95_285 })
    const { payable, owed } = months(mapped)
    expect(payable(december)).toBe(95_285)
    expect(owed.map((invoice) => invoice.period.month)).toEqual([12])
  })

  it('counts a part payment against the bill', () => {
    const mapped = toSite(
      site({
        history: [
          {
            year: 2026,
            month: 12,
            status: 'unpaid',
            state: 'partly_paid',
            totalUsd: 850,
            bill: bill({ paid: 40_000, paidGross: 47_200, paidAt: '2027-01-03T00:00:00.000Z' }),
          },
        ],
      }),
    )
    expect(mapped.payments).toHaveLength(1)
    expect(mapped.payments[0].charged.amount).toBe(47_200)
    const december = mapped.monitor!.invoices[0]
    expect(months(mapped).payable(december)).toBe(95_285 - 47_200)
  })

  it('treats a month paid here but not yet marked on the site as confirming', () => {
    const mapped = toSite(
      site({
        history: [
          {
            year: 2026,
            month: 12,
            status: 'unpaid',
            state: 'paid',
            totalUsd: 850,
            bill: bill({ paid: 80_750, paidGross: 95_285, paidAt: '2027-01-03T00:00:00.000Z' }),
          },
        ],
      }),
    )
    const { confirming, owed } = months(mapped)
    expect(confirming({ year: 2026, month: 12 })).toBe(true)
    expect(owed).toHaveLength(0)
  })
})

describe('hostingSource', () => {
  it('asks the organization and site endpoints, and reads the month in full', async () => {
    const calls: string[] = []
    vi.stubGlobal(
      'fetch',
      vi.fn(async (url: string) => {
        calls.push(url)
        const body = url.includes('/invoice?')
          ? {
              year: 2026,
              month: 12,
              status: 'unpaid',
              totalUsd: 850,
              baseRentUsd: 700,
              requestCount: 300_000,
              freeQuota: 100_000,
              overageRequests: 200_000,
              overageUsd: 150,
              totalTimeMs: 1,
              avgResponseMs: 2,
              storageUsd: 0,
              storageCostUsd: 0,
              classAUsd: 0,
              classBUsd: 0,
              cacheUsd: 0,
              cacheCommandsUsd: 0,
              cacheStorageUsd: 0,
            }
          : site()
        return new Response(JSON.stringify(body), { status: 200, headers: { 'content-type': 'application/json' } })
      }),
    )
    const found = await hostingSource.site('org-pid', 'site-pid')
    expect(found.pid).toBe('site-pid')
    const invoice = await hostingSource.invoice('org-pid', 'site-pid', { year: 2026, month: 12 })
    expect(invoice.total_usd).toBe(8.5)
    expect(invoice.base_rent_usd).toBe(7)
    expect(calls[0]).toContain('/organizations/org-pid/hosting/site-pid')
    expect(calls[1]).toContain('/hosting/site-pid/invoice?year=2026&month=12')
  })
})
