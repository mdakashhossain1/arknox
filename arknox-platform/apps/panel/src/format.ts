import { getLocale } from './paraglide/runtime'

export const formatDateTime = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value))

export const formatNumber = (value: number) => new Intl.NumberFormat(getLocale()).format(value)

export function initial(name: string) {
  const [first] = new Intl.Segmenter(getLocale()).segment(name.trim())
  return first?.segment.toLocaleUpperCase(getLocale()) ?? ''
}

export const currencyDigits = (currency: string) =>
  new Intl.NumberFormat('en', { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 2

export const formatMoney = (minor: number, currency: string, signDisplay: 'auto' | 'always' = 'auto') =>
  new Intl.NumberFormat(getLocale(), {
    style: 'currency',
    currency,
    signDisplay,
    trailingZeroDisplay: 'stripIfInteger',
  }).format(minor / 10 ** currencyDigits(currency))

export const formatDay = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: value.length === 10 ? 'UTC' : undefined }).format(
    new Date(value),
  )

export const formatMonth = ({ year, month }: { year: number; month: number }) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(
    Date.UTC(year, month - 1),
  )

export const formatPercent = (ratio: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 2 }).format(ratio)

export const formatList = (items: string[]) => new Intl.ListFormat(getLocale(), { type: 'conjunction' }).format(items)
