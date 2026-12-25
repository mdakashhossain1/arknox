import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { StrictMode } from 'react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { api, apiFile, apiForm, type ApiKey, type Organization, type User } from '../api'
import ar from '../../messages/ar.json'
import en from '../../messages/en.json'
import hi from '../../messages/hi.json'
import App from '../App'
import { m } from '../paraglide/messages'
import { maintenanceEvent } from '../platform/status'

const asha: User = { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en' }
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }
const other: Organization = { pid: 'o2', name: 'Other Co', role: 'member' }
const siteKey: ApiKey = { pid: 'k1', name: 'Website', prefix: 'ak_7f2c', last_used_at: null }

type Reply = [status: number, body?: unknown] | Promise<[status: number, body?: unknown]>

function serve(overrides: Record<string, (init?: RequestInit) => Reply> = {}, keys: ApiKey[] = []) {
  let list = [...keys]
  let signedIn = true
  const routes: Record<string, (init?: RequestInit) => Reply> = {
    'GET /auth/current': () => (signedIn ? [200, asha] : [401]),
    'GET /organizations': () => [200, [studio, other]],
    'GET /organizations/o1/api-keys': () => [200, list],
    'POST /organizations/o1/api-keys': () => {
      list = [siteKey]
      return [200, { key: 'ak_7f2c_secret', details: siteKey }]
    },
    'DELETE /organizations/o1/api-keys/k1': () => {
      list = []
      return [200]
    },
    'POST /auth/logout': () => {
      signedIn = false
      return [200]
    },
    ...overrides,
  }
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const [status, body] = (await routes[`${init?.method ?? 'GET'} ${url.replace('/api/v1', '')}`]?.(init)) ?? [404]
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

function open(path: string) {
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return user
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

const heading = (name: string | RegExp) => screen.findByRole('heading', { name })

test('home greets by first name, guides to the first key and keeps planned places closed', async () => {
  serve()
  open('/')
  expect(await heading(/Asha$/)).toBeTruthy()
  expect(window.location.pathname).toBe('/o/o1')
  expect(await screen.findByText(m.step_email_done())).toBeTruthy()
  expect(screen.getByRole('link', { name: m.keys_create() })).toBeTruthy()
  expect(screen.getByRole('link', { name: new RegExp(m.menu_api_keys()) })).toBeTruthy()
  expect(screen.getByText(m.menu_email()).closest('a, button')).toBeNull()
})

test('a key is shown once, closing asks first, and it can be revoked', async () => {
  serve()
  const user = open('/o/o1')
  await user.click(await screen.findByRole('link', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect((await screen.findByTestId('issued-key')).textContent).toBe('ak_7f2c_secret')

  await user.keyboard('{Escape}')
  expect(await screen.findByText(m.keys_copied_question())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.keys_copied_yes() }))
  await waitFor(() => expect(screen.queryByTestId('issued-key')).toBeNull())

  await user.click(screen.getByRole('button', { name: m.keys_revoke_named({ name: 'Website' }) }))
  await user.click(await screen.findByRole('button', { name: m.keys_revoke_action() }))
  expect(await screen.findByText(m.keys_empty_text())).toBeTruthy()
})

test('a failed create keeps what was typed, and a plain-text 429 is explained', async () => {
  serve({ 'POST /organizations/o1/api-keys': () => [429, 'Too Many Requests'] })
  const user = open('/o/o1/keys')
  await user.click(await screen.findByRole('button', { name: m.keys_create() }))
  const name = await screen.findByLabelText<HTMLInputElement>(m.keys_name_label())
  await user.type(name, 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(await screen.findByText(m.error_rate_limit())).toBeTruthy()
  expect(name.value).toBe('Website')
})

test('a coded rate-limit answer is explained, and a missing PDF tool gets its own message', async () => {
  serve({ 'POST /organizations/o1/api-keys': () => [429, { error: 'too_many_attempts' }] })
  const user = open('/o/o1/keys')
  await user.click(await screen.findByRole('button', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText<HTMLInputElement>(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(await screen.findByText(m.error_try_later())).toBeTruthy()

  serve({ 'GET /o/receipt': () => [503, { error: 'pdf_unavailable' }] })
  await expect(apiFile('/o/receipt')).rejects.toMatchObject({ status: 503, message: m.error_pdf_unavailable() })
})

test('a member cannot manage keys', async () => {
  serve()
  open('/o/o2/keys')
  expect(await screen.findByText(m.keys_managers_only())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.keys_create() })).toBeNull()
})

test('an organization that is not yours is not found', async () => {
  serve()
  open('/o/nope')
  expect(await heading(m.not_found_title())).toBeTruthy()
  expect(screen.getByRole('link', { name: m.not_found_home() })).toBeTruthy()
})

test('a failed load offers a retry', async () => {
  let failures = 1
  serve({ 'GET /organizations': () => (failures-- > 0 ? [500] : [200, [studio]]) })
  const user = open('/')
  await user.click(await screen.findByRole('button', { name: m.retry() }))
  expect(await heading(/Asha$/)).toBeTruthy()
})

test('the organization can be renamed', async () => {
  serve({ 'PATCH /organizations/o1': () => [200, { ...studio, name: 'New Studio' }] })
  const user = open('/o/o1/settings')
  const name = await screen.findByLabelText(m.field_name())
  await user.clear(name)
  await user.type(name, 'New Studio')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.saved())).toBeTruthy()
  expect(screen.getByRole('button', { name: m.organization_switch({ name: 'New Studio' }) })).toBeTruthy()
})

test('a name is sent with inner spaces collapsed and its ends trimmed', async () => {
  const fetch = serve({ 'PATCH /organizations/o1': () => [200, { ...studio, name: 'New Studio' }] })
  const user = open('/o/o1/settings')
  const name = await screen.findByLabelText(m.field_name())
  await user.clear(name)
  await user.type(name, '  New   Studio ')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.saved())).toBeTruthy()
  const [, init] = fetch.mock.calls.find(([, init]) => init?.method === 'PATCH')!
  expect(JSON.parse(String(init?.body))).toEqual({ name: 'New Studio' })
})

