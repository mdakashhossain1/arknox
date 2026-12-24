import type { ActivityMonth, ActivityRules } from '../../data'

const DAY = 86_400_000
const PROTECTED_DAYS = 30

export const dayOf = (time: number) => new Date(time).toISOString().slice(0, 10)

/** The first day after the month, in UTC. */
export function monthEnd(month: string) {
  const [year = 0, number = 1] = month.split('-').map(Number)
  return Date.UTC(year, number, 1)
}

export const yearOf = (month: string) => Number(month.slice(0, 4))

/** The first day the month may be deleted: the API refuses it while any of its days is in the last 30. */
export const protectedUntil = (month: string) => monthEnd(month) + PROTECTED_DAYS * DAY

export const isProtected = (month: ActivityMonth, now: number) => protectedUntil(month.month) > now

export const isBusy = (month: ActivityMonth) => month.status === 'running' || month.status === 'deleting'

const waiting = ['none', 'copy_only', 'failed'] as const

/** Past the day its archive was due and still without one. */
export const isOverdue = (month: ActivityMonth, now: number) =>
  !!month.archiveOn &&
  (waiting as readonly string[]).includes(month.status) &&
  (month.status !== 'none' || month.rowsHeld > 0) &&
  month.archiveOn < dayOf(now)

/** Whether archiving now only makes a copy, because the month is still within its days in the database. */
export const isLive = (month: ActivityMonth, now: number) => !!month.archiveOn && month.archiveOn > dayOf(now)

export const needsAttention = (month: ActivityMonth, now: number) =>
  month.status === 'failed' || month.status === 'delete_incomplete' || isOverdue(month, now)

export type Attention = { failed: ActivityMonth[]; overdue: ActivityMonth[]; incomplete: ActivityMonth[] }

export function attentionOf(months: ActivityMonth[], now: number): Attention {
  return {
    failed: months.filter((month) => month.status === 'failed'),
    overdue: months.filter((month) => month.status !== 'failed' && isOverdue(month, now)),
    incomplete: months.filter((month) => month.status === 'delete_incomplete'),
  }
}

/** The oldest month in trouble, where Home and the banners send the Owner. */
export const firstInTrouble = (months: ActivityMonth[], now: number) =>
  months.filter((month) => needsAttention(month, now)).sort((a, b) => a.month.localeCompare(b.month))[0]

export type Effects = { archived: number; deletedFiles: number }

/** What the rules would do at the next daily run, counted from what the screen already knows. */
export function effects(months: ActivityMonth[], rules: ActivityRules, now: number): Effects {
  const archived = months.filter(
    (month) => (waiting as readonly string[]).includes(month.status) && month.rowsHeld > 0 && monthEnd(month.month) + rules.keepDays * DAY <= now,
  ).length
  const limit = rules.archiveKeepMonths
  const deletedFiles =
    limit === null
      ? 0
      : months.filter((month) => {
          if (month.status !== 'ready' || !month.file) return false
          const cutoff = new Date(now)
          cutoff.setUTCMonth(cutoff.getUTCMonth() - limit)
          return new Date(month.file.archivedAt).getTime() < cutoff.getTime()
        }).length
  return { archived, deletedFiles }
}

export type Group = { year: number; months: ActivityMonth[] }

export function byYear(months: ActivityMonth[]): Group[] {
  const sorted = [...months].sort((a, b) => b.month.localeCompare(a.month))
  const groups: Group[] = []
  for (const month of sorted) {
    const year = yearOf(month.month)
    const last = groups[groups.length - 1]
    if (last?.year === year) last.months.push(month)
    else groups.push({ year, months: [month] })
  }
  return groups
}

/** The year's months that may be deleted now, oldest first. */
export const deletableIn = (group: Group) => group.months.filter((month) => month.deletable).sort((a, b) => a.month.localeCompare(b.month))

/** Whether the "Delete year" action is offered: not for the current or the year that just ended. */
export const yearMayGo = (year: number, now: number) => year < new Date(now).getUTCFullYear() - 1
