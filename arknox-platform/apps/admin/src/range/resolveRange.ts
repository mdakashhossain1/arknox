export const RANGE_PRESETS = [
  'today',
  'last_7_days',
  'last_30_days',
  'last_3_months',
  'last_6_months',
  'this_year',
  'last_year',
  'all_time',
] as const

export type RangePreset = (typeof RANGE_PRESETS)[number]

export type RangeErrorCode =
  | 'invalid_range'
  | 'unknown_range_preset'
  | 'range_preset_not_allowed'
  | 'range_too_long'
  | 'range_in_future'

export const MAX_SPAN_DAYS = 1830

export type RangeContext = {
  /** Today as `YYYY-MM-DD` in the platform time zone. */
  today: string
  /** 1 to 12; the month a financial year starts in. */
  fiscalStartMonth: number
}

export type ResolvedRange = {
  preset: RangePreset | null
  /** `null` only for `all_time`: the server resolves it to the first record. */
  from: string | null
  to: string
}

export type ParseResult = { ok: true; range: ResolvedRange } | { ok: false; code: RangeErrorCode }

type Civil = { year: number; month: number; day: number }

const DAY_MS = 86_400_000
const DATE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/

const pad = (value: number, length: number) => String(value).padStart(length, '0')
const format = ({ year, month, day }: Civil) => `${pad(year, 4)}-${pad(month, 2)}-${pad(day, 2)}`
const fromUtc = (time: number): Civil => {
  const date = new Date(time)
  return { year: date.getUTCFullYear(), month: date.getUTCMonth() + 1, day: date.getUTCDate() }
}
const toUtc = ({ year, month, day }: Civil) => Date.UTC(year, month - 1, day)

function parse(value: string): Civil | null {
  const match = DATE_PATTERN.exec(value)
  if (!match) return null
  const civil = { year: Number(match[1]), month: Number(match[2]), day: Number(match[3]) }
  return format(fromUtc(toUtc(civil))) === value ? civil : null
}

export const isRangePreset = (value: string): value is RangePreset =>
  (RANGE_PRESETS as readonly string[]).includes(value)

export const isIsoDate = (value: string) => parse(value) !== null

export const addDays = (value: string, days: number) => format(fromUtc(toUtc(parse(value)!) + days * DAY_MS))

/** Moves by whole months and clamps the day to the end of a shorter month (31 May minus 3 months is 28 February). */
export function addMonths(value: string, months: number) {
  const { year, month, day } = parse(value)!
  const index = year * 12 + (month - 1) + months
  const targetYear = Math.floor(index / 12)
  const targetMonth = (index % 12) + 1
  const lastDay = fromUtc(Date.UTC(targetYear, targetMonth, 0)).day
  return format({ year: targetYear, month: targetMonth, day: Math.min(day, lastDay) })
}

export const spanDays = (from: string, to: string) => Math.round((toUtc(parse(to)!) - toUtc(parse(from)!)) / DAY_MS) + 1

/** The calendar date it is right now in `timeZone`, so day boundaries never follow the browser's own zone. */
export function todayIn(now: Date, timeZone: string) {
  const parts = new Intl.DateTimeFormat('en-US', { timeZone, year: 'numeric', month: 'numeric', day: 'numeric' }).formatToParts(now)
  const read = (type: string) => Number(parts.find((part) => part.type === type)!.value)
  return format({ year: read('year'), month: read('month'), day: read('day') })
}

/** First day of the financial year that contains `value`. */
export function yearStart(value: string, fiscalStartMonth: number) {
  const { year, month } = parse(value)!
  return format({ year: month >= fiscalStartMonth ? year : year - 1, month: fiscalStartMonth, day: 1 })
}

export function resolvePreset(preset: RangePreset, { today, fiscalStartMonth }: RangeContext): ResolvedRange {
  switch (preset) {
    case 'today':
      return { preset, from: today, to: today }
    case 'last_7_days':
      return { preset, from: addDays(today, -6), to: today }
    case 'last_30_days':
      return { preset, from: addDays(today, -29), to: today }
    case 'last_3_months':
      return { preset, from: addDays(addMonths(today, -3), 1), to: today }
    case 'last_6_months':
      return { preset, from: addDays(addMonths(today, -6), 1), to: today }
    case 'this_year':
      return { preset, from: yearStart(today, fiscalStartMonth), to: today }
    case 'last_year': {
      const start = yearStart(today, fiscalStartMonth)
      return { preset, from: addMonths(start, -12), to: addDays(start, -1) }
    }
    case 'all_time':
      return { preset, from: null, to: today }
  }
}

/** A person-picked pair of dates. A `to` after today is cut back to today; a `from` after today is refused. */
export function resolveCustom(from: string, to: string, { today }: RangeContext): ParseResult {
  if (!isIsoDate(from) || !isIsoDate(to) || from > to) return { ok: false, code: 'invalid_range' }
  if (from > today) return { ok: false, code: 'range_in_future' }
  const end = to > today ? today : to
  if (spanDays(from, end) > MAX_SPAN_DAYS) return { ok: false, code: 'range_too_long' }
  return { ok: true, range: { preset: null, from, to: end } }
}

export type ParseOptions = {
  /** Presets this screen accepts; `all_time` only where the screen lists it. */
  allowed: readonly RangePreset[]
}

/** Reads `range` or `from` and `to` from a query. `null` means the query holds no range and the default applies. */
export function parseRange(params: URLSearchParams, context: RangeContext, { allowed }: ParseOptions): ParseResult | null {
  const preset = params.get('range')
  const from = params.get('from')
  const to = params.get('to')
  if (preset === null && from === null && to === null) return null
  if (preset !== null) {
    if (from !== null || to !== null) return { ok: false, code: 'invalid_range' }
    if (!isRangePreset(preset)) return { ok: false, code: 'unknown_range_preset' }
    if (!allowed.includes(preset)) return { ok: false, code: 'range_preset_not_allowed' }
    return { ok: true, range: resolvePreset(preset, context) }
  }
  if (from === null || to === null) return { ok: false, code: 'invalid_range' }
  return resolveCustom(from, to, context)
}

/** The query that holds `range`, keeping other keys and dropping paging, which a new range restarts. */
export function writeRange(base: URLSearchParams, range: { preset: RangePreset } | { from: string; to: string }) {
  const next = new URLSearchParams(base)
  for (const key of ['range', 'from', 'to', 'page', 'cursor']) next.delete(key)
  if ('preset' in range) next.set('range', range.preset)
  else {
    next.set('from', range.from)
    next.set('to', range.to)
  }
  return next
}

export const clearRange = (base: URLSearchParams) => {
  const next = new URLSearchParams(base)
  for (const key of ['range', 'from', 'to']) next.delete(key)
  return next
}

/** Parses a `YYYY-MM-DD` date as a local calendar day for a calendar component, never shifted by the zone. */
export function toLocalDate(value: string) {
  const { year, month, day } = parse(value)!
  return new Date(year, month - 1, day)
}

export const fromLocalDate = (date: Date) => format({ year: date.getFullYear(), month: date.getMonth() + 1, day: date.getDate() })

/** Start of a `YYYY-MM-DD` day in UTC, to format with `timeZone: 'UTC'`. */
export const toUtcDate = (value: string) => new Date(toUtc(parse(value)!))

export const monthRange = (today: string, offset: 0 | -1): { from: string; to: string } => {
  const first = addMonths(`${today.slice(0, 7)}-01`, offset)
  return { from: first, to: offset === 0 ? today : addDays(addMonths(first, 1), -1) }
}
