import { currencyDigits } from '../format'
import { lastGraceDay, months, toLocal } from '../hosting/months'
import type { Period, Site } from '../hosting/types'
import { taxOn, today, totals } from '../projects/totals'
import type { Project } from '../projects/types'
import type { AutoPay, Wallet } from './types'

export type Bill = {
  key: string
  kind: keyof AutoPay
  target: string
  period?: Period
  on: string
  need: number
  covered: number
  auto: boolean
  onHold?: boolean
}

export const available = ({ entries }: Wallet, currency: string) =>
  entries.reduce((total, entry) => (entry.currency === currency ? total + entry.amount : total), 0)

export const usdRate = ({ currency, localPerUsd }: Wallet) => (currency === 'USD' ? 1 : localPerUsd || undefined)

export function forecast(wallet: Wallet, sites: Site[], projects: Project[], now = today()): Bill[] {
  const rate = usdRate(wallet)
  const hosting = sites.flatMap((site) => {
    const running = site.monitor?.current
    if (!running || !rate || site.currency !== wallet.currency) return []
    const { owed, waiting, payable } = months(site, now)
    const auto = wallet.autoPay.hosting
    const overdue = owed
      .filter((invoice) => auto && !waiting(invoice.period))
      .map((invoice) => ({
        key: `${site.pid} ${invoice.period.year}-${invoice.period.month}`,
        kind: 'hosting' as const,
        target: site.pid,
        period: invoice.period,
        on: lastGraceDay(invoice.period, 1),
        need: payable(invoice),
        auto,
      }))
    const next = { key: site.pid, kind: 'hosting' as const, target: site.pid, period: running.period }
    return [...overdue, { ...next, on: lastGraceDay(running.period, 1), need: payable(running), auto }]
  })

  const instalments = projects.flatMap((project) => {
    const local = (amount: number) => {
      if (project.currency === wallet.currency) return amount
      if (project.currency !== 'USD' || !rate) return undefined
      return toLocal(amount / 10 ** currencyDigits('USD'), { currency: wallet.currency, localPerUsd: rate })
    }
    const onHold = project.status === 'onHold'
    const auto = wallet.autoPay.projects && !onHold
    return totals(project).dues.flatMap((due) => {
      const amount = local(due.open)
      if (!amount || (due.dueOn < now && !auto)) return []
      const need = amount + taxOn(amount, project.taxBasisPoints)
      return [{ key: due.pid, kind: 'projects' as const, target: due.pid, on: due.dueOn, need, auto, onHold }]
    })
  })

  let left = available(wallet, wallet.currency)
  const all: Omit<Bill, 'covered'>[] = [...hosting, ...instalments]
  return all
    .filter((bill) => bill.need > 0)
    .sort((a, b) => a.on.localeCompare(b.on))
    .map((bill) => {
      const covered = bill.auto ? Math.max(0, Math.min(left, bill.need)) : 0
      left -= covered
      return { ...bill, covered }
    })
}

export function overdueBills(
  wallet: Wallet,
  kind: keyof AutoPay,
  sites: Site[],
  projects: Project[],
  now = today(),
) {
  const only = { hosting: kind === 'hosting', projects: kind === 'projects' }
  return forecast({ ...wallet, autoPay: only }, sites, projects, now).filter(
    (bill) => bill.kind === kind && bill.auto && bill.on < now,
  )
}

export function shortfall(bills: Bill[], now = today()) {
  const first = bills.find((bill) => bill.auto && bill.covered < bill.need)
  if (!first) return undefined
  const amount = bills
    .filter((bill) => bill.auto && bill.on <= first.on)
    .reduce((total, bill) => total + bill.need - bill.covered, 0)
  return { on: first.on, amount, overdue: first.on < now }
}

export function nextBill(bills: Bill[], now = today()) {
  const first = bills.find((bill) => bill.on >= now)
  if (!first) return undefined
  const same = bills.filter((bill) => bill.on === first.on)
  return {
    on: first.on,
    amount: same.reduce((total, bill) => total + bill.need, 0),
    auto: same.every((bill) => bill.auto),
    onHold: same.every((bill) => bill.onHold),
  }
}
