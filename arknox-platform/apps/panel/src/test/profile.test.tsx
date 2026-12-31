import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { nationalPart, toE164, countryOptions, browserCountry } from '../account/phone'
import { m } from '../paraglide/messages'

const asha: User = {
  pid: 'u1',
  name: 'Asha Sharma',
  email: 'asha@example.com',
  email_verified: true,
  language: 'en',
  phone: '+919876543210',
  phone_country: 'IN',
  has_avatar: false,
}
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }

type Reply = [status: number, body?: unknown]

function serve(routes: Record<string, (init?: RequestInit) => Reply> = {}, me: User = asha) {
  const all: Record<string, (init?: RequestInit) => Reply> = {
    'GET /auth/current': () => [200, me],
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

function open() {
  window.history.pushState(null, '', '/account')
  // The file input only offers PNG and JPEG; the tests also try what a browser would not offer.
  const user = userEvent.setup({ applyAccept: false })
  render(<App />)
  return user
}

const bodyOf = (fetch: ReturnType<typeof serve>, method: string, path: string) => {
  const call = fetch.mock.calls.find(([url, init]) => url === `/api/v1${path}` && init?.method === method)
  return call?.[1]?.body
}

const phoneInput = () => screen.findByLabelText(`${m.field_phone()} (+91)`)

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('the phone shows under its country code and saves in full form', async () => {
  const saved = { ...asha, phone: '+919876543211' }
  const fetch = serve({ 'PATCH /auth/current': () => [200, saved] })
  const user = open()
  const input = (await phoneInput()) as HTMLInputElement
  expect(input.value).toBe('9876543210')
  expect(input.getAttribute('dir')).toBe('ltr')
  expect(screen.getByRole('combobox', { name: m.phone_country() }).textContent).toContain('IN +91')
  expect(screen.getByText(m.phone_hint())).toBeTruthy()
  expect((screen.getByRole('button', { name: m.save() }) as HTMLButtonElement).disabled).toBe(true)

  await user.clear(input)
  await user.type(input, '098765 43211')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.saved())).toBeTruthy()
  expect(JSON.parse(String(bodyOf(fetch, 'PATCH', '/auth/current')))).toEqual({
    name: 'Asha Sharma',
    phone: '+919876543211',
    phone_country: 'IN',
  })
})

test('an empty phone clears it', async () => {
  const fetch = serve({ 'PATCH /auth/current': () => [200, { ...asha, phone: null, phone_country: null }] })
  const user = open()
  await user.clear(await phoneInput())
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.saved())).toBeTruthy()
  expect(JSON.parse(String(bodyOf(fetch, 'PATCH', '/auth/current')))).toMatchObject({ phone: '', phone_country: null })
})

test('a short phone is explained on the field and not sent', async () => {
  const fetch = serve()
  const user = open()
  const input = await phoneInput()
  await user.clear(input)
  await user.type(input, '123')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.phone_invalid({ min: '8', max: '15' }))).toBeTruthy()
  expect(bodyOf(fetch, 'PATCH', '/auth/current')).toBeUndefined()
})

test('a phone the server refuses is shown on the field', async () => {
  serve({ 'PATCH /auth/current': () => [400, { error: 'phone_invalid' }] })
  const user = open()
  const input = await phoneInput()
  await user.type(input, '9')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.phone_invalid({ min: '8', max: '15' }))).toBeTruthy()
  expect(screen.queryByText(m.error_profile_name())).toBeNull()
})

test('a photo saves as soon as it is chosen and can be removed', async () => {
  let current = asha
  const fetch = serve({
    'PUT /auth/current/avatar': () => {
      current = { ...asha, has_avatar: true }
      return [200, current]
    },
    'DELETE /auth/current/avatar': () => {
      current = { ...asha, has_avatar: false }
      return [200, current]
    },
    'GET /auth/current/avatar': () => (current.has_avatar ? [200, 'photo'] : [404]),
  })
  vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:photo')
  vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {})
  const user = open()
  expect(await screen.findByText(m.avatar_hint())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.avatar_remove() })).toBeNull()

  const photo = new File([new Uint8Array([0x89, 0x50, 0x4e, 0x47])], 'IMG_2024.png', { type: 'image/png' })
  await user.upload(screen.getByTestId('avatar-input'), photo)
  expect(await screen.findByText(m.avatar_saved())).toBeTruthy()
  const sent = bodyOf(fetch, 'PUT', '/auth/current/avatar') as FormData
  expect(sent).toBeInstanceOf(FormData)
  expect((sent.get('file') as File).name).toBe('photo.png')
  // The account menu shows the photo in place of the initial.
  const menu = screen.getByRole('button', { name: m.account_menu({ name: 'Asha Sharma' }) })
  await waitFor(() => expect(menu.querySelector('img')?.getAttribute('src')).toBe('blob:photo'))
  // Saving the photo does not touch the form.
  expect(bodyOf(fetch, 'PATCH', '/auth/current')).toBeUndefined()

  await user.click(screen.getByRole('button', { name: m.avatar_remove() }))
  expect(await screen.findByText(m.avatar_removed())).toBeTruthy()
  expect(fetch.mock.calls.some(([url, init]) => url === '/api/v1/auth/current/avatar' && init?.method === 'DELETE')).toBe(true)
  await waitFor(() => expect(menu.querySelector('img')).toBeNull())
  expect(menu.textContent).toBe('A')
})

