import { describe, expect, test } from 'vitest'
import {
  addDays,
  addMonths,
  MAX_SPAN_DAYS,
  monthRange,
  parseRange,
  RANGE_PRESETS,
  resolveCustom,
  resolvePreset,
  type RangePreset,
  todayIn,
  writeRange,
} from '../range/resolveRange'

const ctx = (today: string, fiscalStartMonth = 1) => ({ today, fiscalStartMonth })
const dates = (preset: RangePreset, today: string, fiscalStartMonth = 1) => {
  const { from, to } = resolvePreset(preset, ctx(today, fiscalStartMonth))
  return [from, to]
}
const query = (text: string) => new URLSearchParams(text)
const allowed = RANGE_PRESETS.filter((preset) => preset !== 'all_time')

describe('today in the platform time zone', () => {
  test('31 December in the evening UTC is already 1 January in Asia/Kolkata', () => {
    expect(todayIn(new Date('2026-12-31T18:29:59Z'), 'Asia/Kolkata')).toBe('2026-12-31')
    expect(todayIn(new Date('2026-12-31T18:30:00Z'), 'Asia/Kolkata')).toBe('2027-01-01')
  })

  test('the zones at the extremes put the same instant on different days', () => {
    expect(todayIn(new Date('2026-12-31T10:00:00Z'), 'Pacific/Kiritimati')).toBe('2027-01-01')
    expect(todayIn(new Date('2027-01-01T10:59:00Z'), 'Pacific/Pago_Pago')).toBe('2026-12-31')
  })

  test('the days daylight saving starts and ends stay whole days in America/New_York', () => {
    expect(todayIn(new Date('2027-03-14T06:59:00Z'), 'America/New_York')).toBe('2027-03-14')
    expect(todayIn(new Date('2027-03-14T07:00:00Z'), 'America/New_York')).toBe('2027-03-14')
    expect(todayIn(new Date('2027-03-15T03:59:00Z'), 'America/New_York')).toBe('2027-03-14')
    expect(todayIn(new Date('2027-03-15T04:00:00Z'), 'America/New_York')).toBe('2027-03-15')
    expect(todayIn(new Date('2027-11-07T05:30:00Z'), 'America/New_York')).toBe('2027-11-07')
    expect(todayIn(new Date('2027-11-07T06:30:00Z'), 'America/New_York')).toBe('2027-11-07')
    expect(todayIn(new Date('2027-11-08T04:59:00Z'), 'America/New_York')).toBe('2027-11-07')
    expect(todayIn(new Date('2027-11-08T05:00:00Z'), 'America/New_York')).toBe('2027-11-08')
  })
})

describe('date arithmetic', () => {
  test('adding days crosses month, year and leap days', () => {
    expect(addDays('2027-12-31', 1)).toBe('2028-01-01')
    expect(addDays('2028-03-01', -1)).toBe('2028-02-29')
    expect(addDays('2027-03-01', -1)).toBe('2027-02-28')
  })

  test('adding months clamps to the end of a shorter month', () => {
    expect(addMonths('2027-05-31', -3)).toBe('2027-02-28')
    expect(addMonths('2028-05-31', -3)).toBe('2028-02-29')
    expect(addMonths('2027-01-31', 1)).toBe('2027-02-28')
    expect(addMonths('2027-01-15', -12)).toBe('2026-01-15')
    expect(addMonths('2027-01-15', -13)).toBe('2025-12-15')
  })
})

