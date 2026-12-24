import { act, cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import config from '../../../web/astro.config.mjs?raw'
import { defaultSiteUrl, siteLink } from '../links'
import { m } from '../paraglide/messages'
import ProductPreview from '../preview/ProductPreview'
import { timing } from '../preview/timing'

function media(reducedMotion: boolean) {
  vi.stubGlobal('matchMedia', (query: string) => ({
    matches: reducedMotion && query.includes('reduced-motion'),
    addEventListener() {},
    removeEventListener() {},
  }))
}

const scene = () => document.querySelector('[data-scene]')!.getAttribute('data-scene')

function advanceOneStep() {
  for (const duration of [timing.dwell, timing.move, timing.click]) act(() => void vi.advanceTimersByTime(duration))
}

beforeEach(() => {
  vi.useFakeTimers()
  media(false)
})

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

test('advances by itself until paused, and resumes on play', () => {
  render(<ProductPreview />)
  advanceOneStep()
  expect(scene()).toBe('keys')

  fireEvent.click(screen.getByRole('button', { name: m.preview_pause() }))
  advanceOneStep()
  expect(scene()).toBe('keys')

  fireEvent.click(screen.getByRole('button', { name: m.preview_play() }))
  advanceOneStep()
  expect(scene()).toBe('email')
})

test('stays still while the pointer is over it', () => {
  render(<ProductPreview />)
  fireEvent.pointerEnter(screen.getByTestId('preview-body'))
  advanceOneStep()
  expect(scene()).toBe('home')
})

test('with reduced motion there is no pointer, no pause button and no auto-advance', () => {
  media(true)
  render(<ProductPreview />)
  advanceOneStep()
  expect(scene()).toBe('home')
  expect(screen.queryByTestId('preview-pointer')).toBeNull()
  expect(screen.queryByRole('button', { name: m.preview_pause() })).toBeNull()

  fireEvent.click(screen.getByRole('button', { name: new RegExp(m.menu_sms()) }))
  expect(scene()).toBe('sms')
})

test('site links follow the web app address and locale prefix', () => {
  expect(config).toContain(`site: '${defaultSiteUrl}'`)
  expect(siteLink('privacy', 'en')).toBe(`${defaultSiteUrl}/privacy`)
  expect(siteLink('terms', 'hi')).toBe(`${defaultSiteUrl}/hi/terms`)
  expect(siteLink('contact', 'ar')).toBe(`${defaultSiteUrl}/ar/contact`)
})

test('only products that do not exist yet are marked coming soon', () => {
  render(<ProductPreview />)
  const tile = (label: string) => screen.getByText(label, { selector: 'li span' }).closest('li')!.textContent
  for (const label of [m.menu_projects(), m.menu_services(), m.menu_store(), m.menu_balance(), m.menu_api_keys()]) {
    expect(tile(label)).not.toContain(m.preview_soon())
  }
  expect(tile(m.menu_hosting())).toContain(m.preview_soon())
})