test('a wrong or too large photo is explained before or after sending', async () => {
  const fetch = serve({ 'PUT /auth/current/avatar': () => [400, { error: 'file_type' }] })
  const user = open()
  const input = await screen.findByTestId('avatar-input')
  const group = screen.getByRole('group', { name: m.avatar_label() })
  // Only the visible button is announced; the file input behind it is hidden from screen readers.
  expect(within(group).queryAllByLabelText(m.avatar_upload())).toHaveLength(0)
  expect(within(group).getAllByRole('button', { name: m.avatar_upload() })).toHaveLength(1)
  expect(input.getAttribute('aria-hidden')).toBe('true')

  await user.upload(input, new File(['GIF89a'], 'cat.gif', { type: 'image/gif' }))
  expect(await within(group).findByRole('alert')).toHaveProperty('textContent', m.avatar_wrong_type())

  await user.upload(input, new File([new Uint8Array(2 * 1024 * 1024 + 1)], 'big.jpg', { type: 'image/jpeg' }))
  await waitFor(() => expect(within(group).getByRole('alert').textContent).toBe(m.avatar_too_large()))
  expect(bodyOf(fetch, 'PUT', '/auth/current/avatar')).toBeUndefined()

  // Looks like a JPEG to the browser, but the server reads its bytes.
  await user.upload(input, new File(['%PDF-1.4'], 'scan.jpg', { type: 'image/jpeg' }))
  await waitFor(() => expect(bodyOf(fetch, 'PUT', '/auth/current/avatar')).toBeDefined())
  await waitFor(() => expect(within(group).getByRole('alert').textContent).toBe(m.avatar_wrong_type()))
})

test('a photo the server finds too large says so', async () => {
  serve({ 'PUT /auth/current/avatar': () => [413, { error: 'file_too_large' }] })
  const user = open()
  await user.upload(await screen.findByTestId('avatar-input'), new File(['x'], 'me.jpg', { type: 'image/jpeg' }))
  expect(await screen.findByText(m.avatar_too_large())).toBeTruthy()
})

test('phone helpers build E.164 and split it again', () => {
  expect(toE164('IN', '98765 43210')).toBe('+919876543210')
  expect(toE164('GB', '07911 123456')).toBe('+447911123456')
  expect(toE164('IT', '06 1234 5678')).toBe('+390612345678')
  expect(toE164('IN', '+91 98765-43210')).toBe('+919876543210')
  expect(toE164('IN', '+44 7911 123456')).toBeNull()
  expect(toE164(undefined, '98765 43210')).toBeNull()
  expect(toE164('IN', '12')).toBeNull()
  expect(toE164('IN', '98765abc')).toBeNull()
  expect(toE164('IN', '  ')).toBe('')
  expect(nationalPart('+14155550100', 'US')).toBe('4155550100')
  expect(nationalPart(null, null)).toBe('')
  expect(browserCountry(['hi-IN', 'en'], 'UTC')).toBe('IN')
  expect(browserCountry(['en'], 'UTC')).toBeUndefined()
  expect(browserCountry(['en-GB'], 'Asia/Kolkata')).toBe('IN')
  expect(browserCountry(['en-GB'], 'Europe/London')).toBe('GB')
  const arabic = countryOptions('ar')
  expect(arabic.find((country) => country.value === 'IN')?.label).not.toBe('IN')
  expect(countryOptions('en').find((country) => country.value === 'DE')).toEqual({ value: 'DE', code: '49', label: 'Germany' })
})