describe('presets', () => {
  test('today and the day-count presets include both ends', () => {
    expect(dates('today', '2027-06-15')).toEqual(['2027-06-15', '2027-06-15'])
    expect(dates('last_7_days', '2027-06-15')).toEqual(['2027-06-09', '2027-06-15'])
    expect(dates('last_30_days', '2027-06-15')).toEqual(['2027-05-17', '2027-06-15'])
  })

  test('the last days cross a year end and a leap day', () => {
    expect(dates('last_7_days', '2027-01-03')).toEqual(['2026-12-28', '2027-01-03'])
    expect(dates('last_7_days', '2028-03-02')).toEqual(['2028-02-25', '2028-03-02'])
    expect(dates('last_30_days', '2028-03-01')).toEqual(['2028-02-01', '2028-03-01'])
  })

  test('last 3 months from 31 May starts on 1 March, the day after 28 February', () => {
    expect(dates('last_3_months', '2027-05-31')).toEqual(['2027-03-01', '2027-05-31'])
    expect(dates('last_3_months', '2028-05-31')).toEqual(['2028-03-01', '2028-05-31'])
    expect(dates('last_3_months', '2027-01-31')).toEqual(['2026-11-01', '2027-01-31'])
    expect(dates('last_3_months', '2027-06-15')).toEqual(['2027-03-16', '2027-06-15'])
  })

  test('last 6 months clamps the same way', () => {
    expect(dates('last_6_months', '2027-08-31')).toEqual(['2027-03-01', '2027-08-31'])
    expect(dates('last_6_months', '2028-02-29')).toEqual(['2027-08-30', '2028-02-29'])
  })

  test('this year and last year follow the calendar year by default', () => {
    expect(dates('this_year', '2027-12-31')).toEqual(['2027-01-01', '2027-12-31'])
    expect(dates('this_year', '2028-01-01')).toEqual(['2028-01-01', '2028-01-01'])
    expect(dates('last_year', '2027-12-31')).toEqual(['2026-01-01', '2026-12-31'])
    expect(dates('last_year', '2028-01-01')).toEqual(['2027-01-01', '2027-12-31'])
    expect(dates('last_year', '2028-02-29')).toEqual(['2027-01-01', '2027-12-31'])
  })

  test('with a financial year starting in April, 10 February 2027 is in the year that began 1 April 2026', () => {
    expect(dates('this_year', '2027-02-10', 4)).toEqual(['2026-04-01', '2027-02-10'])
    expect(dates('last_year', '2027-02-10', 4)).toEqual(['2025-04-01', '2026-03-31'])
  })

  test('the financial year turns over on 1 April, not on 31 March', () => {
    expect(dates('this_year', '2027-03-31', 4)).toEqual(['2026-04-01', '2027-03-31'])
    expect(dates('this_year', '2027-04-01', 4)).toEqual(['2027-04-01', '2027-04-01'])
    expect(dates('last_year', '2027-04-01', 4)).toEqual(['2026-04-01', '2027-03-31'])
  })

  test('a financial year starting in December has the year that began last December in January', () => {
    expect(dates('this_year', '2027-01-15', 12)).toEqual(['2026-12-01', '2027-01-15'])
    expect(dates('last_year', '2027-01-15', 12)).toEqual(['2025-12-01', '2026-11-30'])
  })

  test('all time has no start and ends today', () => {
    expect(dates('all_time', '2027-06-15')).toEqual([null, '2027-06-15'])
  })

  test('every preset names itself in the result', () => {
    for (const preset of RANGE_PRESETS) expect(resolvePreset(preset, ctx('2027-06-15')).preset).toBe(preset)
  })
})

describe('custom ranges', () => {
  const today = '2027-06-15'

  test('two valid dates give a custom range', () => {
    expect(resolveCustom('2027-01-01', '2027-03-31', ctx(today))).toEqual({
      ok: true,
      range: { preset: null, from: '2027-01-01', to: '2027-03-31' },
    })
    expect(resolveCustom('2027-03-31', '2027-03-31', ctx(today)).ok).toBe(true)
  })

  test('a start after the end, or a date that does not exist, is invalid', () => {
    expect(resolveCustom('2027-04-01', '2027-03-31', ctx(today))).toEqual({ ok: false, code: 'invalid_range' })
    expect(resolveCustom('2027-02-30', '2027-03-31', ctx(today))).toEqual({ ok: false, code: 'invalid_range' })
    expect(resolveCustom('2027-2-1', '2027-03-31', ctx(today))).toEqual({ ok: false, code: 'invalid_range' })
    expect(resolveCustom('', '2027-03-31', ctx(today))).toEqual({ ok: false, code: 'invalid_range' })
    expect(resolveCustom('2027-01-01', '2027-02-29', ctx(today))).toEqual({ ok: false, code: 'invalid_range' })
    expect(resolveCustom('2028-01-01', '2028-02-29', { today: '2028-06-01', fiscalStartMonth: 1 }).ok).toBe(true)
  })

  test('a start after today is refused and an end after today is cut back to today', () => {
    expect(resolveCustom('2027-06-16', '2027-07-01', ctx(today))).toEqual({ ok: false, code: 'range_in_future' })
    expect(resolveCustom('2027-06-01', '2027-12-31', ctx(today))).toEqual({
      ok: true,
      range: { preset: null, from: '2027-06-01', to: today },
    })
    expect(resolveCustom('2027-06-15', '2027-06-15', ctx(today)).ok).toBe(true)
  })

  test('five years is the longest span', () => {
    const exact = resolveCustom(addDays(today, -(MAX_SPAN_DAYS - 1)), today, ctx(today))
    expect(exact.ok).toBe(true)
    expect(resolveCustom(addDays(today, -MAX_SPAN_DAYS), today, ctx(today))).toEqual({ ok: false, code: 'range_too_long' })
  })
})

