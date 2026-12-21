import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { daysIn } from '../account/BirthdayForm'
import { m } from '../paraglide/messages'

const asha: User = { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en', birthday: null, birthday_mail: true }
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

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('February has 29 days unless a year says otherwise', () => {
  expect(daysIn(2)).toBe(29)
  expect(daysIn(2, 2001)).toBe(28)
  expect(daysIn(2, 2000)).toBe(29)
  expect(daysIn(4)).toBe(30)
  expect(daysIn(12)).toBe(31)
})

test('a birthday without a year is saved with the wish switch', async () => {
  let sent: unknown
  serve({
    'PUT /auth/current/birthday': (init) => {
      sent = JSON.parse(String(init?.body))
      return [200, { ...asha, birthday: { month: 2, day: 29, year: null }, birthday_mail: false }]
    },
  })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await user.click(await screen.findByRole('combobox', { name: m.birthday_month() }))
  await user.click(await screen.findByRole('option', { name: 'February' }))
  await user.click(screen.getByRole('combobox', { name: m.birthday_day() }))
  await user.click(await screen.findByRole('option', { name: '29' }))
  await user.click(screen.getByRole('switch', { name: m.birthday_wish() }))
  const saves = screen.getAllByRole('button', { name: m.save() })
  await user.click(saves[saves.length - 1]!)
  await waitFor(() => expect(sent).toEqual({ birthday: { month: 2, day: 29, year: null }, birthday_mail: false }))
  expect(await screen.findByRole('button', { name: m.birthday_remove() })).toBeTruthy()
})
