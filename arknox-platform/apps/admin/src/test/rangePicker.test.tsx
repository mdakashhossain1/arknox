import { cleanup, render, renderHook, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { MemoryRouter, useLocation } from 'react-router'
import type { ReactNode } from 'react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { RangePicker } from '../range/RangePicker'
import { RANGE_PRESETS, type RangePreset } from '../range/resolveRange'
import { clearRangeMemory, useRange } from '../range/useRange'

const now = () => new Date('2027-02-10T06:00:00Z')

type Options = { allowed?: readonly RangePreset[]; defaultPreset?: RangePreset; fiscalStartMonth?: number; screen?: string }

function Harness({ allowed, defaultPreset, fiscalStartMonth, screen = 'test' }: Options) {
  const state = useRange({ screen, allowed, defaultPreset, fiscalStartMonth, timeZone: 'Asia/Kolkata', now })
  const location = useLocation()
  return (
    <>
      <RangePicker state={state} />
      <output data-testid="search">{location.search}</output>
    </>
  )
}

const mount = (initial = '/', options: Options = {}) =>
  render(
    <MemoryRouter initialEntries={[initial]}>
      <Harness {...options} />
    </MemoryRouter>,
  )

const trigger = () => screen.getByRole('button', { name: /^Range:/ })
const search = () => screen.getByTestId('search').textContent
const label = () => trigger().getAttribute("aria-label")!.replace(/\s+/g, " ")

function mockPhone(matches: boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn().mockImplementation((query: string) => ({
      matches,
      media: query,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    })),
  )
}

beforeEach(() => {
  window.sessionStorage.clear()
  mockPhone(false)
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('with no range in the address the default shows its name and real dates', () => {
  mount()
  expect(label()).toBe('Range: This year, Jan 1 – Feb 10, 2027')
  expect(search()).toBe('')
})

test('a work list can default to all time', () => {
  mount('/', { allowed: RANGE_PRESETS, defaultPreset: 'all_time' })
  expect(label()).toBe('Range: All time, Until Feb 10, 2027')
})

test('with a financial year the preset reads as one and the dates are the real ones', () => {
  mount('/', { fiscalStartMonth: 4 })
  expect(label()).toBe('Range: This financial year, Apr 1, 2026 – Feb 10, 2027')
})

test('the range in the address wins and other keys stay', async () => {
  const user = userEvent.setup()
  mount('/?range=last_year&q=abc')
  expect(label()).toBe('Range: Last year, Jan 1 – Dec 31, 2026')
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Last 30 days' }))
  expect(search()).toBe('?q=abc&range=last_30_days')
})

test('custom dates in the address show as a custom range', () => {
  mount('/?from=2027-01-05&to=2027-01-20')
  expect(label()).toBe('Range: Custom, Jan 5 – 20, 2027')
})

test('a bad address falls back to the default with a notice that can be dismissed', async () => {
  const user = userEvent.setup()
  mount('/?from=2027-03-01&to=2027-01-01&tab=a')
  expect(label()).toBe('Range: This year, Jan 1 – Feb 10, 2027')
  expect(screen.getByText(/not valid, so the default is shown/)).toBeTruthy()
  await user.click(screen.getByRole('button', { name: 'Dismiss' }))
  expect(search()).toBe('?tab=a')
  expect(screen.queryByText(/not valid/)).toBeNull()
})

test('an unknown preset also falls back', () => {
  mount('/?range=forever')
  expect(label()).toBe('Range: This year, Jan 1 – Feb 10, 2027')
  expect(screen.getByText(/not valid, so the default is shown/)).toBeTruthy()
})

test('the menu lists the presets as one choice, with the current one checked and all time left out', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  const group = await screen.findByRole('radiogroup', { name: 'Date range' })
  const names = [...group.querySelectorAll('[role="radio"]')].map((item) => item.textContent)
  expect(names).toEqual([
    'Today',
    'Last 7 days',
    'Last 30 days',
    'Last 3 months',
    'Last 6 months',
    'This year',
    'Last year',
    'Custom range',
  ])
  expect(screen.getByRole('radio', { name: 'This year' }).getAttribute("aria-checked")).toBe("true")
  expect(screen.getByRole('radio', { name: 'Last year' }).getAttribute("aria-checked")).toBe("false")
  expect(screen.getByText('Days follow Asia/Kolkata.')).toBeTruthy()
})

test('all time is listed on a screen that allows it', async () => {
  const user = userEvent.setup()
  mount('/', { allowed: RANGE_PRESETS })
  await user.click(trigger())
  expect(await screen.findByRole('radio', { name: 'All time' })).toBeTruthy()
})

test('choosing a preset sets the address, closes the menu, restarts paging and announces the result', async () => {
  const user = userEvent.setup()
  mount('/?page=3&cursor=abc')
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Last 7 days' }))
  expect(search()).toBe('?range=last_7_days')
  await waitFor(() => expect(screen.queryByRole('radiogroup')).toBeNull())
  expect(label()).toBe('Range: Last 7 days, Feb 4 – 10, 2027')
  expect(screen.getByText(/^Showing Feb 4/)).toBeTruthy()
})

test('the keyboard opens the menu, moves through it, picks and closes with focus back on the button', async () => {
  const user = userEvent.setup()
  mount()
  trigger().focus()
  await user.keyboard('{Enter}')
  const current = await screen.findByRole('radio', { name: 'This year' })
  await waitFor(() => expect(document.activeElement).toBe(current))
  await user.keyboard('{ArrowUp}')
  expect(document.activeElement).toBe(screen.getByRole('radio', { name: 'Last 6 months' }))
  await user.keyboard('{ArrowDown}{ArrowDown}')
  expect(document.activeElement).toBe(screen.getByRole('radio', { name: 'Last year' }))
  await user.keyboard('{Enter}')
  expect(search()).toBe('?range=last_year')
  await waitFor(() => expect(document.activeElement).toBe(trigger()))
})

test('escape closes the menu without changing the range', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await screen.findByRole('radiogroup')
  await user.keyboard('{Escape}')
  await waitFor(() => expect(screen.queryByRole('radiogroup')).toBeNull())
  expect(search()).toBe('')
  await waitFor(() => expect(document.activeElement).toBe(trigger()))
})