describe('reading a query', () => {
  const context = ctx('2027-06-15')
  const read = (text: string, list: readonly RangePreset[] = allowed) => parseRange(query(text), context, { allowed: list })

  test('a query with no range gives null so the default applies', () => {
    expect(read('')).toBeNull()
    expect(read('page=2&q=abc')).toBeNull()
  })

  test('a preset resolves', () => {
    expect(read('range=last_year')).toEqual({ ok: true, range: resolvePreset('last_year', context) })
  })

  test('an unknown preset is its own error', () => {
    expect(read('range=forever')).toEqual({ ok: false, code: 'unknown_range_preset' })
    expect(read('range=')).toEqual({ ok: false, code: 'unknown_range_preset' })
  })

  test('all time is refused unless the screen allows it', () => {
    expect(read('range=all_time')).toEqual({ ok: false, code: 'range_preset_not_allowed' })
    expect(read('range=all_time', RANGE_PRESETS)).toEqual({ ok: true, range: resolvePreset('all_time', context) })
  })

  test('dates need both ends and may not be mixed with a preset', () => {
    expect(read('from=2027-01-01')).toEqual({ ok: false, code: 'invalid_range' })
    expect(read('to=2027-01-01')).toEqual({ ok: false, code: 'invalid_range' })
    expect(read('range=this_year&from=2027-01-01&to=2027-02-01')).toEqual({ ok: false, code: 'invalid_range' })
    expect(read('range=this_year&to=2027-02-01')).toEqual({ ok: false, code: 'invalid_range' })
  })

  test('from and to read as a custom range with the same checks as the picker', () => {
    expect(read('from=2027-01-01&to=2027-03-31')).toEqual({
      ok: true,
      range: { preset: null, from: '2027-01-01', to: '2027-03-31' },
    })
    expect(read('from=2027-03-31&to=2027-01-01')).toEqual({ ok: false, code: 'invalid_range' })
    expect(read('from=2027-07-01&to=2027-08-01')).toEqual({ ok: false, code: 'range_in_future' })
    expect(read('from=2020-01-01&to=2027-01-01')).toEqual({ ok: false, code: 'range_too_long' })
    expect(read('from=abc&to=2027-01-01')).toEqual({ ok: false, code: 'invalid_range' })
  })
})

describe('writing a query', () => {
  test('a preset replaces any range, keeps other keys and restarts paging', () => {
    const next = writeRange(query('from=2027-01-01&to=2027-02-01&q=abc&page=3&cursor=zz'), { preset: 'last_30_days' })
    expect(next.toString()).toBe('q=abc&range=last_30_days')
  })

  test('custom dates replace a preset', () => {
    const next = writeRange(query('range=this_year&tab=a'), { from: '2027-01-01', to: '2027-02-01' })
    expect(next.get('range')).toBeNull()
    expect(next.get('from')).toBe('2027-01-01')
    expect(next.get('to')).toBe('2027-02-01')
    expect(next.get('tab')).toBe('a')
  })

  test('what is written reads back as the same range', () => {
    const context = ctx('2027-06-15')
    for (const preset of RANGE_PRESETS) {
      const parsed = parseRange(writeRange(query(''), { preset }), context, { allowed: RANGE_PRESETS })
      expect(parsed).toEqual({ ok: true, range: resolvePreset(preset, context) })
    }
  })
})

describe('month shortcuts', () => {
  test('this month runs to today and last month is whole', () => {
    expect(monthRange('2027-03-15', 0)).toEqual({ from: '2027-03-01', to: '2027-03-15' })
    expect(monthRange('2027-03-15', -1)).toEqual({ from: '2027-02-01', to: '2027-02-28' })
    expect(monthRange('2028-03-15', -1)).toEqual({ from: '2028-02-01', to: '2028-02-29' })
    expect(monthRange('2027-01-05', -1)).toEqual({ from: '2026-12-01', to: '2026-12-31' })
  })
})
