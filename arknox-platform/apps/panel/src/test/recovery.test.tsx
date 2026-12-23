import { cleanup, render, screen } from '@testing-library/react'
import { createMemoryRouter } from 'react-router'
import { RouterProvider } from 'react-router/dom'
import { afterEach, expect, test, vi } from 'vitest'
import { m } from '../paraglide/messages'
import { reloadOnNewCode } from '../reloadOnce'
import { Crash } from '../shell/Crash'

afterEach(() => {
  cleanup()
  sessionStorage.clear()
  vi.restoreAllMocks()
})

test('a screen that fails to draw shows a page with a Reload button', () => {
  vi.spyOn(console, 'error').mockImplementation(() => {})
  const Broken = () => {
    throw new Error('broken')
  }
  render(<RouterProvider router={createMemoryRouter([{ path: '*', element: <Broken />, errorElement: <Crash /> }])} />)
  expect(screen.getByRole('heading', { name: m.crash_title() })).toBeTruthy()
  expect(screen.getByRole('button', { name: m.crash_reload() })).toBeTruthy()
})

test('missing code reloads the page once, not in a loop', () => {
  const reload = vi.fn()
  const stop = reloadOnNewCode(reload)
  window.dispatchEvent(new Event('vite:preloadError'))
  window.dispatchEvent(new Event('vite:preloadError'))
  expect(reload).toHaveBeenCalledTimes(1)
  stop()
})
