import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { m } from '../paraglide/messages'
import { forgetSession, lastOrganizationKey } from '../session'
import { serve } from './billing'

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  localStorage.clear()
  sessionStorage.clear()
})

test('forgetting a session clears the remembered organization, carts and chosen ranges', () => {
  localStorage.setItem(lastOrganizationKey, 'o-a')
  localStorage.setItem('arknox.cart.o-a', '["p1"]')
  localStorage.setItem('arknox.theme', 'dark')
  sessionStorage.setItem('range:projects', 'last_30_days')
  forgetSession()
  expect(localStorage.getItem(lastOrganizationKey)).toBeNull()
  expect(localStorage.getItem('arknox.cart.o-a')).toBeNull()
  expect(sessionStorage.getItem('range:projects')).toBeNull()
  expect(localStorage.getItem('arknox.theme')).toBe('dark')
})

test('signing out forgets the remembered organization', async () => {
  serve('owner')
  localStorage.setItem(lastOrganizationKey, 'o1')
  window.history.pushState(null, '', '/account')
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.sign_out() }))
  await waitFor(() => expect(localStorage.getItem(lastOrganizationKey)).toBeNull())
})

test('an organization address the session cannot see falls back to the organization it can', async () => {
  serve('owner')
  window.history.pushState(null, '', '/o/someone-elses')
  render(<App />)
  await waitFor(() => expect(window.location.pathname).toBe('/o/o1'))
})
