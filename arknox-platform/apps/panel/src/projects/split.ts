export type Due = { pid: string; title: string; dueOn?: string; open: number }

export type Part = { instalmentPid: string | null; title: string; period?: string; amount: number; settles: boolean }

export function splitPayment(dues: Due[], amount: number): Part[] {
  const parts: Part[] = []
  let left = amount
  for (const due of [...dues].sort((a, b) => (a.dueOn ?? '9999').localeCompare(b.dueOn ?? '9999'))) {
    const taken = Math.min(due.open, left)
    if (taken <= 0) continue
    parts.push({ instalmentPid: due.pid, title: due.title, amount: taken, settles: taken === due.open })
    left -= taken
  }
  if (left > 0) parts.push({ instalmentPid: null, title: '', amount: left, settles: false })
  return parts
}
