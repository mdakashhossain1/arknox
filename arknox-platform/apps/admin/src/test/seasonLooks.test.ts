import { describe, expect, test } from 'vitest'
import { lookFor } from '../season/looks'

const on = (month: number, day: number, zone: string) => lookFor(new Date(2027, month - 1, day), zone)

describe('which look a person sees', () => {
  test('winter runs over the new year and ends earlier in India', () => {
    expect(on(11, 30, 'Asia/Kolkata')).toBeUndefined()
    expect(on(12, 1, 'Asia/Kolkata')).toBe('winter')
    expect(on(2, 9, 'Asia/Calcutta')).toBe('winter')
    expect(on(2, 10, 'Asia/Kolkata')).toBeUndefined()
    expect(on(2, 28, 'Europe/London')).toBe('winter')
    expect(on(1, 15, 'America/Indianapolis')).toBe('winter')
    expect(on(1, 15, 'America/Kentucky/Louisville')).toBe('winter')
    expect(on(3, 1, 'America/New_York')).toBeUndefined()
  })

  test('the new year comes before winter, everywhere', () => {
    for (const zone of ['Asia/Kolkata', 'Asia/Dubai', 'Australia/Sydney', 'UTC']) {
      expect(on(12, 31, zone)).toBe('new-year')
      expect(on(1, 2, zone)).toBe('new-year')
    }
    expect(on(1, 3, 'Asia/Kolkata')).toBe('winter')
  })

  test('the south has its winter in June, and warm countries have none', () => {
    expect(on(7, 1, 'Australia/Sydney')).toBe('winter')
    expect(on(12, 25, 'Pacific/Auckland')).toBeUndefined()
    expect(on(12, 25, 'Asia/Dubai')).toBeUndefined()
    expect(on(7, 1, 'Asia/Kolkata')).toBeUndefined()
    expect(on(12, 25, '')).toBeUndefined()
  })
})
