import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'

function serve(routes: Record<string, number>) {
  const fetch = vi.fn(async (url: string, _init?: RequestInit) => {
    const status = routes[url.replace('/api/v1', '')] ?? 401
    return new Response('null', { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

function open(path: string) {
  window.history.pushState(null, '', path)
  render(<App />)
  return userEvent.setup()
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('a signed-out visit to / lands on sign in', async () => {
  serve({})
  open('/')
  expect(await screen.findByRole('heading', { name: m.auth_login_title() })).toBeTruthy()
  expect(window.location.pathname).toBe('/login')
})

test('an empty sign-in form shows field errors and sends nothing', async () => {
  const fetch = serve({})
  const user = open('/login')
  await user.click(await screen.findByRole('button', { name: m.auth_login() }))
  expect(await screen.findAllByText(m.validation_required())).toHaveLength(2)
  // Only the platform status and the session were read; the form sent nothing.
  expect(fetch.mock.calls.map(([url]) => url.split('?')[0])).toEqual(['/api/v1/platform', '/api/v1/auth/current'])
})

test('wrong credentials show an error and the password can be revealed', async () => {
  serve({ '/auth/login': 401 })
  const user = open('/login')
  await user.type(await screen.findByLabelText(m.field_email()), 'a@example.com')
  const password = screen.getByLabelText(m.field_password())
  await user.type(password, 'wrong-password')
  await user.click(screen.getByRole('button', { name: m.password_show() }))
  expect(password.getAttribute('type')).toBe('text')
  await user.click(screen.getByRole('button', { name: m.auth_login() }))
  expect((await screen.findByRole('alert')).textContent).toBe(m.error_credentials())
})

test('registering ends on the neutral check-your-email state', async () => {
  const fetch = serve({ '/auth/register': 200 })
  const user = open('/register')
  await user.type(await screen.findByLabelText(m.field_name()), 'Asha')
  await user.type(screen.getByLabelText(m.field_email()), 'a@example.com')
  await user.type(screen.getByLabelText(m.field_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.auth_register() }))
  expect(await screen.findByText(m.check_email_warning())).toBeTruthy()
  expect(screen.getByText(/a@example\.com/)).toBeTruthy()
  // The welcome mail is written in the language the person signed up in.
  const sent = fetch.mock.calls.find(([url]) => String(url).endsWith('/auth/register'))
  expect(JSON.parse(String(sent?.[1]?.body))).toMatchObject({ name: 'Asha', email: 'a@example.com', language: 'en' })
})

test('an address the server refuses is explained at sign up', async () => {
  vi.stubGlobal('fetch', async (url: string) =>
    String(url).endsWith('/auth/register')
      ? new Response(JSON.stringify({ error: 'invalid_email' }), { status: 400 })
      : new Response('null', { status: 401 }),
  )
  const user = open('/register')
  await user.type(await screen.findByLabelText(m.field_name()), 'Asha')
  await user.type(screen.getByLabelText(m.field_email()), 'a@example')
  await user.type(screen.getByLabelText(m.field_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.auth_register() }))
  expect((await screen.findByRole('alert')).textContent).toBe(m.validation_email())
})

test('a reset link without a token is reported as not valid', async () => {
  serve({})
  open('/reset-password')
  expect(await screen.findByRole('heading', { name: m.reset_invalid_title() })).toBeTruthy()
})

test('the token from the link is sent with the new password', async () => {
  const fetch = serve({ '/auth/reset': 200 })
  const user = open('/reset-password#abc123')
  await user.type(await screen.findByLabelText(m.reset_new_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.reset_save() }))
  expect(await screen.findByText(m.reset_done())).toBeTruthy()
  const [, init] = fetch.mock.calls.find(([url]) => url === '/api/v1/auth/reset')!
  expect(JSON.parse(String(init?.body))).toEqual({ token: 'abc123', password: 'long-enough-password' })
})

test('the footer and the terms line link to the website', async () => {
  serve({})
  open('/register')
  await screen.findByRole('heading', { name: m.auth_register_title() })
  const hrefs = (name: string) => screen.getAllByRole('link', { name }).map((link) => link.getAttribute('href'))
  expect(hrefs(m.footer_privacy())).toContain(siteLink('privacy'))
  expect(hrefs(m.footer_help())).toEqual([siteLink('contact')])
  expect(hrefs(m.legal_privacy())).toContain(siteLink('privacy'))
  expect(hrefs(m.legal_terms())).toContain(siteLink('terms'))
})

test('the strength bar follows the length without blocking anything', async () => {
  serve({})
  const user = open('/register')
  const password = await screen.findByLabelText(m.field_password())
  const strength = () => document.querySelector('[data-strength]')!.getAttribute('data-strength')
  expect(strength()).toBe('0')
  await user.type(password, 'abcdefg')
  expect(strength()).toBe('2')
  await user.type(password, 'hijkl')
  expect(strength()).toBe('3')
})

test('one word with digits, or the own name, never fills the strength bar as strong', async () => {
  serve({})
  const user = open('/register')
  const password = await screen.findByLabelText(m.field_password())
  const bar = () => document.querySelector<HTMLElement>('[data-strength]')!
  await user.type(password, 'password123')
  expect(bar().dataset).toMatchObject({ strength: '3', weak: 'true' })
  expect(bar().querySelector('.bg-success')).toBeNull()

  await user.clear(password)
  await user.type(password, 'k7Qp!x2vRm')
  expect(bar().dataset.weak).toBeUndefined()
  expect(bar().querySelectorAll('.bg-success')).toHaveLength(3)

  await user.type(screen.getByLabelText(m.field_name()), 'Meera Rao')
  await user.clear(password)
  await user.type(password, '7-Meera-loves-tea-9!')
  expect(bar().dataset).toMatchObject({ strength: '3', weak: 'true' })
})
