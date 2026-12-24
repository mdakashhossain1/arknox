import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { isolate } from '../format'
import { m } from '../paraglide/messages'

const asha: User = { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en' }
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }

type Reply = [status: number, body?: unknown]

function serve(routes: Record<string, (init?: RequestInit) => Reply>) {
  const all: Record<string, (init?: RequestInit) => Reply> = {
    'GET /auth/current': () => [200, asha],
    'GET /organizations': () => [200, [studio]],
    'GET /organizations/o1/api-keys': () => [200, []],
    ...routes,
  }
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const [status, body] = all[`${init?.method ?? 'GET'} ${url.replace('/api/v1', '')}`]?.(init) ?? [404]
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

async function openDialog() {
  window.history.pushState(null, '', '/account')
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.delete_account_open() }))
  return { user, dialog: await screen.findByRole('dialog') }
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('an organization that keeps the account is named and nothing can be sent', async () => {
  serve({
    'GET /auth/account/deletion': () => [
      200,
      { blockers: [{ organization: 'o1', name: 'Asha Studio', reason: 'members' }], email: 'a***@example.com' },
    ],
  })
  const { dialog } = await openDialog()
  expect(await within(dialog).findByText(m.delete_blocked_title())).toBeTruthy()
  expect(within(dialog).getByText('Asha Studio')).toBeTruthy()
  expect(within(dialog).getByText(m.delete_blocker_members(), { exact: false })).toBeTruthy()
  expect(within(dialog).queryByRole('button', { name: m.delete_send_code() })).toBeNull()
})

test('a bank transfer waiting for staff keeps the account', async () => {
  serve({
    'GET /auth/account/deletion': () => [
      200,
      { blockers: [{ organization: 'o1', name: 'Asha Studio', reason: 'transfer' }], email: 'a***@example.com' },
    ],
  })
  const { dialog } = await openDialog()
  expect(await within(dialog).findByText(m.delete_blocker_transfer(), { exact: false })).toBeTruthy()
  expect(within(dialog).queryByRole('button', { name: m.delete_send_code() })).toBeNull()
})

test('a code and the password delete the account', async () => {
  let confirmed: unknown
  const fetch = serve({
    'GET /auth/account/deletion': () => [200, { blockers: [], email: 'a***@example.com' }],
    'POST /auth/account/deletion/code': () => [200, { email: 'a***@example.com' }],
    'POST /auth/account/deletion/confirm': (init) => {
      confirmed = JSON.parse(String(init?.body))
      const body = confirmed as { code: string }
      return body.code === '123456' ? [200, null] : [400, { error: 'invalid_code' }]
    },
  })
  const { user, dialog } = await openDialog()
  expect(await within(dialog).findByText(m.delete_code_explain({ email: isolate('a***@example.com') }))).toBeTruthy()
  await user.click(within(dialog).getByRole('button', { name: m.delete_send_code() }))
  expect(await within(dialog).findByText(m.delete_code_sent({ email: isolate('a***@example.com') }))).toBeTruthy()

  // Without the whole code nothing is sent.
  await user.type(within(dialog).getByLabelText(m.password_current()), 'correct-horse-battery')
  await user.click(within(dialog).getByRole('button', { name: m.delete_confirm() }))
  expect(await within(dialog).findByText(m.delete_code_missing())).toBeTruthy()

  const first = within(dialog).getAllByRole('textbox')[0]!
  await user.click(first)
  await user.keyboard('654321')
  await user.click(within(dialog).getByRole('button', { name: m.delete_confirm() }))
  expect(await within(dialog).findByText(m.delete_code_wrong())).toBeTruthy()

  await user.click(first)
  await user.keyboard('{Control>}a{/Control}123456')
  await user.click(within(dialog).getByRole('button', { name: m.delete_confirm() }))
  expect(await screen.findByText(m.delete_done_title())).toBeTruthy()
  expect(confirmed).toEqual({ password: 'correct-horse-battery', code: '123456' })
  await waitFor(() =>
    expect(fetch.mock.calls.filter(([url]) => url === '/api/v1/auth/account/deletion/confirm')).toHaveLength(2),
  )
})

test.each(['{Escape}', 'X', 'Close'])('closing with %s after the deletion leaves for sign in', async (way) => {
  let finish = () => {}
  const confirmed = new Promise<void>((resolve) => (finish = resolve))
  const fetch = serve({
    'GET /auth/account/deletion': () => [200, { blockers: [], email: 'a***@example.com' }],
    'POST /auth/account/deletion/code': () => [200, { email: 'a***@example.com' }],
    'POST /auth/account/deletion/confirm': () => [200, null],
  })
  const answer = fetch.getMockImplementation()!
  fetch.mockImplementation(async (url, init) => {
    if (url.endsWith('/confirm')) await confirmed
    return answer(url, init)
  })
  const { user, dialog } = await openDialog()
  await user.click(await within(dialog).findByRole('button', { name: m.delete_send_code() }))
  await user.type(await within(dialog).findByLabelText(m.password_current()), 'correct-horse-battery')
  await user.click(within(dialog).getAllByRole('textbox')[0]!)
  await user.keyboard('123456')
  await user.click(within(dialog).getByRole('button', { name: m.delete_confirm() }))

  // While the server deletes, the dialog stays, so its end is always seen.
  await user.keyboard('{Escape}')
  expect(screen.getByRole('dialog')).toBeTruthy()
  finish()
  expect(await screen.findByText(m.delete_done_title())).toBeTruthy()

  const replace = vi.fn()
  vi.stubGlobal('location', { ...window.location, replace })
  if (way === '{Escape}') await user.keyboard(way)
  else {
    const buttons = screen.getAllByRole('button', { name: m.close() })
    await user.click(buttons[way === 'X' ? buttons.length - 1 : 0]!)
  }
  expect(replace).toHaveBeenCalledWith('/login')
})