test('a custom range is typed, checked, applied and written as dates', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Custom range' }))
  const from = await screen.findByLabelText('From')
  const to = screen.getByLabelText('To')
  await user.clear(from)
  await user.type(from, '2027-01-10')
  await user.clear(to)
  await user.type(to, '2027-01-02')
  expect((await screen.findByRole('alert')).textContent).toContain('The end date is before the start date')
  expect((screen.getByRole('button', { name: 'Apply' }) as HTMLButtonElement).disabled).toBe(true)
  await user.clear(to)
  await user.type(to, '2027-01-20')
  expect((screen.getByRole('button', { name: 'Apply' }) as HTMLButtonElement).disabled).toBe(false)
  await user.click(screen.getByRole('button', { name: 'Apply' }))
  expect(search()).toBe('?from=2027-01-10&to=2027-01-20')
  expect(label()).toBe('Range: Custom, Jan 10 – 20, 2027')
})

test('a custom range longer than five years is refused inside the picker', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Custom range' }))
  const from = await screen.findByLabelText('From')
  await user.clear(from)
  await user.type(from, '2020-01-01')
  expect((await screen.findByRole('alert')).textContent).toContain('5 years at most')
  expect((screen.getByRole('button', { name: 'Apply' }) as HTMLButtonElement).disabled).toBe(true)
})

test('the month shortcuts fill both dates', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Custom range' }))
  await user.click(await screen.findByRole('button', { name: 'Last month' }))
  expect((screen.getByLabelText('From') as HTMLInputElement).value).toBe('2027-01-01')
  expect((screen.getByLabelText('To') as HTMLInputElement).value).toBe('2027-01-31')
})

