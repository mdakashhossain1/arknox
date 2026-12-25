import type { RangeParams } from '../data/types'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { toUtcDate, type ResolvedRange } from './resolveRange'

export function describeRange(range: ResolvedRange) {
  const format = new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: 'UTC' })
  if (!range.from) return m.range_until({ date: format.format(toUtcDate(range.to)) })
  return format.formatRange(toUtcDate(range.from), toUtcDate(range.to))
}

export const rangeParams = (range: ResolvedRange): RangeParams =>
  range.preset ? { range: range.preset } : { from: range.from ?? undefined, to: range.to }

export const rangeKey = (range: ResolvedRange) => (range.preset ? range.preset : `${range.from}:${range.to}`)

export const rangeSearch = (range: ResolvedRange) => new URLSearchParams(rangeParams(range) as Record<string, string>).toString()
