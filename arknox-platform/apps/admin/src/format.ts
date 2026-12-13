import { minorUnits } from './data/projectMath'
import { getLocale } from './paraglide/runtime'

export const formatDateTime = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value))

export const formatDate = (value: string) => new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium' }).format(new Date(value))

export const formatDay = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'short', day: 'numeric', timeZone: 'UTC' }).format(new Date(value))

export const formatMonth = (year: number, month: number) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(Date.UTC(year, month - 1, 1))

export const formatNumber = (value: number) => new Intl.NumberFormat(getLocale()).format(value)

export const formatMoney = (amount: number, currency: string, options?: Intl.NumberFormatOptions) =>
  new Intl.NumberFormat(getLocale(), { style: 'currency', currency, ...options }).format(amount / minorUnits(currency))

export const formatDueDate = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(value))

export const formatRate = (rate: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 2 }).format(rate / 10_000)

export const formatExchange = (rate: number, from: string, to: string) => {
  const locale = getLocale()
  const one = new Intl.NumberFormat(locale, { style: 'currency', currency: from, maximumFractionDigits: 0, minimumFractionDigits: 0 })
  const value = new Intl.NumberFormat(locale, { style: 'currency', currency: to, maximumFractionDigits: rate < 1 ? 6 : 2 })
  return `\u2068${one.format(1)} = ${value.format(rate)}\u2069`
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
