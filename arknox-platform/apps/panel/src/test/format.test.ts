import { afterEach, expect, test } from 'vitest'
import { toE164 } from '../account/phone'
import { fileName } from '../api'
import { amountText, amountValue, asciiDigits } from '../digits'
import { billTitle, formatAmount, formatMoney, formatRate, isolate } from '../format'
import { m } from '../paraglide/messages'
import { getLocale, locales, overwriteGetLocale } from '../paraglide/runtime'

const before = getLocale

afterEach(() => overwriteGetLocale(before))

test('money in Arabic keeps its currency sign whole, after the digits as Arabic writes it', () => {
  overwriteGetLocale(() => 'ar')
  const usd = formatMoney(250_000, 'USD')
  expect(usd.startsWith('\u2068') && usd.endsWith('\u2069')).toBe(true)
  expect(usd).toContain(isolate('US$'))
  expect(usd).toMatch(/2,500/)
  expect(usd.indexOf('2,500')).toBeLessThan(usd.indexOf('US$'))
  expect(formatMoney(125_000, 'AED')).toContain('1,250')
})

test('money in English and Hindi is unchanged', () => {
  overwriteGetLocale(() => 'en')
  expect(formatMoney(250_000, 'USD')).toBe(isolate('$2,500'))
  overwriteGetLocale(() => 'hi')
  expect(formatMoney(250_050, 'INR')).toBe(isolate('₹2,500.50'))
})

test('a small exchange rate keeps its digits', () => {
  expect(formatRate(0.0113456)).toBe('0.0113456')
  expect(formatRate(88.123456)).toBe('88.1235')
})

test('digits typed on an Arabic, Persian or Hindi keyboard are read as ASCII', () => {
  expect(asciiDigits('٠١٢٩ ۰۱۲۹ ०१२९ 0129')).toBe('0129 0129 0129 0129')
  expect(amountText('٥٠٠٫٢٥')).toBe('500٫25')
  expect(toE164('AE', '٠٥٠ ١٢٣ ٤٥٦٧')).toBe('+971501234567')
})

test.each([
  ['1,50', 1.5],
  ['1,000', 1000],
  ['1,00,000', 100_000],
  ['1,00,000.50', 100_000.5],
  ['12٫5', 12.5],
  ['١٢٫٥', 12.5],
  ['١٬٠٠٠٫٥', 1000.5],
  ['1.2.3', NaN],
  ['1.000,50', NaN],
])('an amount typed as %s is read as %s', (typed, value) => {
  expect(amountValue(amountText(typed))).toBe(value)
})

test('an amount field reads back what it shows, in every language', () => {
  for (const locale of locales) {
    overwriteGetLocale(() => locale)
    expect(amountValue(amountText(formatAmount(123_456_750, 'INR')))).toBe(1_234_567.5)
    expect(amountValue(amountText(formatAmount(125_000, 'JPY')))).toBe(125_000)
  }
})

test('a file name is read from either form of the header', () => {
  expect(fileName("attachment; filename*=UTF-8''RCT-00021.pdf")).toBe('RCT-00021.pdf')
  expect(fileName("attachment; filename=\"r.pdf\"; filename*=UTF-8''r%C3%A9%20sum%C3%A9.pdf")).toBe('ré sumé.pdf')
  expect(fileName('attachment; filename="Q-12.pdf"')).toBe('Q-12.pdf')
  expect(fileName("attachment; filename=\"Q-12.pdf\"; filename*=UTF-8''%E0%A4%A")).toBe('Q-12.pdf')
  expect(fileName(null)).toBeUndefined()
})

test('counts take the plural form of the language', () => {
  expect(m.store_products_count({ count: 1 }, { locale: 'en' })).toBe('1 product')
  expect(m.store_products_count({ count: 2 }, { locale: 'en' })).toBe('2 products')
  expect(m.store_downloads_left({ count: 1 }, { locale: 'en' })).toBe('1 download left')
  expect(m.store_downloads_days({ count: 1 }, { locale: 'en' })).toBe('within 1 day')
  expect(m.store_products_count({ count: 2 }, { locale: 'ar' })).toBe('منتجان')
})

test('a monthly service bill names its month in the reader language', () => {
  overwriteGetLocale(() => 'en')
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).toBe('Monthly SEO December 2026')
  expect(billTitle('Monthly SEO 2026-12')).toBe('Monthly SEO 2026-12')
  expect(billTitle('unscheduled')).toBe(m.payment_unscheduled())
  expect(billTitle('Not yet scheduled')).toBe(m.payment_unscheduled())
  expect(billTitle('Design sign-off', '2026-12')).toBe('Design sign-off')
  overwriteGetLocale(() => 'ar')
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).not.toContain('2026-12')
  overwriteGetLocale(() => 'hi')
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).toMatch(/^Monthly SEO .*2026$/)
})