test.each([
  ['invalid_current_password', 400, m.password_wrong_current],
  ['too_many_attempts', 429, m.error_try_later],
])('a password change refused with %s is explained', async (error, status, message) => {
  serve({ 'POST /auth/password': () => [status, { error }] })
  const user = open('/account')
  await user.type(await screen.findByLabelText(m.password_current()), 'old-password-1')
  await user.type(screen.getByLabelText(m.reset_new_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.password_change() }))
  expect(await screen.findByText(message())).toBeTruthy()
})

test('Ctrl K finds a page and opens it', async () => {
  serve()
  const user = open('/o/o1')
  await heading(/Asha$/)
  await user.keyboard('{Control>}k{/Control}')
  await user.type(await screen.findByRole('combobox'), m.account())
  await user.keyboard('{Enter}')
  expect(await heading(m.account())).toBeTruthy()
  expect(window.location.pathname).toBe('/account')
})

test('signing out goes to sign in and forgets the address', async () => {
  const fetch = serve()
  const user = open('/account')
  await user.click(await screen.findByRole('button', { name: m.sign_out() }))
  expect(await heading(m.auth_login_title())).toBeTruthy()
  expect(window.history.state?.usr ?? null).toBeNull()
  expect(fetch.mock.calls.some(([url]) => url === '/api/v1/auth/logout')).toBe(true)
})

