import type { Instalment, Project } from './types'

const sum = (amounts: number[]) => amounts.reduce((total, amount) => total + amount, 0)

export const today = () => new Date().toLocaleDateString('en-CA')

export const isOverdue = (instalment: Instalment) => !instalment.paid && instalment.dueOn < today()

export const taxOn = (amount: number, basisPoints: number) => Math.round((amount * basisPoints) / 10_000)

export function totals({ initialAmount, changes, instalments, transfers }: Project) {
  const total = initialAmount + sum(changes.map((change) => change.delta))
  const unpaid = instalments.filter((item) => !item.paid).sort((a, b) => a.dueOn.localeCompare(b.dueOn))
  const settled = instalments.filter((item) => item.paid).sort((a, b) => a.paid!.at.localeCompare(b.paid!.at))
  const paid = sum(settled.map((item) => item.amount)) + sum(unpaid.map((item) => item.fromBalance?.amount ?? 0))
  const waiting = sum(transfers.map((transfer) => transfer.amount))
  const parts = transfers.flatMap((transfer) => transfer.parts)
  const dues = unpaid.map(({ pid, title, dueOn, amount, fromBalance }) => ({
    pid,
    title,
    dueOn,
    open:
      amount - (fromBalance?.amount ?? 0) - sum(parts.filter((part) => part.instalmentPid === pid).map((part) => part.amount)),
  }))

  return {
    total,
    paid,
    pending: total - paid,
    waiting,
    payable: total - paid - waiting,
    dues,
    overdue: sum(unpaid.filter(isOverdue).map((item) => item.amount - (item.fromBalance?.amount ?? 0))),
    unscheduled: total - sum(instalments.map((item) => item.amount)),
    next: unpaid[0],
    ordered: [...settled, ...unpaid],
  }
}

export function owedByCurrency(projects: Project[]) {
  const owed = new Map<string, { pending: number; overdue: number }>()
  for (const project of projects) {
    const { pending, overdue } = totals(project)
    const soFar = owed.get(project.currency) ?? { pending: 0, overdue: 0 }
    owed.set(project.currency, { pending: soFar.pending + pending, overdue: soFar.overdue + overdue })
  }
  return [...owed].map(([currency, amounts]) => ({ currency, ...amounts }))
}
