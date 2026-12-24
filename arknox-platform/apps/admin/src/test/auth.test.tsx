import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Session, Staff } from '../data'
import { m } from '../paraglide/messages'

const owner: Staff = {
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role: 'owner',
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
}
const ready = (): Session => ({ step: 'ready', staff: owner, expiresAt: Date.now() + 30 * 60_000 })
const anonymous: Session = { step: 'anonymous' }

type Reply = { status?: number; body?: unknown }
type Route = Reply | (() => Reply)

function serve(routes: Record<string, Route>) {
  const calls: { path: string; body?: unknown }[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '').replace(/\?.*/, '')
    calls.push({ path, body: init?.body && JSON.parse(init.body as string) })
    const route = routes[path] ?? { status: 404, body: { error: 'not_found' } }
    const reply = typeof route === 'function' ? route() : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return { calls, body: (path: string) => calls.find((call) => call.path === path)?.body }
}

function open(path: string) {
  window.history.pushState(null, '', path)
  render(<App />)
  return userEvent.setup()
}

const heading = (name: string) => screen.findByRole('heading', { name })

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

afterEach(() => {
  cleanup()
  sessionStorage.clear()
  vi.unstubAllGlobals()
})

test('a signed-out visit lands on sign in, whatever browser storage says', async () => {
  sessionStorage.setItem('arknox.admin.mock-session', 'ready')
  serve({ '/auth/session': { body: anonymous } })
  open('/staff')
  expect(await heading(m.sign_in_title())).toBeTruthy()
})

test('sign in sends the password and moves to the code step', async () => {
  const api = serve({ '/auth/session': { body: anonymous }, '/auth/sign-in': { body: { step: 'code' } } })
  const user = open('/sign-in')
  await user.type(await screen.findByLabelText(m.email()), 'asha@example.org')
  await user.type(screen.getByLabelText(m.password()), 'correct horse battery')
  await user.click(screen.getByRole('button', { name: m.continue_label() }))
  expect(await heading(m.code_title())).toBeTruthy()
  expect(api.body('/auth/sign-in')).toEqual({ email: 'asha@example.org', password: 'correct horse battery' })
})

test('a refused sign in shows the message for its code', async () => {
  serve({ '/auth/session': { body: anonymous }, '/auth/sign-in': { status: 401, body: { error: 'invalid_credentials' } } })
  const user = open('/sign-in')
  await user.type(await screen.findByLabelText(m.email()), 'asha@example.org')
  await user.type(screen.getByLabelText(m.password()), 'wrong')
  await user.click(screen.getByRole('button', { name: m.continue_label() }))
  expect(await screen.findByText(m.error_invalid_credentials())).toBeTruthy()
})

test('an invite takes its token from the hash and sends name and password', async () => {
  const api = serve({
    '/auth/session': { body: anonymous },
    '/auth/invite': { body: { email: 'asha@example.org' } },
    '/auth/invite/accept': { body: { step: 'setup' } },
    '/auth/two-factor/secret': { body: { secret: 'JBSWY3DPEHPK3PXP', uri: 'otpauth://totp/x?secret=JBSWY3DPEHPK3PXP' } },
  })
  const user = open('/invite#the-token')
  await user.type(await screen.findByLabelText(m.name()), 'Asha Rao')
  await user.type(screen.getByLabelText(m.new_password()), 'correct horse battery')
  await user.click(screen.getByRole('button', { name: m.continue_label() }))
  expect(await heading(m.setup_title())).toBeTruthy()
  expect(api.body('/auth/invite')).toEqual({ token: 'the-token' })
  expect(api.body('/auth/invite/accept')).toEqual({ token: 'the-token', name: 'Asha Rao', password: 'correct horse battery' })
})

test('an expired link says so', async () => {
  serve({ '/auth/session': { body: anonymous }, '/auth/invite': { status: 400, body: { error: 'invite_expired' } } })
  open('/invite#gone')
  expect(await screen.findByText(m.error_invite_expired())).toBeTruthy()
})