test('after an ended session, sign in returns to the same address', async () => {
  let signedIn = false
  serve({
    'GET /auth/current': () => (signedIn ? [200, asha] : [401]),
    'POST /auth/login': () => {
      signedIn = true
      return [200, asha]
    },
  })
  const user = open('/o/o1/keys')
  await user.type(await screen.findByLabelText(m.field_email()), asha.email)
  await user.type(screen.getByLabelText(m.field_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.auth_login() }))
  expect(await heading(m.menu_api_keys())).toBeTruthy()
  expect(window.location.pathname).toBe('/o/o1/keys')
})

test('the theme can be set from Find', async () => {
  serve()
  const user = open('/o/o1')
  await heading(/Asha$/)
  await user.keyboard('{Control>}k{/Control}')
  await user.type(await screen.findByRole('combobox'), `${m.theme()}: ${m.theme_dark()}`)
  await user.keyboard('{Enter}')
  expect(document.documentElement.classList.contains('dark')).toBe(true)
})

async function issueKey(path = '/o/o1') {
  const user = open(path)
  await user.click(await screen.findByRole('link', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  await screen.findByTestId('issued-key')
  return user
}

function leaving() {
  const event = new Event('beforeunload', { cancelable: true })
  window.dispatchEvent(event)
  return event.defaultPrevented
}

test('Back, Ctrl K and reload cannot silently lose a shown key', async () => {
  serve()
  const user = await issueKey()
  expect(leaving()).toBe(true)

  await user.keyboard('{Control>}k{/Control}')
  expect(await screen.findByText(m.keys_copied_question())).toBeTruthy()
  expect(screen.queryByRole('combobox')).toBeNull()
  await user.click(screen.getByRole('button', { name: m.keys_copied_back() }))
  await waitFor(() => expect(screen.queryByText(m.keys_copied_question())).toBeNull())

  act(() => window.history.back())
  expect(await screen.findByText(m.keys_copied_question())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.keys_copied_back() }))
  await waitFor(() => expect(screen.queryByText(m.keys_copied_question())).toBeNull())
  expect(window.location.pathname).toBe('/o/o1/keys')
  expect(screen.getByTestId('issued-key')).toBeTruthy()

  act(() => window.history.back())
  await user.click(await screen.findByRole('button', { name: m.keys_copied_yes() }))
  expect(await heading(/Asha$/)).toBeTruthy()
  expect(window.location.pathname).toBe('/o/o1')
  expect(leaving()).toBe(false)
})

test('nothing navigates away while a key is being created', async () => {
  let answer = () => {}
  serve({
    'POST /organizations/o1/api-keys': () =>
      new Promise((resolve) => {
        answer = () => resolve([200, { key: 'ak_7f2c_secret', details: siteKey }])
      }),
  })
  const user = open('/o/o1')
  await user.click(await screen.findByRole('link', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(leaving()).toBe(true)
  await user.keyboard('{Control>}k{/Control}')
  expect(screen.queryByRole('combobox')).toBeNull()
  act(() => window.history.back())
  await new Promise((resolve) => setTimeout(resolve, 50))
  expect(window.location.pathname).toBe('/o/o1/keys')
  act(answer)
  expect(await screen.findByTestId('issued-key')).toBeTruthy()
})

test('a slow key list from the previous organization is ignored', async () => {
  let answer = () => {}
  serve({
    'GET /organizations': () => [200, [studio, { ...other, role: 'owner' }]],
    'GET /organizations/o1/api-keys': () =>
      new Promise((resolve) => {
        answer = () => resolve([200, [siteKey]])
      }),
    'GET /organizations/o2/api-keys': () => [200, []],
  })
  const user = open('/o/o1')
  await user.click(await screen.findByRole('button', { name: m.organization_switch({ name: 'Asha Studio' }) }))
  await user.click(await screen.findByRole('menuitemradio', { name: /Other Co/ }))
  expect(await screen.findByText(m.keys_none())).toBeTruthy()
  await act(async () => answer())
  expect(screen.getByText(m.keys_none())).toBeTruthy()
})

test('a page restored from the back cache checks the session again', async () => {
  let signedIn = true
  serve({ 'GET /auth/current': () => (signedIn ? [200, asha] : [401]) })
  open('/o/o1')
  await heading(/Asha$/)
  signedIn = false
  act(() => void window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true })))
  expect(await heading(m.auth_login_title())).toBeTruthy()
})

