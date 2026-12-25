import { minorUnits } from './data/projectMath'
import { indianStates, type IndianState } from './data/regions'
import { stateLabel } from './labels'
import { m } from './paraglide/messages'
import { getLocale, getTextDirection } from './paraglide/runtime'

export const formatDateTime = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value))

export const formatDate = (value: string) => new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium' }).format(new Date(value))

export const formatDay = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'short', day: 'numeric', timeZone: 'UTC' }).format(new Date(value))

export const monthName = (month: number) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', timeZone: 'UTC' }).format(Date.UTC(2000, month - 1, 1))

export const formatMonthDay = (month: number) =>
  new Intl.DateTimeFormat(getLocale(), { day: 'numeric', month: 'long', timeZone: 'UTC' }).format(Date.UTC(2000, month - 1, 1))

type Bucket = 'day' | 'week' | 'month'

/** The first day of a chart bucket, short for an axis; `withYear` when the range spans more than one year. */
export const formatBucket = (value: string, bucket: Bucket = 'day', withYear = false) =>
  new Intl.DateTimeFormat(getLocale(), {
    month: 'short',
    day: bucket === 'month' ? undefined : 'numeric',
    year: withYear ? '2-digit' : undefined,
    timeZone: 'UTC',
  }).format(new Date(value))

export const formatBucketLong = (value: string, bucket: Bucket = 'day') =>
  new Intl.DateTimeFormat(getLocale(), bucket === 'month' ? { month: 'long', year: 'numeric', timeZone: 'UTC' } : { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(value))

export const formatMonth = (year: number, month: number) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(Date.UTC(year, month - 1, 1))

/**
 * A monthly service bill's title as people read it. The server keeps it without a language
 * (`Monthly SEO 2026-12`) and gives its `period` (`2026-12`); the month is written out here.
 * Any other title, or one staff renamed, is kept as it is. Edit forms keep the stored title.
 */
export function billTitle(title: string, period?: string) {
  if (title === 'unscheduled' || title === 'Not yet scheduled') return m.payment_unscheduled()
  const suffix = period ? ` ${period}` : ''
  const [year, month] = (period ?? '').split('-').map(Number)
  if (!suffix || !title.endsWith(suffix) || !year || !month) return title
  return `${title.slice(0, -suffix.length)} ${formatMonth(year, month)}`
}

/** A project's name as people read it: one that is a store order's bill is named after the order. */
export const projectName = ({ name, storeOrder }: { name: string; storeOrder?: string }) =>
  storeOrder ? m.store_order_number({ number: storeOrder }) : name

/** Who made a project: the server gives no name for its own work or for a deleted client's store order. */
export const projectCreator = ({ createdBy, storeOrder }: { createdBy: string; storeOrder?: string }) =>
  createdBy || (storeOrder ? m.deleted_account() : m.by_system())

/** The month of a server period such as `2026-12`, written out. */
export function formatPeriod(period: string) {
  const [year, month] = period.split('-').map(Number)
  return year && month ? formatMonth(year, month) : period
}

export const formatNumber = (value: number) => new Intl.NumberFormat(getLocale()).format(value)

/** First-strong isolates, the plain-text form of `<bdi>`. */
const isolate = (text: string) => `\u2068${text}\u2069`

/**
 * A currency amount as the locale writes it. In a right-to-left language the whole amount and the
 * currency's own sign or code are isolated, so `US$` keeps its order (not `$US` or `US 2,500$`)
 * alone or inside a sentence; left-to-right languages are unchanged.
 */
function currencyText(format: Intl.NumberFormat, value: number) {
  if (getTextDirection() !== 'rtl') return format.format(value)
  return isolate(
    format
      .formatToParts(value)
      .map((part) => (part.type === 'currency' ? isolate(part.value) : part.value))
      .join(''),
  )
}

/** An amount without a currency, which the server gives only where nothing was entered, is a plain number. */
export const formatMoney = (amount: number, currency: string | undefined, options?: Intl.NumberFormatOptions) =>
  currency
    ? currencyText(new Intl.NumberFormat(getLocale(), { style: 'currency', currency, ...options }), amount / minorUnits(currency))
    : new Intl.NumberFormat(getLocale(), { minimumFractionDigits: 2, ...options }).format(amount / minorUnits())

/** A day without a time. `locale` formats it for a document in another language than the UI. */
export const formatDueDate = (value: string, locale: string = getLocale()) =>
  new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(value))

export const formatRate = (rate: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 2 }).format(rate / 10_000)

export const formatExchange = (rate: number, from: string, to: string) => {
  const locale = getLocale()
  const one = new Intl.NumberFormat(locale, { style: 'currency', currency: from, maximumFractionDigits: 0, minimumFractionDigits: 0 })
  const value = new Intl.NumberFormat(locale, { style: 'currency', currency: to, maximumFractionDigits: rate < 1 ? 6 : 2 })
  return isolate(`${currencyText(one, 1)} = ${currencyText(value, rate)}`)
}

export function formatRelative(value: string) {
  const seconds = (new Date(value).getTime() - Date.now()) / 1000
  const format = new Intl.RelativeTimeFormat(getLocale(), { numeric: 'auto', style: 'short' })
  if (Math.abs(seconds) < 3600) return format.format(Math.round(seconds / 60), 'minute')
  if (Math.abs(seconds) < 86_400) return format.format(Math.round(seconds / 3600), 'hour')
  if (Math.abs(seconds) < 30 * 86_400) return format.format(Math.round(seconds / 86_400), 'day')
  return formatDate(value)
}

export function initials(name: string) {
  const segmenter = new Intl.Segmenter(getLocale())
  return name
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => [...segmenter.segment(word)][0]?.segment ?? '')
    .join('')
    .toLocaleUpperCase(getLocale())
}

export const formatList = (items: readonly string[]) => new Intl.ListFormat(getLocale(), { type: 'conjunction' }).format(items)

/**
 * Joins the separate fields of a summary, which may be elements, with the language's own separator (`، ` in Arabic)
 * and no "and": `Intl.ListFormat` puts Arabic "و" before every item, even in its unit style, where it sticks to a
 * Latin code. Isolate each Latin value (`<bdi>`) so it keeps its own direction.
 */
export function joinParts<T>(items: readonly T[]): (T | string)[] {
  return items.flatMap((item, index) => (index ? [m.list_separator(), item] : [item]))
}

export const formatCountry = (code: string) => new Intl.DisplayNames(getLocale(), { type: 'region' }).of(code) ?? code

const isIndianState = (code: string): code is IndianState => (indianStates as readonly string[]).includes(code)

export const formatState = (code: string) =>
  isIndianState(code) ? m.state_with_code({ name: stateLabel[code](), code: `\u2066${code}\u2069` }) : code

export const formatFileSize = (bytes: number) => {
  const [value, unit] = bytes < 1_048_576 ? ([bytes / 1024, 'kilobyte'] as const) : ([bytes / 1_048_576, 'megabyte'] as const)
  return new Intl.NumberFormat(getLocale(), { style: 'unit', unit, maximumFractionDigits: 1 }).format(value)
}
