import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { toUtcDate, type ResolvedRange } from './resolveRange'

export type RangeParams = Partial<Record<'range' | 'from' | 'to', string>>

export function describeRange(range: ResolvedRange) {
  const format = new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: 'UTC' })
  if (!range.from) return m.range_until({ date: format.format(toUtcDate(range.to)) })
  return format.formatRange(toUtcDate(range.from), toUtcDate(range.to))
}

export const rangeParams = (range: ResolvedRange): RangeParams =>
  range.preset ? { range: range.preset } : { from: range.from ?? undefined, to: range.to }

/** Whether the server answered for the range on screen, so a slow older answer is not mistaken for it. */
export const answers = (block: { from: string | null; to: string; preset: string | null } | undefined, range: ResolvedRange) =>
  !block || (block.preset === range.preset && (range.preset !== null || (block.from === range.from && block.to === range.to)))

export const rangeKey = (range: ResolvedRange) => (range.preset ? range.preset : `${range.from}:${range.to}`)
