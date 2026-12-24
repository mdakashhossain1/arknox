import { cleanup, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { daysIn } from '../account/birthday'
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
  await user.click(screen.getByRole('button', { name: m.birthday_save() }))
  await waitFor(() => expect(sent).toEqual({ birthday: { month: 2, day: 29, year: null }, birthday_mail: false }))
  expect(await screen.findByRole('button', { name: m.birthday_remove() })).toBeTruthy()
})

const save = () => screen.getByRole('button', { name: m.birthday_save() })
const year = () => screen.getByRole('textbox', { name: m.birthday_year() })

async function pick(user: ReturnType<typeof userEvent.setup>, box: string, option: string) {
  await user.click(await screen.findByRole('combobox', { name: box }))
  await user.click(await screen.findByRole('option', { name: option }))
}

test.each([
  ['the year', { month: 2, day: 29, year: 1996 }],
  ['the month', { month: 3, day: 29, year: 1991 }],
  ['the day', { month: 2, day: 28, year: 1991 }],
])('after a refused date, changing %s clears the error and Save sends', async (what, birthday) => {
  const sent: unknown[] = []
  serve({
    'PUT /auth/current/birthday': (init) => {
      sent.push(JSON.parse(String(init?.body)).birthday)
      return [200, { ...asha, birthday }]
    },
  })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await pick(user, m.birthday_month(), 'February')
  await pick(user, m.birthday_day(), '29')
  await user.type(year(), '1991')
  await user.click(save())
  expect(await screen.findByText(m.birthday_invalid())).toBeTruthy()
  expect(year().getAttribute('aria-invalid')).toBe('true')
  expect(sent).toEqual([])

  if (what === 'the year') {
    await user.clear(year())
    await user.type(year(), '1996')
  } else if (what === 'the month') await pick(user, m.birthday_month(), 'March')
  else await pick(user, m.birthday_day(), '28')
  // A year without 29 February does not take the chosen day away.
  expect(screen.getByRole('combobox', { name: m.birthday_day() }).textContent).toBe(String(birthday.day))
  expect(screen.queryByText(m.birthday_invalid())).toBeNull()
  await user.click(save())
  await waitFor(() => expect(sent).toEqual([birthday]))
})

test('a year of two digits is explained', async () => {
  serve({ 'GET /auth/current': () => [200, { ...asha, birthday: { month: 5, day: 4, year: null } }] })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await user.type(await screen.findByRole('textbox', { name: m.birthday_year() }), '91')
  await user.click(save())
  expect(await screen.findByText(m.birthday_invalid())).toBeTruthy()
  await user.clear(year())
  await user.type(year(), '1991')
  expect(screen.queryByText(m.birthday_invalid())).toBeNull()
})

test('a day the new month does not have is asked for again, not replaced by the saved one', async () => {
  serve({ 'GET /auth/current': () => [200, { ...asha, birthday: { month: 3, day: 5, year: null } }] })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await pick(user, m.birthday_day(), '31')
  await pick(user, m.birthday_month(), 'April')
  expect(screen.getByRole('combobox', { name: m.birthday_day() }).textContent).toBe(m.birthday_day())
  await user.click(save())
  expect(await screen.findByText(m.birthday_invalid())).toBeTruthy()
  await pick(user, m.birthday_day(), '30')
  expect(screen.getByRole('combobox', { name: m.birthday_day() }).textContent).toBe('30')
  expect(screen.queryByText(m.birthday_invalid())).toBeNull()
})
