import { expect, test } from 'vitest'
import { splitPayment, type Due } from '../projects/split'

const dues: Due[] = [
  { pid: 'late', title: 'Launch', dueOn: '2027-03-01', open: 1_000 },
  { pid: 'old', title: 'Design', dueOn: '2027-01-01', open: 2_500 },
  { pid: 'waiting', title: 'Hosting', dueOn: '2026-12-01', open: 0 },
]
const shares = (amount: number) =>
  splitPayment(dues, amount).map(({ instalmentPid, amount, settles }) => [instalmentPid, amount, settles])

test('the oldest instalment is filled first and the last one partly', () => {
  expect(shares(3_000)).toEqual([
    ['old', 2_500, true],
    ['late', 500, false],
  ])
})

test('what is left after every instalment goes to the balance', () => {
  expect(shares(3_501)).toEqual([
    ['old', 2_500, true],
    ['late', 1_000, true],
    [null, 1, false],
  ])
})

test('the parts always add up to the amount, to the minor unit', () => {
  for (let amount = 0; amount <= 5_000; amount += 7) {
    expect(splitPayment(dues, amount).reduce((total, part) => total + part.amount, 0)).toBe(amount)
  }
})
