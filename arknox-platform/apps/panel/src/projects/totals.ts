import type { Instalment, Project } from './types'

const sum = (amounts: number[]) => amounts.reduce((total, amount) => total + amount, 0)

/** The browser's date. Only the sample hosting pages use it; real bills go by the server's billing day. */
export const today = () => new Date().toLocaleDateString('en-CA')

export const isOverdue = (instalment: Instalment) => !instalment.paid && instalment.overdue

/** Undated instalments sort last. */
const byDue = (a: Instalment, b: Instalment) => (a.dueOn ?? '9999').localeCompare(b.dueOn ?? '9999')

export const taxOn = (amount: number, basisPoints: number) => Math.round((amount * basisPoints) / 10_000)

export function totals({ initialAmount, changes, instalments, transfers }: Project) {
  const total = initialAmount + sum(changes.map((change) => change.delta))
  const unpaid = instalments.filter((item) => !item.paid).sort(byDue)
  const settled = instalments.filter((item) => item.paid).sort((a, b) => a.paid!.at.localeCompare(b.paid!.at))
  // Covered counts every part paid, by any method, before tax.
  const paid = sum(instalments.map((item) => item.covered))
  const waiting = sum(transfers.map((transfer) => transfer.amount))
  const parts = transfers.flatMap((transfer) => transfer.parts)
  const claimed = (pid: string | null) =>
    sum(parts.filter((part) => part.instalmentPid === pid).map((part) => part.amount))
  // An instalment a waiting transfer would pay, even in part, is left alone until staff
  // decide: the server takes no other payment for it meanwhile.
  const dues = unpaid.map(({ pid, title, dueOn, amount, covered, held }) => {
    const waiting = claimed(pid)
    return { pid, title, dueOn, held, waiting, open: waiting ? 0 : amount - covered }
  })
  const unscheduled = total - sum(instalments.map((item) => item.amount))

  return {
    total,
    paid,
    pending: total - paid,
    waiting,
    payable: Math.max(0, sum(dues.map((due) => due.open)) + Math.max(0, unscheduled) - claimed(null)),
    dues,
    overdue: sum(unpaid.filter(isOverdue).map((item) => item.amount - item.covered)),
    unscheduled,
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