const unverified: User = { ...asha, email_verified: false }

test('an unverified email is explained instead of offering a create button', async () => {
  const fetch = serve({
    'GET /auth/current': () => [200, unverified],
    'POST /auth/verification': () => [200],
  })
  const user = open('/o/o1')
  expect(await screen.findByText(m.step_key_needs_email())).toBeTruthy()
  expect(screen.queryByRole('link', { name: m.keys_create() })).toBeNull()

  await user.click(screen.getByRole('link', { name: new RegExp(m.menu_api_keys()) }))
  expect(await heading(m.keys_verify_title())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.keys_create() })).toBeNull()
  await user.click(screen.getByRole('button', { name: m.step_email_resend() }))
  expect(await screen.findByText(m.status_sent())).toBeTruthy()
  const [, init] = fetch.mock.calls.find(([url]) => url === '/api/v1/auth/verification')!
  expect(init).toMatchObject({ method: 'POST', body: undefined })

  await user.keyboard('{Control>}k{/Control}')
  await user.type(await screen.findByRole('combobox'), m.keys_create_title())
  await user.keyboard('{Enter}')
  await waitFor(() => expect(screen.queryByRole('combobox')).toBeNull())
  expect(screen.queryByLabelText(m.keys_name_label())).toBeNull()
})

test('a create refused as unverified shows the explanation, not a lost role', async () => {
  serve({ 'POST /organizations/o1/api-keys': () => [403, { error: 'email_not_verified' }] })
  const user = open('/o/o1/keys')
  await user.click(await screen.findByRole('button', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(await heading(m.keys_verify_title())).toBeTruthy()
  expect(screen.queryByText(m.role_lost())).toBeNull()
})

test.each([
  ['signed in', 200, asha],
  ['signed out', 401, null],
])('the email link verifies once when %s', async (_, status, body) => {
  const fetch = serve({ 'GET /auth/current': () => [status, body], 'POST /auth/verify': () => [200] })
  window.history.pushState(null, '', '/verify-email#tok-1')
  render(
    <StrictMode>
      <App />
    </StrictMode>,
  )
  expect(await heading(m.step_email_done())).toBeTruthy()
  expect(screen.getByRole('link', { name: m.continue_on() }).getAttribute('href')).toBe('/')
  const sent = fetch.mock.calls.filter(([url]) => String(url).includes('/auth/verify'))
  // The token travels in the body, never in an address, and leaves the page's own address once used.
  expect(sent.map(([url, init]) => [url, init?.body])).toEqual([['/api/v1/auth/verify', '{"token":"tok-1"}']])
  expect(window.location.hash).toBe('')
})

test('an email link opened without the account signed in asks for its password', async () => {
  const sent: unknown[] = []
  serve({
    'GET /auth/current': () => [401],
    'POST /auth/verify': (init) => {
      const body = JSON.parse(String(init?.body))
      sent.push(body)
      if (!body.password) return [409, { error: 'sign_in_needed' }]
      return body.password === 'long-enough-password' ? [200] : [400, { error: 'wrong_password' }]
    },
  })
  const user = open('/verify-email#tok-2')
  const password = await screen.findByLabelText<HTMLInputElement>(m.field_password())
  expect(screen.getByRole('link', { name: m.auth_forgot_link() }).getAttribute('href')).toBe('/forgot-password')
  await user.type(password, 'not-the-password{Enter}')
  expect(await screen.findByText(m.verify_wrong_password())).toBeTruthy()
  await user.clear(password)
  await user.type(password, 'long-enough-password{Enter}')
  expect(await heading(m.step_email_done())).toBeTruthy()
  expect(sent).toEqual([
    { token: 'tok-2' },
    { token: 'tok-2', password: 'not-the-password' },
    { token: 'tok-2', password: 'long-enough-password' },
  ])
})

test('a spent email link is reported as not valid', async () => {
  serve({ 'POST /auth/verify': () => [400, { error: 'invalid_verification_token' }] })
  open('/verify-email#old')
  expect(await heading(m.reset_invalid_title())).toBeTruthy()
  expect(screen.queryByText(m.verify_done_text())).toBeNull()
})

test('a failed email check can be retried', async () => {
  let failures = 1
  serve({ 'POST /auth/verify': () => (failures-- > 0 ? [500] : [200]) })
  const user = open('/verify-email#tok')
  await user.click(await screen.findByRole('button', { name: m.retry() }))
  expect(await heading(m.step_email_done())).toBeTruthy()
})

test('a spent reset link is reported as not valid', async () => {
  serve({ 'POST /auth/reset': () => [400, { error: 'invalid_reset_token' }] })
  const user = open('/reset-password#old')
  await user.type(await screen.findByLabelText(m.reset_new_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.reset_save() }))
  expect(await heading(m.reset_invalid_title())).toBeTruthy()
  expect(screen.getByRole('link', { name: m.reset_request_new() })).toBeTruthy()
  expect(screen.queryByText(m.reset_done())).toBeNull()
})

test('refused names and passwords state the rule', async () => {
  serve({ 'PATCH /organizations/o1': () => [400], 'PATCH /auth/current': () => [400], 'POST /auth/password': () => [400] })
  const user = open('/o/o1/settings')
  await user.type(await screen.findByLabelText(m.field_name()), ' x')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.error_name())).toBeTruthy()

  await user.keyboard('{Control>}k{/Control}')
  await user.type(await screen.findByRole('combobox'), m.account())
  await user.keyboard('{Enter}')
  await user.type(await screen.findByLabelText(m.field_name()), ' x')
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByText(m.error_profile_name())).toBeTruthy()

  await user.type(screen.getByLabelText(m.password_current()), 'old-password-1')
  await user.type(screen.getByLabelText(m.reset_new_password()), 'long-enough-password')
  await user.click(screen.getByRole('button', { name: m.password_change() }))
  expect(await screen.findByText(m.error_password())).toBeTruthy()
})