test('a backup code signs in', async () => {
  const api = serve({
    '/auth/session': { body: { step: 'code' } },
    '/auth/verify': () => ({ body: { session: ready(), backupCodesLeft: 9 } }),
    '/account': { body: { backupCodesLeft: 9, passwordChangedAt: owner.invitedAt, authenticatorSince: owner.invitedAt } },
  })
  const user = open('/two-factor')
  await user.click(await screen.findByRole('button', { name: m.use_backup_code() }))
  await user.type(screen.getByLabelText(m.backup_code()), 'ABCD-EFGH')
  await user.click(screen.getByRole('button', { name: m.verify() }))
  await waitFor(() => expect(api.body('/auth/verify')).toEqual({ code: 'ABCD-EFGH' }))
  await waitFor(() => expect(window.location.pathname).toBe('/'))
})

test('not_found reloads the session, and an ended one lands on sign in', async () => {
  let session: Session = ready()
  serve({
    '/auth/session': () => ({ body: session }),
    '/account': () => {
      session = anonymous
      return { status: 404, body: { error: 'not_found' } }
    },
  })
  open('/account')
  expect(await heading(m.sign_in_title())).toBeTruthy()
})

test('setup reloaded after the code offers to finish', async () => {
  const api = serve({
    '/auth/session': { body: { step: 'setup' } },
    '/auth/two-factor/finish': () => ({ body: ready() }),
  })
  const user = open('/two-factor/setup')
  expect(await screen.findByText(m.setup_already())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.finish() }))
  await waitFor(() => expect(api.calls.some((call) => call.path === '/auth/two-factor/finish')).toBe(true))
})

test('an unreachable API offers a retry instead of a spinner', async () => {
  vi.stubGlobal('fetch', async () => {
    throw new TypeError('offline')
  })
  open('/')
  expect(await screen.findByRole('button', { name: m.retry() })).toBeTruthy()
})

test('reset sign-in is offered for others, never for yourself', async () => {
  const other: Staff = { ...owner, pid: 'b7c1f0de-0000-4000-8000-000000000002', name: 'Bo Li', email: 'bo@example.org' }
  serve({ '/auth/session': () => ({ body: ready() }), '/staff': { body: [owner, other] }, '/audit': { body: { items: [] } } })
  open(`/staff/${owner.pid}`)
  expect(await screen.findByRole('button', { name: m.make_role({ role: m.role_support() }) })).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.reset_sign_in() })).toBeNull()
  cleanup()
  open(`/staff/${other.pid}`)
  expect(await screen.findByRole('button', { name: m.reset_sign_in() })).toBeTruthy()
})

test('a server task in the audit log is named Server, without the staff badge', async () => {
  const event = { pid: 'e1', at: owner.invitedAt, actor: { pid: '00000000-0000-0000-0000-000000000000', name: '', kind: 'staff' }, action: 'staff_two_factor_reset' }
  serve({ '/auth/session': () => ({ body: ready() }), '/staff': { body: [owner] }, '/audit': { body: { items: [event] } } })
  open('/audit')
  // The audit page loads lazily; give its first render the same room as the other lazy pages.
  expect((await screen.findAllByText(m.actor_server(), {}, { timeout: 5000 })).length).toBeGreaterThan(0)
  expect(within(screen.getByRole('table')).queryByText(m.actor_staff())).toBeNull()
})

test('an audit event about money alone shows its amount', async () => {
  const event = { pid: 'e1', at: owner.invitedAt, actor: { pid: owner.pid, name: owner.name, kind: 'staff' }, action: 'balance_adjusted', amount: { amount: 5_000, currency: 'INR' } }
  serve({ '/auth/session': () => ({ body: ready() }), '/staff': { body: [owner] }, '/audit': { body: { items: [event] } } })
  open('/audit')
  // In the table and on the phone's card.
  expect(await screen.findAllByText(m.audit_amount({ amount: '₹50.00' }), {}, { timeout: 5000 })).toHaveLength(2)
})
