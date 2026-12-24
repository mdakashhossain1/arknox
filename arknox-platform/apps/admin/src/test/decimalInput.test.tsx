import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { useState } from 'react'
import { afterEach, expect, test } from 'vitest'
import { Field, FieldLabel } from '@/components/ui/field'
import { DecimalInput } from '../components/DecimalInput'
import { MoneyField } from '../components/MoneyField'
import { commaDecimal } from '../digits'
import { getLocale, overwriteGetLocale } from '../paraglide/runtime'

const locale = getLocale
afterEach(() => {
  cleanup()
  overwriteGetLocale(locale)
})

test('a comma is a decimal point unless it groups digits', () => {
  expect([',50', '12,5', '₹12,50', '1,00,000,5', '١٢,٥'].map(commaDecimal)).toEqual([0.5, 12.5, 12.5, 100_000.5, 12.5])
  // Grouping, also in the middle of an edit of a formatted amount: the field reads these itself.
  expect(['1,250', '1,00,000', '₹1,250.50', '₹1,25.00', '12.50', '', '\u200f1,250.00\u00a0د.إ.\u200f'].map(commaDecimal)).toEqual(Array(7).fill(undefined))
  expect(commaDecimal('1.250,50')).toBeNaN()
})

function Amount({ currency = 'INR', start = null }: { currency?: string; start?: number | null }) {
  const [value, setValue] = useState<number | null>(start)
  return (
    <>
      <MoneyField name="amount" label="Amount" currency={currency} value={value} onValueChange={setValue} />
      <output>{String(value)}</output>
    </>
  )
}

const stored = () => screen.getByRole('status').textContent
const field = () => screen.getByLabelText<HTMLInputElement>('Amount')

test.each([
  ['12,50', '1250', '₹12.50'],
  ['1,250', '125000', '₹1,250.00'],
  ['1,00,000.5', '10000050', '₹100,000.50'],
  ['12.50', '1250', '₹12.50'],
  ['1.250,50', 'null', ''],
])('an amount typed as %s is kept as %s', async (typed, minor, shown) => {
  const user = userEvent.setup()
  render(<Amount />)
  await user.type(field(), typed)
  expect(stored()).toBe(minor)
  expect(field().value).toBe(typed)
  await user.tab()
  expect(stored()).toBe(minor)
  expect(field().value).toBe(shown)
})

test('a pasted decimal comma is read the same way, and the arrows wait until the field is left', async () => {
  const user = userEvent.setup()
  render(<Amount />)
  await user.click(field())
  await user.paste('12,50')
  expect(stored()).toBe('1250')
  await user.keyboard('{ArrowUp}')
  expect(stored()).toBe('1250')
  await user.tab()
  await user.click(field())
  await user.keyboard('{ArrowUp}')
  expect(stored()).toBe('1350')
})

test('taking a digit out of a formatted amount keeps its grouping comma', async () => {
  const user = userEvent.setup()
  render(<Amount start={125_000} />)
  await user.type(field(), '{Backspace}', { initialSelectionStart: 6, initialSelectionEnd: 6 })
  expect(field().value).toBe('₹1,25.00')
  expect(stored()).toBe('12500')
})

test('an amount in Arabic takes a decimal comma beside a currency written with dots', async () => {
  overwriteGetLocale(() => 'ar')
  const user = userEvent.setup()
  render(<Amount currency="AED" start={100} />)
  const { value } = field()
  const digit = value.search(/[1١]/)
  await user.type(field(), '12,50', { initialSelectionStart: digit, initialSelectionEnd: digit + 4 })
  expect(stored()).toBe('1250')
})

test('a currency without decimals has no decimal comma', async () => {
  const user = userEvent.setup()
  render(<Amount currency="JPY" start={1250} />)
  await user.type(field(), '{Backspace}', { initialSelectionStart: 6, initialSelectionEnd: 6 })
  expect(stored()).toBe('125')
})

test('a percentage takes a decimal comma within its limit', async () => {
  function Percent() {
    const [value, setValue] = useState<number | null>(null)
    return (
      <Field>
        <FieldLabel>Amount</FieldLabel>
        <DecimalInput min={0} max={100} format={{ maximumFractionDigits: 2 }} value={value} onValueChange={setValue} />
        <output>{String(value)}</output>
      </Field>
    )
  }
  const user = userEvent.setup()
  render(<Percent />)
  await user.type(field(), '12,5')
  await user.tab()
  expect(stored()).toBe('12.5')
  expect(field().value).toBe('12.5')
  await user.clear(field())
  await user.type(field(), '150,5')
  expect(stored()).toBe('100')
})
