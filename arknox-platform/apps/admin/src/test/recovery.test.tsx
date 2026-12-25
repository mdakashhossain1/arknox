import { render, screen, waitFor } from '@testing-library/react'
import { createMemoryRouter } from 'react-router'
import { RouterProvider } from 'react-router/dom'
import { expect, test, vi } from 'vitest'
import { copyText } from '../copyText'
import { salesApi } from '../data/salesApi'
import { onSessionLost } from '../data/staffApi'
import { m } from '../paraglide/messages'
import { Crash } from '../pages/Crash'
import { reloadOnNewCode } from '../reloadOnce'
import { open, prepare, serve } from './server'

prepare()

test('a screen that fails to draw shows a page with a Reload button', () => {
  vi.spyOn(console, 'error').mockImplementation(() => {})
  const Broken = () => {
    throw new Error('broken')
  }
  render(<RouterProvider router={createMemoryRouter([{ path: '*', element: <Broken />, errorElement: <Crash /> }])} />)
  expect(screen.getByText(m.crash_title())).toBeTruthy()
  expect(screen.getByRole('button', { name: m.quote_reload() })).toBeTruthy()
})

test('missing code reloads the page once, not in a loop', () => {
  const reload = vi.fn()
  const stop = reloadOnNewCode(reload)
  window.dispatchEvent(new Event('vite:preloadError'))
  window.dispatchEvent(new Event('vite:preloadError'))
  expect(reload).toHaveBeenCalledTimes(1)
  stop()
})

test.each(['abc', '2026-13-45', '2026-1-1'])('an audit link with the day %s opens without it', async (day) => {
  const sent = serve('owner', { 'GET /audit': { body: { items: [] } }, 'GET /staff': { body: [] } })
  open(`/audit?from=${day}&to=${day}`)
  expect(await screen.findByRole('heading', { level: 1, name: m.nav_audit() })).toBeTruthy()
  await waitFor(() => expect(sent('GET', '/audit').length).toBeGreaterThan(0))
  expect(sent('GET', '/audit')[0]!.query).toBe('range=all_time')
  expect(screen.getByText(m.range_fallback_notice())).toBeTruthy()
})

test('copying where the browser has no clipboard fails without throwing', async () => {
  vi.stubGlobal('navigator', { ...navigator, clipboard: undefined })
  await expect(copyText('x')).resolves.toBeUndefined()
})

test('every sales call that answers not_found has the session read again', async () => {
  serve('owner', {})
  const lost = vi.fn()
  const stop = onSessionLost(lost)
  await expect(salesApi.lead('x')).rejects.toMatchObject({ code: 'not_found' })
  await expect(salesApi.buildPreview('x')).rejects.toMatchObject({ code: 'not_found' })
  expect(lost).toHaveBeenCalledTimes(2)
  stop()
})
