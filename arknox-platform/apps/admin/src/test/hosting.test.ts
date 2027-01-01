import { describe, expect, it } from 'vitest'
import { billingOf, connectionOf, dueBy, hostingApi, isOwed, owedOn, summarize, unconfirmed, type HostingMonth, type HostingSite } from '../data/hosting'

const bill = (over: Partial<NonNullable<HostingMonth['bill']>> = {}): NonNullable<HostingMonth['bill']> => ({
  pid: 'b',
  instalmentPid: 'i',
  currency: 'INR',
  amount: 1000,
  taxRateBp: 1800,
  gross: 1180,
  paid: 0,
  paidGross: 0,
  usd: 1000,
  rateMicros: 1_000_000,
  rateSource: 'test',
  ratedAt: '2027-01-01T00:00:00Z',
  ...over,
})

const month = (over: Partial<HostingMonth> = {}): HostingMonth => ({ year: 2026, month: 12, status: 'unpaid', state: 'unpaid', totalUsd: 1000, bill: bill(), ...over })

const site = (history: HostingMonth[], over: Partial<HostingSite> = {}): HostingSite => ({
  pid: 's',
  name: 'Shop',
  host: 'shop.example.com',
  url: 'https://shop.example.com',
  client: { pid: 'c', name: 'Client', email: 'c@example.com', customer: true },
  currency: 'INR',
  rateMicros: 2_000_000,
  taxRateBp: 1800,
  graceDays: 5,
  status: 'active',
  daily: [],
  history,
  unreachable: false,
  cachedAt: '2027-01-01T00:00:00Z',
  health: { status: 'healthy' },
  billingFrom: '2026-12-01',
  differences: [],
  ...over,
})

describe('hosting data', () => {
  it('gives a month five grace days after it ends', () => {
    expect(dueBy({ year: 2026, month: 12 }, 5)).toBe('2027-01-05')
  })

  it('owes what the bill still lacks, or an estimate while there is no bill', () => {
    const open = site([month({ bill: bill({ paidGross: 500 }), state: 'partly_paid' }), month({ month: 11, bill: undefined, state: 'not_billed', totalUsd: 100 })])
    expect(owedOn(open, open.history[0]!)).toBe(680)
    expect(owedOn(open, open.history[1]!)).toBe(Math.round(100 * 2 * 1.18))
  })

  it('is stopped once the oldest owed month is past its grace', () => {
    const behind = site([month()])
    expect(billingOf(behind, '2027-01-03')).toMatchObject({ state: 'grace', daysLeft: 2, months: 1, amount: 1180 })
    expect(billingOf(behind, '2027-01-06')).toMatchObject({ state: 'stopped' })
    expect(billingOf(site([month({ status: 'paid', state: 'paid' })]), '2027-02-01')).toEqual({ state: 'clear' })
  })

  it('does not count a month paid here as owed, and flags it until the site is told', () => {
    const paidHere = month({ state: 'paid', bill: bill({ paidGross: 1180 }) })
    expect(isOwed(paidHere)).toBe(false)
    expect(unconfirmed(site([paidHere]))).toHaveLength(1)
    expect(unconfirmed(site([month({ state: 'paid', bill: bill({ paidGross: 1180, remotePaidAt: '2027-01-02T00:00:00Z' }) })]))).toHaveLength(0)
  })

  it('reads a site that never answered as unreachable', () => {
    expect(connectionOf(site([], { cachedAt: undefined, health: undefined }))).toBe('unreachable')
    expect(connectionOf(site([], { health: { status: 'unhealthy' } }))).toBe('unhealthy')
    expect(connectionOf(site([]))).toBe('healthy')
  })

  it('summarizes what is unpaid and what differs', () => {
    const summary = summarize(site([month()], { differences: [{ year: 2026, month: 12, kind: 'paid_there_no_bill' }] }))
    expect(summary).toMatchObject({ host: 'shop.example.com', unpaid: 1180, differences: 1, unconfirmed: 0 })
  })

  it('never asks the API for a secret back', async () => {
    const calls: { url: string; body?: string }[] = []
    const original = globalThis.fetch
    globalThis.fetch = (async (url: string, init?: RequestInit) => {
      calls.push({ url, body: init?.body as string | undefined })
      return new Response(JSON.stringify({ pid: 'new' }), { status: 200, headers: { 'content-type': 'application/json' } })
    }) as typeof fetch
    try {
      await hostingApi.assignSite({ clientPid: 'c', name: 'Shop', monitorUrl: 'https://shop.example.com', secret: 'token', currency: 'INR' })
      await hostingApi.replaceSiteSecret('new', 'token-2')
    } finally {
      globalThis.fetch = original
    }
    expect(calls[0]!.url).toContain('/api/v1/admin/hosting')
    expect(calls[1]!.url).toContain('/hosting/new/secret')
  })
})
