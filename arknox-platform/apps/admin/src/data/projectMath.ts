import type { Instalment, Project } from './types'

export const minorUnits = (currency: string) =>
  10 ** (new Intl.NumberFormat('en', { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 2)

export const today = () => new Date().toLocaleDateString('en-CA')

export const taxOf = (amount: number, rate: number) => Math.round((amount * rate) / 10_000)

export type InstalmentState = 'paid' | 'part_paid' | 'overdue' | 'due'
export type InstalmentLine = Instalment & { paid: number; remaining: number; state: InstalmentState }

const sum = (items: { amount: number }[]) => items.reduce((total, item) => total + item.amount, 0)

export function ledger(project: Project) {
  const total = project.agreedAmount + project.changes.reduce((value, change) => value + change.delta, 0)
  const paid = sum(project.payments)
  const scheduled = sum(project.instalments)
  const date = today()
  const lines: InstalmentLine[] = project.instalments.map((instalment) => {
    const covered = sum(project.applications.filter((item) => item.instalmentPid === instalment.pid))
    const remaining = instalment.amount - covered
    const late = !!instalment.due && instalment.due < date
    const state = remaining <= 0 ? 'paid' : late ? 'overdue' : covered > 0 ? 'part_paid' : 'due'
    return { ...instalment, paid: covered, remaining, state }
  })
  lines.sort((a, b) => Number(b.state === 'paid') - Number(a.state === 'paid') || (a.due ?? '9999').localeCompare(b.due ?? '9999'))
  const open = lines.filter((line) => line.remaining > 0)
  return {
    total,
    paid,
    pending: total - paid,
    scheduled,
    unscheduled: Math.max(0, total - scheduled),
    advance: paid - sum(project.applications),
    overdue: sum(lines.filter((line) => line.state === 'overdue').map((line) => ({ amount: line.remaining }))),
    lines,
    next: open.find((line) => line.due),
    progress: total > 0 ? Math.min(100, Math.round((paid / total) * 100)) : 0,
    minimumTotal: Math.max(paid, scheduled),
  }
}
