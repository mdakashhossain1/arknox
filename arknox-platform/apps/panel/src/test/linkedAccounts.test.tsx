import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { m } from '../paraglide/messages'

const asha: User = { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en' }
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }

type Reply = [status: number, body?: unknown]

function serve(routes: Record<string, (init?: RequestInit) => Reply>) {
  const all: Record<string, (init?: RequestInit) => Reply> = {
    'GET /auth/current': () => [200, asha],
    'GET /organizations': () => [200, [studio]],
    'GET /auth/sign-ins': () => [200, []],
    ...routes,
  }
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const [status, body] = all[`${init?.method ?? 'GET'} ${url.replace('/api/v1', '')}`]?.(init) ?? [404]
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('a connected provider can be disconnected while another way to sign in remains', async () => {
  const fetch = serve({
    'GET /auth/identities': () => [
      200,
      { identities: [{ provider: 'github', linked_at: '2026-12-01T10:00:00Z', can_unlink: true }] },
    ],
    'DELETE /auth/identities/github': () => [200, {}],
  })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await user.click(await screen.findByRole('button', { name: m.oauth_unlink_named({ provider: 'GitHub' }) }))
  await waitFor(() => expect(screen.queryByText(m.oauth_accounts_title())).toBeNull())
  expect(fetch).toHaveBeenCalledWith('/api/v1/auth/identities/github', expect.objectContaining({ method: 'DELETE' }))
})

test('the only way to sign in cannot be disconnected', async () => {
  serve({
    'GET /auth/identities': () => [
      200,
      { identities: [{ provider: 'claude', linked_at: '2026-12-01T10:00:00Z', can_unlink: false }] },
    ],
  })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const button = await screen.findByRole('button', { name: m.oauth_unlink_named({ provider: 'Claude' }) })
  expect(button.hasAttribute('disabled')).toBe(true)
  expect(screen.getByText(m.oauth_unlink_last())).toBeTruthy()
})

test('no section while nothing is connected', async () => {
  serve({ 'GET /auth/identities': () => [200, { identities: [] }] })
  window.history.pushState(null, '', '/account')
  render(<App />)
  await screen.findByText(m.recent_sign_ins())
  expect(screen.queryByText(m.oauth_accounts_title())).toBeNull()
})
