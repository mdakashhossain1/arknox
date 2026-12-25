import { act, cleanup, render, waitFor } from '@testing-library/react'
import { MemoryRouter } from 'react-router'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { SeasonLook } from '../season/SeasonLook'
import { openStage } from '../season/stage'
import { todaysLook } from '../season/state'
import type { Look } from '../season/looks'

vi.mock('../season/stage', () => ({ openStage: vi.fn() }))
vi.mock('../season/state', async (original) => ({ ...(await original<typeof import('../season/state')>()), todaysLook: vi.fn() }))

const stage = { setMoving: vi.fn(), close: vi.fn() }
function show(path = '/o/home', look?: Look) {
  vi.mocked(todaysLook).mockReturnValue(look)
  return render(
    <MemoryRouter initialEntries={[path]}>
      <SeasonLook />
    </MemoryRouter>,
  )
}

beforeEach(() => {
  vi.mocked(openStage).mockReturnValue(stage)
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() {}, removeEventListener() {} }))
})

afterEach(() => {
  cleanup()
  localStorage.clear()
  vi.clearAllMocks()
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

test('a plain day renders nothing and loads nothing', async () => {
  const { container } = show('/o/home', undefined)
  expect(container.innerHTML).toBe('')
  expect(openStage).not.toHaveBeenCalled()
})

test('a look day draws a hidden canvas that the pointer passes through', async () => {
  const { container } = show('/o/home', 'winter')
  const layer = container.querySelector('[data-season-look]')!
  expect(layer.getAttribute('data-season-look')).toBe('winter')
  expect(layer.getAttribute('aria-hidden')).toBe('true')
  expect(layer.className).toContain('pointer-events-none')
  expect(layer.querySelector('canvas')).not.toBeNull()
  await waitFor(() => expect(openStage).toHaveBeenCalledTimes(1))
  expect(stage.setMoving).toHaveBeenCalledWith(true)
})

test('a saved pause keeps the canvas but stops the movement', async () => {
  localStorage.setItem('arknox-season-motion', 'off')
  const { container } = show('/o/home', 'new-year')
  expect(container.querySelector('[data-season-look="new-year"]')!.getAttribute('data-state')).toBe('paused')
  await waitFor(() => expect(stage.setMoving).toHaveBeenCalledWith(false))
  expect(stage.setMoving).not.toHaveBeenCalledWith(true)
})

test('reduced motion starts paused', async () => {
  vi.stubGlobal('matchMedia', (query: string) => ({ matches: query.includes('reduced-motion'), addEventListener() {}, removeEventListener() {} }))
  const { container } = show('/o/home', 'winter')
  expect(container.querySelector('[data-season-look]')!.getAttribute('data-state')).toBe('paused')
})

test('the plain screens get no look', async () => {
  const { container } = show('/account/security', 'winter')
  expect(container.innerHTML).toBe('')
  expect(openStage).not.toHaveBeenCalled()
})

test('it steps aside while a dialog is open and returns after', async () => {
  const { container } = show('/o/home', 'winter')
  expect(container.querySelector('[data-season-look]')).not.toBeNull()
  await waitFor(() => expect(openStage).toHaveBeenCalled())
  const dialog = document.createElement('div')
  dialog.dataset.slot = 'dialog-popup'
  await act(async () => {
    document.body.append(dialog)
  })
  await waitFor(() => expect(container.querySelector('[data-season-look]')).toBeNull())
  expect(stage.close).toHaveBeenCalled()
  await act(async () => {
    dialog.remove()
  })
  await waitFor(() => expect(container.querySelector('[data-season-look]')).not.toBeNull())
})

test('it also steps aside for the payment window', async () => {
  const { container } = show('/o/home', 'winter')
  const checkout = document.createElement('div')
  checkout.className = 'razorpay-container'
  await act(async () => {
    document.body.append(checkout)
  })
  await waitFor(() => expect(container.querySelector('[data-season-look]')).toBeNull())
})