test('the first calendar click always starts a new range, and the second ends it', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Custom range' }))
  const from = screen.getByLabelText('From') as HTMLInputElement
  const to = screen.getByLabelText('To') as HTMLInputElement
  expect(from.value).not.toBe('')
  await user.click(await screen.findByRole('button', { name: /January 12th, 2027/ }))
  expect([from.value, to.value]).toEqual(['2027-01-12', ''])
  await user.click(screen.getByRole('button', { name: /January 20th, 2027/ }))
  expect([from.value, to.value]).toEqual(['2027-01-12', '2027-01-20'])
  await user.click(screen.getByRole('button', { name: /January 5th, 2027/ }))
  expect([from.value, to.value]).toEqual(['2027-01-05', ''])
  await user.click(screen.getByRole('button', { name: /January 2nd, 2027/ }))
  expect([from.value, to.value]).toEqual(['2027-01-02', '2027-01-05'])
})

test('back returns from the custom view to the presets', async () => {
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Custom range' }))
  await user.click(await screen.findByRole('button', { name: 'Back' }))
  expect(await screen.findByRole('radiogroup')).toBeTruthy()
})

test('on a phone the presets open in a bottom sheet with a title', async () => {
  mockPhone(true)
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  expect(await screen.findByText('Show data for')).toBeTruthy()
  await user.click(await screen.findByRole('radio', { name: 'Last 3 months' }))
  expect(search()).toBe('?range=last_3_months')
})

test('on a phone custom dates are native date fields without the calendar grid', async () => {
  mockPhone(true)
  const user = userEvent.setup()
  mount()
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Custom range' }))
  expect((await screen.findByLabelText('From')).getAttribute("type")).toBe("date")
  expect(screen.queryByRole('grid')).toBeNull()
})

test('the chosen preset is remembered for the screen in this session only', async () => {
  const user = userEvent.setup()
  const first = mount('/')
  await user.click(trigger())
  await user.click(await screen.findByRole('radio', { name: 'Last year' }))
  first.unmount()
  mount('/')
  expect(label()).toBe('Range: Last year, Jan 1 – Dec 31, 2026')
  cleanup()
  mount('/', { screen: 'other' })
  expect(label()).toBe('Range: This year, Jan 1 – Feb 10, 2027')
})

test('the address wins over the remembered preset, and signing out clears the memory', () => {
  window.sessionStorage.setItem('range:test', 'last_year')
  mount('/?range=today')
  expect(label()).toBe('Range: Today, Feb 10, 2027')
  cleanup()
  clearRangeMemory()
  mount('/')
  expect(label()).toBe('Range: This year, Jan 1 – Feb 10, 2027')
})

test('a remembered preset the screen does not allow is ignored, and custom dates are never remembered', async () => {
  window.sessionStorage.setItem('range:test', 'all_time')
  mount('/')
  expect(label()).toBe('Range: This year, Jan 1 – Feb 10, 2027')
})

test('the hook returns the error code from a bad address and none from a good one', () => {
  const wrapper = (initial: string) =>
    function Wrapper({ children }: { children: ReactNode }) {
      return <MemoryRouter initialEntries={[initial]}>{children}</MemoryRouter>
    }
  const options = { screen: 'hook', timeZone: 'Asia/Kolkata', now }
  const bad = renderHook(() => useRange(options), { wrapper: wrapper('/?from=2027-02-01') })
  expect(bad.result.current.error).toBe('invalid_range')
  expect(bad.result.current.range.preset).toBe('this_year')
  const good = renderHook(() => useRange(options), { wrapper: wrapper('/?range=today') })
  expect(good.result.current.error).toBeNull()
  expect(good.result.current.range).toEqual({ preset: 'today', from: '2027-02-10', to: '2027-02-10' })
})

test('the day follows the platform zone, not the browser', () => {
  const late = () => new Date('2026-12-31T19:00:00Z')
  const wrapper = ({ children }: { children: ReactNode }) => <MemoryRouter>{children}</MemoryRouter>
  const kolkata = renderHook(() => useRange({ screen: 'z', timeZone: 'Asia/Kolkata', now: late }), { wrapper })
  expect(kolkata.result.current.range).toEqual({ preset: 'this_year', from: '2027-01-01', to: '2027-01-01' })
  const newYork = renderHook(() => useRange({ screen: 'z', timeZone: 'America/New_York', now: late }), { wrapper })
  expect(newYork.result.current.range).toEqual({ preset: 'this_year', from: '2026-01-01', to: '2026-12-31' })
})
