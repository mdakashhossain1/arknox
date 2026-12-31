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

test('an ended session with a remembered organization goes to sign in once and forgets the organization', async () => {
  const { calls } = serve('owner', { answers: { 'GET /auth/current': { status: 401, body: { error: 'unauthorized' } } } })
  localStorage.setItem(lastOrganizationKey, 'o1')
  window.history.pushState(null, '', '/o/o1/balance')
  render(<App />)
  expect(await screen.findByRole('heading', { name: m.auth_login_title() })).toBeTruthy()
  await new Promise((resolve) => setTimeout(resolve, 50))
  expect(window.location.pathname).toBe('/login')
  expect(localStorage.getItem(lastOrganizationKey)).toBeNull()
  expect(calls.filter((call) => call.path === '/auth/current')).toHaveLength(1)
  expect(calls.some((call) => call.path.startsWith('/organizations'))).toBe(false)
})

test('a session that ends while a page loads goes to sign in without reloading or asking again', async () => {
  const { calls } = serve('owner', { answers: { 'GET /organizations': { status: 401, body: { error: 'unauthorized' } } } })
  localStorage.setItem(lastOrganizationKey, 'o1')
  window.history.pushState(null, '', '/o/o1/balance')
  render(<App />)
  expect(await screen.findByRole('heading', { name: m.auth_login_title() })).toBeTruthy()
  await new Promise((resolve) => setTimeout(resolve, 50))
  expect(window.location.pathname).toBe('/login')
  expect(localStorage.getItem(lastOrganizationKey)).toBeNull()
  expect(calls.filter((call) => call.path === '/auth/current')).toHaveLength(1)
  expect(calls.filter((call) => call.path === '/organizations')).toHaveLength(1)
})

test('a refused organization address redirects once and settles', async () => {
  const { calls } = serve('owner')
  localStorage.setItem(lastOrganizationKey, 'gone')
  window.history.pushState(null, '', '/o/gone/balance')
  const replace = vi.spyOn(window.history, 'replaceState')
  const push = vi.spyOn(window.history, 'pushState')
  render(<App />)
  await waitFor(() => expect(window.location.pathname).toBe('/o/o1'))
  const settled = replace.mock.calls.length + push.mock.calls.length
  await new Promise((resolve) => setTimeout(resolve, 150))
  expect(window.location.pathname).toBe('/o/o1')
  expect(replace.mock.calls.length + push.mock.calls.length).toBe(settled)
  expect(calls.filter((call) => call.path === '/organizations')).toHaveLength(1)
})