test('a failed sign out on the load failure screen is explained', async () => {
  serve({ 'GET /organizations': () => [500], 'POST /auth/logout': () => [429] })
  const user = open('/')
  await user.click(await screen.findByRole('button', { name: m.sign_out() }))
  expect(await screen.findByText(m.error_rate_limit())).toBeTruthy()
})

test.each([en, hi, ar])('revoke and cancel are different words', (messages) => {
  expect(messages.keys_revoke).not.toBe(messages.cancel)
  expect(messages.keys_revoke_action).not.toContain(messages.cancel)
})

test('a workspace suspended meanwhile is not called a lost role', async () => {
  let suspended = false
  serve({
    'GET /organizations': () => [200, [{ ...studio, suspended }, other]],
    'POST /organizations/o1/api-keys': () => {
      suspended = true
      return [403, { error: 'organization_suspended' }]
    },
  })
  const user = open('/o/o1/keys')
  await user.click(await screen.findByRole('button', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(await screen.findByText(m.error_suspended())).toBeTruthy()
  expect(await screen.findByText(m.suspended_notice())).toBeTruthy()
  expect(screen.queryByText(m.role_lost())).toBeNull()
})

test('the limit of keys is explained in the form', async () => {
  serve({ 'POST /organizations/o1/api-keys': () => [409, { error: 'too_many_keys' }] })
  const user = open('/o/o1/keys')
  await user.click(await screen.findByRole('button', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(await screen.findByText(m.error_too_many_keys())).toBeTruthy()
})

test('a notice stays on the page it was said on', async () => {
  serve({ 'POST /organizations/o1/api-keys': () => [403, { error: 'forbidden' }] })
  const user = open('/o/o1/keys')
  await user.click(await screen.findByRole('button', { name: m.keys_create() }))
  await user.type(await screen.findByLabelText(m.keys_name_label()), 'Website')
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: m.keys_create() }))
  expect(await screen.findByText(m.role_lost())).toBeTruthy()
  await user.click(screen.getByRole('link', { name: m.menu_home() }))
  await heading(/Asha$/)
  expect(screen.queryByText(m.role_lost())).toBeNull()
})

test('only a refused name is told the rule for names', async () => {
  serve({
    'PATCH /organizations/o1': () => [400, null],
    'POST /organizations/o1/store/orders': () => [400, { error: 'invalid_request' }],
    'POST /organizations/o1/projects/p1/transfers': () => [503, { error: 'maintenance' }],
  })
  const text = (request: Promise<unknown>) => request.then(() => '', (cause: Error) => cause.message)
  expect(await text(api('/organizations/o1', 'PATCH', {}))).toBe(m.error_name())
  expect(await text(api('/organizations/o1/store/orders', 'POST', {}))).toBe(m.error_invalid())
  // A form sent while maintenance starts shows the notice too.
  const maintenance = vi.fn()
  window.addEventListener(maintenanceEvent, maintenance, { once: true })
  await text(apiForm('/organizations/o1/projects/p1/transfers', new FormData()))
  expect(maintenance).toHaveBeenCalledOnce()
})

test('organization settings and its menu lead to money pages, for managers only', async () => {
  serve()
  const user = open('/o/o1/settings')
  expect((await screen.findByRole('link', { name: m.menu_balance() })).getAttribute('href')).toBe('/o/o1/balance')
  expect(screen.getByRole('link', { name: m.menu_payments() }).getAttribute('href')).toBe('/o/o1/payments')
  await user.click(screen.getByRole('button', { name: m.organization_switch({ name: 'Asha Studio' }) }))
  expect(await screen.findByRole('menuitem', { name: m.menu_services() })).toBeTruthy()
  await user.click(screen.getByRole('menuitem', { name: m.menu_store() }))
  await waitFor(() => expect(window.location.pathname).toBe('/o/o1/store'))
  cleanup()
  open('/o/o2/settings')
  expect(await screen.findByText(m.organization_read_only())).toBeTruthy()
  expect(screen.queryByRole('link', { name: m.menu_balance() })).toBeNull()
})

test('a suspended workspace says so and cannot make new keys', async () => {
  serve({ 'GET /organizations': () => [200, [{ ...studio, suspended: true }, other]] }, [siteKey])
  open('/o/o1/keys')
  expect(await screen.findByText(m.suspended_notice())).toBeTruthy()
  await screen.findByText('Website')
  const create = screen.getByRole('button', { name: m.keys_create() })
  expect((create as HTMLButtonElement).disabled).toBe(true)
  expect(screen.getByText(m.suspended_create_hint())).toBeTruthy()
})

test('account mail follows the language the panel is used in', async () => {
  const fetch = serve({ 'GET /auth/current': () => [200, { ...asha, language: 'hi' }], 'PUT /auth/language': () => [200, asha] })
  open('/')
  await waitFor(() => expect(fetch.mock.calls.some(([url, init]) => String(url).endsWith('/auth/language') && init?.method === 'PUT')).toBe(true))
  const sent = fetch.mock.calls.find(([url]) => String(url).endsWith('/auth/language'))
  expect(JSON.parse(String(sent?.[1]?.body))).toEqual({ language: 'en' })
})

test('no language update is sent when it already matches', async () => {
  const fetch = serve()
  open('/')
  expect(await screen.findByRole('heading', { level: 1 })).toBeTruthy()
  expect(fetch.mock.calls.some(([url]) => String(url).endsWith('/auth/language'))).toBe(false)
})
