import { lastGraceDay, months } from '../hosting/months'
import type { Period, Site } from '../hosting/types'
import { taxOn, totals } from '../projects/totals'
import type { Project } from '../projects/types'
import type { AutoPay, Money, Wallet } from './types'

export type Bill = {
  key: string
  kind: keyof AutoPay
  target: string
  period?: Period
  currency: string
  on: string
  need: number
  covered: number
  auto: boolean
  onHold?: boolean
}

export const available = ({ balances }: Pick<Wallet, 'balances'>, currency: string) =>
  balances.find((balance) => balance.currency === currency)?.amount ?? 0

/**
 * What the balance is expected to pay, oldest first. Each bill is paid only from the balance
 * in its own currency: the server converts nothing until it has a fresh exchange rate.
 * `now` is the server's billing day (`Wallet.billingDay`), never the browser's date.
 */
export function forecast(wallet: Wallet, sites: Site[], projects: Project[], now: string): Bill[] {
  const hosting = sites.flatMap((site) => {
    const running = site.monitor?.current
    if (!running) return []
    const { owed, waiting, payable } = months(site, now)
    const auto = wallet.autoPay.hosting
    const currency = site.currency
    const overdue = owed
      .filter((invoice) => auto && !waiting(invoice.period))
      .map((invoice) => ({
        key: `${site.pid} ${invoice.period.year}-${invoice.period.month}`,
        kind: 'hosting' as const,
        target: site.pid,
        period: invoice.period,
        currency,
        on: lastGraceDay(invoice.period, 1),
        need: payable(invoice),
        auto,
      }))
    const next = { key: site.pid, kind: 'hosting' as const, target: site.pid, period: running.period, currency }
    return [...overdue, { ...next, on: lastGraceDay(running.period, 1), need: payable(running), auto }]
  })

  const instalments = projects.flatMap((project) => {
    const onHold = project.status === 'on_hold'
    const auto = wallet.autoPay.projects && !onHold
    return totals(project).dues.flatMap((due) => {
      // An undated or held bill is never collected by auto-pay.
      if (!due.dueOn || !due.open || (due.dueOn < now && !auto)) return []
      const need = due.open + taxOn(due.open, project.taxBasisPoints)
      const collected = auto && !due.held
      return [
        {
          key: due.pid,
          kind: 'projects' as const,
          target: due.pid,
          currency: project.currency,
          on: due.dueOn,
          need,
          auto: collected,
          onHold,
        },
      ]
    })
  })

  const left = new Map(wallet.balances.map((balance) => [balance.currency, balance.amount]))
  const all: Omit<Bill, 'covered'>[] = [...hosting, ...instalments]
  return all
    .filter((bill) => bill.need > 0)
    .sort((a, b) => a.on.localeCompare(b.on))
    .map((bill) => {
      const money = left.get(bill.currency) ?? 0
      const covered = bill.auto ? Math.max(0, Math.min(money, bill.need)) : 0
      left.set(bill.currency, money - covered)
      return { ...bill, covered }
    })
}

/** Bills that turning auto-pay on would pay at once: the server collects what is due today or earlier. */
export function overdueBills(
  wallet: Wallet,
  kind: keyof AutoPay,
  sites: Site[],
  projects: Project[],
  now: string,
) {
  const only = { hosting: kind === 'hosting', projects: kind === 'projects' }
  return forecast({ ...wallet, autoPay: only }, sites, projects, now).filter(
    (bill) => bill.kind === kind && bill.auto && bill.on <= now,
  )
}

/** Sums amounts per currency, in the order each currency first appears. */
export function byCurrency(items: Money[]): Money[] {
  const sums = new Map<string, number>()
  for (const { currency, amount } of items) sums.set(currency, (sums.get(currency) ?? 0) + amount)
  return [...sums].map(([currency, amount]) => ({ currency, amount }))
}

export function shortfall(bills: Bill[], now: string) {
  const first = bills.find((bill) => bill.auto && bill.covered < bill.need)
  if (!first) return undefined
  const amount = bills
    .filter((bill) => bill.auto && bill.currency === first.currency && bill.on <= first.on)
    .reduce((total, bill) => total + bill.need - bill.covered, 0)
  return { on: first.on, amount, currency: first.currency, overdue: first.on < now }
}

export function nextBill(bills: Bill[], now: string) {
  const first = bills.find((bill) => bill.on >= now)
  if (!first) return undefined
  const same = bills.filter((bill) => bill.on === first.on && bill.currency === first.currency)
  return {
    on: first.on,
    currency: first.currency,
    amount: same.reduce((total, bill) => total + bill.need, 0),
    auto: same.every((bill) => bill.auto),
    onHold: same.every((bill) => bill.onHold),
  }
}
