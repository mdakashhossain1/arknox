import { cleanup, render, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { logoLooks } from '../season/looks'
import { logoStyle, logoVariants } from '../season/logoVariants'

const asks = (queries: string[]) =>
  vi.stubGlobal('matchMedia', (query: string) => ({ matches: queries.includes(query), addEventListener() {}, removeEventListener() {} }))

const fresh = () => import('../season/state')

beforeEach(() => {
  vi.resetModules()
  localStorage.clear()
  delete document.documentElement.dataset.motion
  vi.useFakeTimers({ toFake: ['Date'] })
  asks([])
})

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  vi.unstubAllGlobals()
  history.replaceState(null, '', '/')
})

async function logo() {
  const { SeasonLogo: Fresh } = await import('../season/SeasonLogo')
  return render(<Fresh className="size-8" />)
}

test('a plain day has no logo look and the logo is the plain picture', async () => {
  vi.setSystemTime(new Date(2027, 5, 10))
  expect((await fresh()).todaysLogoLook()).toBeUndefined()
  const { container } = await logo()
  expect(container.querySelector('[data-logo-art]')).toBeNull()
  expect(document.documentElement.dataset.motion).toBeUndefined()
  expect(container.querySelector('img')?.getAttribute('alt')).toBe('')
})

test('a dated look is the logo look, and ?look= forces any look, summer included', async () => {
  vi.setSystemTime(new Date(2027, 0, 1))
  expect((await fresh()).todaysLogoLook()).toBe('new-year')
  vi.resetModules()
  vi.setSystemTime(new Date(2027, 5, 10))
  history.replaceState(null, '', '/?look=summer')
  expect((await fresh()).todaysLogoLook()).toBe('summer')
})

test('an unknown ?look= is ignored and reduced data downloads nothing', async () => {
  vi.setSystemTime(new Date(2027, 5, 10))
  history.replaceState(null, '', '/?look=spring')
  expect((await fresh()).todaysLogoLook()).toBeUndefined()
  vi.resetModules()
  history.replaceState(null, '', '/?look=winter')
  asks(['(prefers-reduced-data: reduce)'])
  expect((await fresh()).todaysLogoLook()).toBeUndefined()
})

test('a look day lays a hidden drawing over the logo and runs it', async () => {
  vi.setSystemTime(new Date(2027, 5, 10))
  history.replaceState(null, '', '/?look=winter')
  const { container } = await logo()
  await waitFor(() => expect(container.querySelector('[data-logo-art="winter"]')).not.toBeNull())
  expect(container.querySelector('[data-logo-art]')?.getAttribute('aria-hidden')).toBe('true')
  expect(document.documentElement.dataset.motion).toBe('on')
})

test('paused, or reduced motion, leaves the drawing still', async () => {
  vi.setSystemTime(new Date(2027, 5, 10))
  history.replaceState(null, '', '/?look=new-year')
  localStorage.setItem('arknox-season-motion', 'off')
  await logo()
  expect(document.documentElement.dataset.motion).toBe('off')
  cleanup()
  localStorage.clear()
  vi.resetModules()
  asks(['(prefers-reduced-motion: reduce)'])
  await logo()
  expect(document.documentElement.dataset.motion).toBe('off')
})

test('every look has a drawing under 3 KB that animates only while data-motion is on', () => {
  expect(Object.keys(logoVariants).sort()).toEqual([...logoLooks].sort())
  for (const look of logoLooks) {
    const variant = logoVariants[look]
    expect(new Blob(Object.values(variant)).size).toBeLessThan(3072)
    expect(variant.css).not.toContain('animation')
    const rules = logoStyle(look).split('@keyframes')[0]
    const gate = rules.indexOf(":root[data-motion='on']")
    expect(gate).toBeGreaterThan(0)
    expect(rules.slice(0, gate)).not.toContain('animation')
  }
})

