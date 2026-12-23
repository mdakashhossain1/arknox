import { expect, test } from 'vitest'
import type { QuoteDocument, QuoteStage } from '../data'
import { taxOf } from '../data/projectMath'
import { hasProblems, lineAmount, quoteProblems, quoteTotals, stageAmounts, taxKind } from '../data/salesMath'

const stage = (changes: Partial<QuoteStage>): QuoteStage => ({ pid: 's1', title: 'Stage', basis: 'percent', percent: 100, amount: 0, due: 'acceptance', ...changes })
const document = (changes: Partial<QuoteDocument> = {}): QuoteDocument => ({
  clientPid: 'c1',
  title: 'Website',
  currency: 'INR',
  validUntil: '2027-01-04',
  language: 'en',
  lines: [{ pid: 'l1', name: 'Work', sac: '', quantity: 1, unit: 'hour', rate: 100_000, details: '' }],
  discount: 0,
  tax: 'auto',
  stages: [],
  sections: [],
  terms: '',
  show: { company: true, certificates: true, bank: true, signature: true },
  ...changes,
})
const india = { country: 'IN', state: 'TR' }

test('amounts round half up in whole hundredths, as the server does', () => {
  // The server's own test: 1.5 x 333.33 = 499.995.
  expect(lineAmount({ quantity: 1.5, rate: 33_333 })).toBe(50_000)
  // 1.15 x 50 is 57.4999... in floating point; the server counts 115 hundredths and gets 58.
  expect(lineAmount({ quantity: 1.15, rate: 50 })).toBe(58)
  expect(taxOf(5_005, 1800)).toBe(901)
  // Past what a double can hold exactly.
  expect(taxOf(9_999_999_999_999, 1833)).toBe(1_833_000_000_000)
})

test('percentages that make 100% in hundredths close exactly on the last stage', () => {
  const parts = [33.33, 33.33, 33.34].map((percent, index) => stage({ pid: `s${index}`, percent }))
  expect(stageAmounts(parts, 100_001).reduce((sum, amount) => sum + amount, 0)).toBe(100_001)
  // 0.1 + 0.2 + 99.7 is not 100 in floating point.
  const odd = [0.1, 0.2, 99.7].map((percent, index) => stage({ pid: `s${index}`, percent }))
  expect(stageAmounts(odd, 333)).toEqual([0, 1, 332])
})

test('the tax is split only inside one Indian state', () => {
  expect(taxKind('auto', india, { country: 'IN', state: 'tr' })).toBe('local')
  expect(taxKind('auto', india, { country: 'IN', state: 'WB' })).toBe('interstate')
  expect(taxKind('auto', { country: 'IN', state: '' }, { country: 'IN', state: '' })).toBe('interstate')
  expect(taxKind('auto', { country: 'AE', state: 'DU' }, { country: 'AE', state: 'DU' })).toBe('interstate')
  const { taxes } = quoteTotals(document(), 1833, india, india)
  expect(taxes.map((tax) => tax.rate)).toEqual([916, 917])
  expect(taxes[0]!.amount + taxes[1]!.amount).toBe(18_330)
})

test('what the server refuses in a draft is found by its row', () => {
  const problems = (changes: Partial<QuoteDocument>) => {
    const next = document(changes)
    return quoteProblems(next, quoteTotals(next, 1800, india, india))
  }
  expect(hasProblems(problems({}))).toBe(false)
  expect(problems({ discount: 100_000 }).discount).toBe(true)
  expect(problems({ discount: 99_999 }).discount).toBe(false)
  expect(problems({ stages: [stage({ due: 'date' })] }).stages).toEqual({ s1: { date: true } })
  expect(problems({ stages: [stage({ basis: 'amount', amount: 0 })] }).stages).toEqual({ s1: { amount: 'zero' } })
  expect(problems({ stages: [stage({ percent: 33.333 })] }).stages).toEqual({ s1: { amount: 'decimals' } })
  expect(problems({ stages: [stage({ basis: 'amount', amount: 100_001 })] }).over).toBe(true)
  const line = document().lines[0]!
  expect(problems({ lines: [{ ...line, quantity: 1.555 }] }).quantities).toEqual({ l1: 'decimals' })
  expect(problems({ lines: [{ ...line, quantity: 0 }] }).quantities).toEqual({ l1: 'zero' })
  expect(problems({ lines: [{ ...line, quantity: 0.3 }] }).quantities).toEqual({})
  expect(problems({ lines: [{ ...line, quantity: 1_000_000 }] }).quantities).toEqual({})
  expect(problems({ lines: [{ ...line, quantity: 1_000_000.01 }] }).quantities).toEqual({ l1: 'large' })
  expect(problems({ stages: [stage({ percent: 100.01 })] }).stages).toEqual({ s1: { amount: 'large' } })
})

test('details are counted by their text without tags, and by their lines', () => {
  const details = (html: string) => {
    const next = document({ lines: [{ ...document().lines[0]!, details: html }] })
    return quoteProblems(next, quoteTotals(next, 1800, india, india)).details
  }
  expect(details(`<p><strong>${'&amp;'.repeat(2_000)}</strong></p>`)).toEqual({})
  expect(details(`<p>${'न'.repeat(2_001)}</p>`)).toEqual({ l1: { kind: 'text', count: 2_001 } })
  expect(details('<p>a</p>'.repeat(40))).toEqual({})
  const item = '<ul><li><p>b</p></li></ul>'
  expect(details(item.repeat(40))).toEqual({})
  expect(details(`<h2>a</h2>${item.repeat(38)}<p>c<br>d</p>`)).toEqual({ l1: { kind: 'lines', count: 41 } })
})
