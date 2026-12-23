import type { Instalment, Project } from './types'

/** Two decimals without a currency, as the server leaves it out where there is no amount. */
export const minorUnits = (currency?: string) =>
  currency ? 10 ** (new Intl.NumberFormat('en', { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 2) : 100

/** Today in the browser's time zone, for sample data and hints only. A date sent to the server starts from the
 * company's billing day: `project.billingDay`, or `today` of the sales defaults. */
export const today = () => new Date().toLocaleDateString('en-CA')

/** `amount * part / whole` in integers, rounded half up exactly as the server does (`money.rs`). */
export function share(amount: number, part: number, whole: number) {
  const divisor = BigInt(whole)
  return Number((BigInt(Math.round(amount)) * BigInt(Math.round(part)) + divisor / 2n) / divisor)
}

/** The bill of a cancelled store order, or of a refunded one whose money was returned: nothing is asked for what is unpaid. */
export const closedStoreBill = (project: Project) => {
  const { total, paid, pending } = ledger(project)
  return !!project.storeOrder && pending === 0 && paid < total
}

export const taxOf = (amount: number, rate: number) => share(amount, rate, 10_000)

/** The receipt or payment number of a payment another one points to by its pid. */
export function paymentNumber(project: Project, pid: string) {
  const payment = project.payments.find((item) => item.pid === pid)
  return payment ? (payment.receipt ?? payment.number) : '—'
}

export type InstalmentState = 'paid' | 'part_paid' | 'overdue' | 'due'
export type InstalmentLine = Instalment & { paid: number; remaining: number; state: InstalmentState }

const sum = (items: { amount: number }[]) => items.reduce((total, item) => total + item.amount, 0)

export function ledger(project: Project) {
  const total = project.agreedAmount + project.changes.reduce((value, change) => value + change.delta, 0)
  const paid = sum(project.payments)
  const pending = project.pending ?? total - paid
  const scheduled = sum(project.instalments)
  const lines: InstalmentLine[] = project.instalments.map((instalment) => {
    const covered = sum(project.applications.filter((item) => item.instalmentPid === instalment.pid))
    const remaining = instalment.amount - covered
    const state = remaining <= 0 ? 'paid' : instalment.overdue ? 'overdue' : covered > 0 ? 'part_paid' : 'due'
    return { ...instalment, paid: covered, remaining, state }
  })
  lines.sort((a, b) => Number(b.state === 'paid') - Number(a.state === 'paid') || (a.due ?? '9999').localeCompare(b.due ?? '9999'))
  const open = lines.filter((line) => line.remaining > 0)
  return {
    total,
    paid,
    pending,
    scheduled,
    // Nothing is left to schedule on a store order that is closed.
    unscheduled: Math.min(Math.max(0, pending), Math.max(0, total - scheduled)),
    overdue: sum(lines.filter((line) => line.state === 'overdue').map((line) => ({ amount: line.remaining }))),
    lines,
    next: open.find((line) => line.due),
    progress: total > 0 ? Math.min(100, Math.round((paid / total) * 100)) : 0,
    minimumTotal: Math.max(paid, scheduled),
  }
}
