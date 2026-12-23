import { afterEach, expect, test } from 'vitest'
import { billTitle, formatMoney, isolate } from '../format'
import { getLocale, overwriteGetLocale } from '../paraglide/runtime'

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

test('a monthly service bill names its month in the reader language', () => {
  overwriteGetLocale(() => 'en')
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).toBe('Monthly SEO December 2026')
  expect(billTitle('Monthly SEO 2026-12')).toBe('Monthly SEO 2026-12')
  expect(billTitle('Design sign-off', '2026-12')).toBe('Design sign-off')
  overwriteGetLocale(() => 'ar')
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).not.toContain('2026-12')
  overwriteGetLocale(() => 'hi')
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).toMatch(/^Monthly SEO .*2026$/)
})
