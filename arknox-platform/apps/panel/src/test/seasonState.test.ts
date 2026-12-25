import { afterEach, beforeEach, expect, test, vi } from 'vitest'

const asks = (queries: string[]) =>
  vi.stubGlobal('matchMedia', (query: string) => ({ matches: queries.includes(query), addEventListener() {}, removeEventListener() {} }))

const fresh = () => import('../season/state')

beforeEach(() => {
  vi.resetModules()
  localStorage.clear()
  vi.useFakeTimers({ toFake: ['Date'] })
  asks([])
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  history.replaceState(null, '', '/')
})

test('a plain day has no look', async () => {
  vi.setSystemTime(new Date(2027, 5, 10))
  expect((await fresh()).todaysLook()).toBeUndefined()
})

test('a look day has its look, and ?look= forces one', async () => {
  vi.setSystemTime(new Date(2027, 0, 1))
  expect((await fresh()).todaysLook()).toBe('new-year')
  vi.resetModules()
  vi.setSystemTime(new Date(2027, 5, 10))
  history.replaceState(null, '', '/?look=winter')
  const state = await fresh()
  expect(state.todaysLook()).toBe('winter')
  history.replaceState(null, '', '/o/somewhere')
  expect(state.todaysLook()).toBe('winter')
})

test('an unknown ?look= is ignored', async () => {
  vi.setSystemTime(new Date(2027, 5, 10))
  history.replaceState(null, '', '/?look=spring')
  expect((await fresh()).todaysLook()).toBeUndefined()
})

test('reduced data means no look, even when forced', async () => {
  vi.setSystemTime(new Date(2027, 0, 1))
  history.replaceState(null, '', '/?look=winter')
  asks(['(prefers-reduced-data: reduce)'])
  expect((await fresh()).todaysLook()).toBeUndefined()
})

test('reduced motion starts paused, and a saved choice wins', async () => {
  asks(['(prefers-reduced-motion: reduce)'])
  const state = await fresh()
  expect(state.isMoving()).toBe(false)
  state.setMoving(true)
  expect(state.isMoving()).toBe(true)
  expect(localStorage.getItem('arknox-season-motion')).toBe('on')
  state.setMoving(false)
  expect(localStorage.getItem('arknox-season-motion')).toBe('off')
})
