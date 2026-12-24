import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { m } from '../paraglide/messages'
import { isolate } from '../format'

const asha: User = {
  pid: 'u1',
  name: 'Asha Sharma',
  email: 'asha@example.com',
  email_verified: true,
  language: 'en',
  phone: '+919876543210',
  phone_country: 'IN',
  phone_verified: false,
}
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }

type Reply = [status: number, body?: unknown]

function serve(routes: Record<string, (init?: RequestInit) => Reply>, sms = true, botCheck: unknown = null) {
  const all: Record<string, (init?: RequestInit) => Reply> = {
    'GET /platform': () => [200, { maintenance: { on: false }, links: [], bot_check: botCheck, phone_verification: sms }],
    'GET /auth/current': () => [200, asha],
    'GET /organizations': () => [200, [studio]],
    'GET /organizations/o1/api-keys': () => [200, []],
    ...routes,
  }
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      const [status, body] = all[`${init?.method ?? 'GET'} ${url.replace('/api/v1', '').split('?')[0]}`]?.(init) ?? [404]
      return new Response(JSON.stringify(body ?? null), { status })
    }),
  )
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  delete window.turnstile
})

test('no verify button while SMS is off', async () => {
  serve({}, false)
  window.history.pushState(null, '', '/account')
  render(<App />)
  expect(await screen.findByLabelText(`${m.field_phone()} (+91)`)).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.phone_verify() })).toBeNull()
})

test('a texted code verifies the saved number, in whatever digits it is typed', async () => {
  let sent: unknown
  serve({
    'POST /auth/current/phone/code': () => [200, { phone: '+••••••••••10' }],
    'POST /auth/current/phone/verify': (init) => {
      sent = JSON.parse(String(init?.body))
      return [200, { ...asha, phone_verified: true }]
    },
  })
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await user.click(await screen.findByRole('button', { name: m.phone_verify() }))
  const dialog = await screen.findByRole('dialog')
  await user.click(within(dialog).getByRole('button', { name: m.phone_send_code() }))
  expect(await within(dialog).findByText(m.phone_code_sent({ phone: isolate('+••••••••••10') }))).toBeTruthy()
  await user.click(within(dialog).getAllByRole('textbox')[0]!)
  await user.keyboard('१२३٤٥6')
  await user.click(within(dialog).getByRole('button', { name: m.phone_verify_confirm() }))
  expect(await screen.findByText(m.phone_verified())).toBeTruthy()
  expect(sent).toEqual({ code: '123456' })
})

test('the security check token travels with the code request and a refusal is explained', async () => {
  window.turnstile = {
    render: (element, options) => {
      const field = document.createElement('input')
      field.type = 'hidden'
      field.name = String(options['response-field-name'])
      field.value = 'token-1'
      element.append(field)
      return 'widget'
    },
    remove: () => {},
  }
  let headers: HeadersInit | undefined
  serve(
    {
      'POST /auth/current/phone/code': (init) => {
        headers = init?.headers
        return [429, { error: 'sms_daily_limit' }]
      },
    },
    true,
    { site_key: 'site' },
  )
  window.history.pushState(null, '', '/account')
  render(<App />)
  const user = userEvent.setup()
  await user.click(await screen.findByRole('button', { name: m.phone_verify() }))
  const dialog = await screen.findByRole('dialog')
  await within(dialog).findByTestId('bot-check')
  await vi.waitFor(() => expect(dialog.querySelector('input[type=hidden]')).toBeTruthy())
  await user.click(within(dialog).getByRole('button', { name: m.phone_send_code() }))
  expect(await within(dialog).findByText(m.error_daily_limit())).toBeTruthy()
  expect(headers).toMatchObject({ 'cf-turnstile-response': 'token-1' })
})
