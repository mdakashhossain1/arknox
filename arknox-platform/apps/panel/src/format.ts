import { m } from './paraglide/messages'
import { getLocale, getTextDirection } from './paraglide/runtime'

export const formatDateTime = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value))

export const formatNumber = (value: number) => new Intl.NumberFormat(getLocale()).format(value)

/** An exchange rate: six significant digits, so a small rate such as 0.0113 keeps its value. */
export const formatRate = (rate: number) =>
  new Intl.NumberFormat(getLocale(), { maximumSignificantDigits: 6 }).format(rate)

export function initial(name: string) {
  const [first] = new Intl.Segmenter(getLocale()).segment(name.trim())
  return first?.segment.toLocaleUpperCase(getLocale()) ?? ''
}

export const currencyDigits = (currency: string) =>
  new Intl.NumberFormat('en', { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 2

/**
 * Wraps text in Unicode first-strong isolates, the plain-text form of `<bdi>`: an amount or a
 * rate printed inside a sentence keeps its own order in right-to-left languages.
 */
export const isolate = (text: string) => `\u2068${text}\u2069`

/**
 * A currency amount as the locale writes it. In a right-to-left language the currency's own sign
 * or code is isolated too: `US$` keeps its order instead of turning into `$US` beside the digits.
 */
export function currencyText(format: Intl.NumberFormat, value: number) {
  if (getTextDirection() !== 'rtl') return format.format(value)
  return format
    .formatToParts(value)
    .map((part) => (part.type === 'currency' ? isolate(part.value) : part.value))
    .join('')
}

/** Money is always isolated, so it reads the same alone or inside a message, in any direction. */
export const formatMoney = (minor: number, currency: string, signDisplay: 'auto' | 'always' = 'auto') =>
  isolate(
    currencyText(
      new Intl.NumberFormat(getLocale(), {
        style: 'currency',
        currency,
        signDisplay,
        trailingZeroDisplay: 'stripIfInteger',
      }),
      minor / 10 ** currencyDigits(currency),
    ),
  )

/**
 * An amount as an amount field shows it: the locale's digit groups, in the ASCII digits and
 * marks that `amountValue` reads back.
 */
export const formatAmount = (minor: number, currency: string) =>
  new Intl.NumberFormat(getLocale(), { numberingSystem: 'latn', maximumFractionDigits: currencyDigits(currency) }).format(
    minor / 10 ** currencyDigits(currency),
  )

export const formatDay = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: value.length === 10 ? 'UTC' : undefined }).format(
    new Date(value),
  )

export const formatMonth = ({ year, month }: { year: number; month: number }) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(
    Date.UTC(year, month - 1),
  )

/**
 * A monthly service bill's title as people read it. The server keeps it without a language
 * (`Monthly SEO 2026-12`) and gives its `period` (`2026-12`); the month is written out here.
 * Any other title, or one staff renamed, is kept as it is.
 */
export function billTitle(title: string, period?: string) {
  if (title === 'unscheduled' || title === 'Not yet scheduled') return m.payment_unscheduled()
  const suffix = period ? ` ${period}` : ''
  const [year, month] = (period ?? '').split('-').map(Number)
  if (!suffix || !title.endsWith(suffix) || !year || !month) return title
  return `${title.slice(0, -suffix.length)} ${formatMonth({ year, month })}`
}

/** Text the server makes for a monthly bill's amount change, in the reader's language. */
export function billReason(reason: string, period?: string) {
  const [year, month] = (period ?? '').split('-').map(Number)
  return year && month ? m.bill_for({ month: formatMonth({ year, month }) }) : reason
}

/** A project's name; a store order's own project is named after the order in the reader's language. */
export const projectTitle = (name: string, storeOrder?: string) =>
  storeOrder ? m.store_order_name({ number: storeOrder }) : name

export const formatPercent = (ratio: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 2 }).format(ratio)

export const formatList = (items: string[]) => new Intl.ListFormat(getLocale(), { type: 'conjunction' }).format(items)
