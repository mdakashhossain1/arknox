import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Organization, User } from '../api'
import App from '../App'
import { formatDay, isolate } from '../format'
import type { Members } from '../pages/memberApi'
import { m } from '../paraglide/messages'

const asha: User = { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en' }
const studio: Organization = { pid: 'o1', name: 'Asha Studio', role: 'owner' }
const everyone: Members = {
  members: [
    { pid: 'u1', name: 'Asha Sharma', role: 'owner', you: true, email: 'asha@example.com' },
    { pid: 'u2', name: 'Ravi K', role: 'admin', you: false, email: 'ravi@example.com' },
    { pid: 'u3', name: 'Meera Das', role: 'member', you: false, email: 'meera@example.com' },
  ],
  invitations: [
    { pid: 'i1', email: 'dev@example.com', role: 'member', ends_at: '2026-12-31T10:00:00Z', ended: false },
    { pid: 'i2', email: 'old@example.com', role: 'admin', ends_at: '2026-12-01T10:00:00Z', ended: true },
  ],
}

type Reply = [status: number, body?: unknown]
type Routes = Record<string, (init?: RequestInit) => Reply>

function serve(routes: Routes) {
  const all: Routes = {
    'GET /auth/current': () => [200, asha],
    'GET /organizations': () => [200, [studio]],
    'GET /organizations/o1/api-keys': () => [200, []],
    'GET /organizations/o1/members': () => [200, everyone],
    ...routes,
  }
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const [status, body] = all[`${init?.method ?? 'GET'} ${url.replace('/api/v1', '')}`]?.(init) ?? [404]
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return (method: string, path: string) =>
    fetch.mock.calls
      .filter(([url, init]) => url === `/api/v1${path}` && (init?.method ?? 'GET') === method)
      .map(([, init]) => (init?.body ? JSON.parse(String(init.body)) : null))
}

function open(path: string) {
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return user
}

const rowOf = async (text: string) => (await screen.findByText(text)).closest('li')!
const menuOf = async (user: ReturnType<typeof userEvent.setup>, name: string, item: string) => {
  await user.click(await screen.findByRole('button', { name: m.members_more({ name: isolate(name) }) }))
  await user.click(await screen.findByRole('menuitem', { name: item }))
}

beforeEach(() => {
  localStorage.clear()
  sessionStorage.clear()
})
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('an owner sees everyone with their role, and the invitations', async () => {
  serve({})
  open('/o/o1/members')
  expect(within(await rowOf('Asha Sharma')).getByText(m.members_you())).toBeTruthy()
  expect(within(await rowOf('Ravi K')).getByText('ravi@example.com')).toBeTruthy()
  expect(screen.getAllByRole('combobox')).toHaveLength(2)
  const waiting = await rowOf('dev@example.com')
  expect(within(waiting).getByText(m.invitation_ends({ date: formatDay('2026-12-31T10:00:00Z') }))).toBeTruthy()
  expect(within(await rowOf('old@example.com')).getByText(m.invitation_over())).toBeTruthy()
})

test('a member sees names and roles only', async () => {
  serve({
    'GET /organizations': () => [200, [{ ...studio, role: 'member' }]],
    'GET /organizations/o1/members': () => [
      200,
      { members: everyone.members.map(({ pid, name, role }) => ({ pid, name, role, you: pid === 'u3' })) },
    ],
  })
  open('/o/o1/members')
  await rowOf('Ravi K')
  expect(screen.queryByRole('button', { name: m.invite() })).toBeNull()
  expect(screen.queryByRole('combobox')).toBeNull()
  expect(screen.queryByText(m.invitations())).toBeNull()
  expect(screen.getAllByRole('button', { name: /^More for/ })).toHaveLength(1)
})

test('an admin invites members only and decides about members only', async () => {
  serve({ 'GET /organizations': () => [200, [{ ...studio, role: 'admin' }]] })
  const user = open('/o/o1/members')
  await rowOf('Ravi K')
  expect(screen.queryByRole('combobox')).toBeNull()
  expect(screen.getByRole('button', { name: m.members_more({ name: isolate('Meera Das') }) })).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.members_more({ name: isolate('Ravi K') }) })).toBeNull()
  expect(screen.queryByRole('button', { name: m.members_more({ name: isolate('old@example.com') }) })).toBeNull()
  await user.click(screen.getByRole('button', { name: m.invite() }))
  expect(within(await screen.findByRole('dialog')).getAllByRole('radio')).toHaveLength(1)
})

test('an invitation is sent, and a refusal is said in the dialog', async () => {
  let refuse = true
  const calls = serve({
    'POST /organizations/o1/invitations': () => (refuse ? [409, { error: 'already_member' }] : [200, null]),
  })
  const user = open('/o/o1/members')
  await user.click(await screen.findByRole('button', { name: m.invite() }))
  const dialog = await screen.findByRole('dialog')
  await user.type(within(dialog).getByLabelText(m.field_email()), 'new@example.com')
  await user.click(within(dialog).getByRole('radio', { name: new RegExp(m.role_admin()) }))
  await user.click(within(dialog).getByRole('button', { name: m.invite_send() }))
  expect(await within(dialog).findByText(m.error_already_member())).toBeTruthy()
  refuse = false
  await user.click(within(dialog).getByRole('button', { name: m.invite_send() }))
  expect(await screen.findByText(m.invite_sent({ email: isolate('new@example.com') }))).toBeTruthy()
  expect(calls('POST', '/organizations/o1/invitations')[1]).toEqual({ email: 'new@example.com', role: 'admin' })
  expect(calls('GET', '/organizations/o1/members').length).toBe(2)
})

test('a role is changed from the list', async () => {
  const calls = serve({ 'PATCH /organizations/o1/members/u3': () => [200, null] })
  const user = open('/o/o1/members')
  await user.click(await screen.findByRole('combobox', { name: m.members_role_of({ name: isolate('Meera Das') }) }))
  await user.click(await screen.findByRole('option', { name: m.role_admin() }))
  expect(
    await screen.findByText(m.members_role_changed({ name: isolate('Meera Das'), role: m.role_admin() })),
  ).toBeTruthy()
  expect(calls('PATCH', '/organizations/o1/members/u3')).toEqual([{ role: 'admin' }])
})

test('removing asks first, and a person gone meanwhile is said', async () => {
  const calls = serve({})
  const user = open('/o/o1/members')
  await menuOf(user, 'Meera Das', m.member_remove())
  const dialog = await screen.findByRole('alertdialog')
  expect(within(dialog).getByRole('link', { name: m.member_open_keys() }).getAttribute('href')).toBe('/o/o1/keys')
  await user.click(within(dialog).getByRole('button', { name: m.member_remove() }))
  expect(await screen.findByText(m.members_gone())).toBeTruthy()
  expect(calls('DELETE', '/organizations/o1/members/u3')).toHaveLength(1)
})

test('another owner takes a mailed code', async () => {
  const calls = serve({
    'POST /organizations/o1/members/u2/owner/code': () => [200, { email: 'a***@example.com' }],
    'POST /organizations/o1/members/u2/owner': (init) =>
      JSON.parse(String(init?.body)).code === '123456' ? [200, null] : [400, { error: 'invalid_code' }],
  })
  const user = open('/o/o1/members')
  await menuOf(user, 'Ravi K', m.owner_make())
  const dialog = await screen.findByRole('dialog')
  expect(calls('POST', '/organizations/o1/members/u2/owner/code')).toHaveLength(0)
  await user.click(within(dialog).getByRole('button', { name: m.delete_send_code() }))
  await within(dialog).findByText(m.delete_code_sent({ email: isolate('a***@example.com') }))
  const confirm = within(dialog).getByRole('button', { name: m.owner_make() })
  await user.click(confirm)
  expect(await within(dialog).findByText(m.delete_code_missing())).toBeTruthy()
  const digits = within(dialog)
    .getAllByRole('textbox')
    .filter((input) => (input as HTMLInputElement).maxLength !== 0)
  await user.click(digits[0])
  await user.keyboard('999999')
  await user.click(confirm)
  expect(await within(dialog).findByText(m.delete_code_wrong())).toBeTruthy()
  await user.click(digits[0])
  await user.keyboard('123456')
  await user.click(confirm)
  expect(
    await screen.findByText(m.members_role_changed({ name: isolate('Ravi K'), role: m.role_owner() })),
  ).toBeTruthy()
})

test('the only owner is told why they cannot leave; another person goes home', async () => {
  let refuse = true
  serve({ 'POST /organizations/o1/leave': () => (refuse ? [409, { error: 'last_owner' }] : [200, null]) })
  const user = open('/o/o1/members')
  await menuOf(user, 'Asha Sharma', m.member_leave())
  const dialog = await screen.findByRole('alertdialog')
  await user.click(within(dialog).getByRole('button', { name: m.member_leave() }))
  expect(await within(dialog).findByText(m.error_last_owner())).toBeTruthy()
  refuse = false
  await user.click(within(dialog).getByRole('button', { name: m.member_leave() }))
  await waitFor(() => expect(window.location.pathname).toBe('/'))
  expect(await screen.findAllByText(m.organization_none())).toBeTruthy()
})

test('an invitation is sent again or cancelled', async () => {
  let refuse = true
  const calls = serve({
    'POST /organizations/o1/invitations/i1/resend': () => (refuse ? [429, { error: 'invitation_limit' }] : [200, null]),
    'DELETE /organizations/o1/invitations/i1': () => [200, null],
  })
  const user = open('/o/o1/members')
  await menuOf(user, 'dev@example.com', m.invitation_again())
  expect(await screen.findByText(m.error_invitation_mail_limit())).toBeTruthy()
  refuse = false
  await menuOf(user, 'dev@example.com', m.invitation_again())
  expect(await screen.findByText(m.invite_sent({ email: isolate('dev@example.com') }))).toBeTruthy()
  await menuOf(user, 'dev@example.com', m.invitation_cancel())
  const dialog = await screen.findByRole('alertdialog')
  await user.click(within(dialog).getByRole('button', { name: m.invitation_cancel() }))
  await waitFor(() => expect(calls('DELETE', '/organizations/o1/invitations/i1')).toHaveLength(1))
})

const invitation = {
  organization: 'Asha Studio',
  role: 'member',
  invited_by: 'Asha Sharma',
  email: 'd***@example.com',
  reader: 'signed_out',
}

test('an invited person without an account opens one and lands in the organization', async () => {
  const dev: User = { ...asha, pid: 'u9', name: 'Dev', email: 'dev@example.com' }
  const calls = serve({
    'GET /auth/current': () => [401],
    'POST /invitations/view': () => [200, invitation],
    'POST /invitations/register': () => [200, { user: dev, organization: { ...studio, role: 'member' } }],
    'GET /organizations': () => [200, [{ ...studio, role: 'member' }]],
  })
  const user = open('/join#secret')
  expect(await screen.findByRole('heading', { name: m.join_title({ organization: isolate('Asha Studio') }) })).toBeTruthy()
  expect(screen.getByText(m.join_as_member({ name: isolate('Asha Sharma') }))).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.auth_register() }))
  await user.type(screen.getByLabelText(m.field_name()), 'Dev')
  await user.type(screen.getByLabelText(m.field_password()), 'correct-horse-battery')
  await user.click(screen.getByRole('button', { name: m.join() }))
  await waitFor(() => expect(window.location.pathname).toBe('/o/o1'))
  expect(window.location.hash).toBe('')
  expect(calls('POST', '/invitations/register')[0]).toMatchObject({ token: 'secret', name: 'Dev', language: 'en' })
})

test('signing in comes back to the invitation, which is then accepted', async () => {
  let signedIn = false
  const calls = serve({
    'GET /auth/current': () => (signedIn ? [200, asha] : [401]),
    'POST /auth/login': () => {
      signedIn = true
      return [200, asha]
    },
    'POST /invitations/view': () => [200, { ...invitation, reader: signedIn ? 'invited' : 'signed_out' }],
    'POST /invitations/accept': () => [200, studio],
  })
  const user = open('/join#secret')
  await user.click(await screen.findByRole('link', { name: m.auth_login() }))
  await user.type(await screen.findByLabelText(m.field_email()), 'asha@example.com')
  await user.type(screen.getByLabelText(m.field_password()), 'correct-horse-battery')
  await user.click(screen.getByRole('button', { name: m.auth_login() }))
  await user.click(await screen.findByRole('button', { name: m.join() }))
  await waitFor(() => expect(window.location.pathname).toBe('/o/o1'))
  expect(calls('POST', '/invitations/accept')).toEqual([{ token: 'secret' }])
})

test('another account can sign out and stay on the invitation', async () => {
  let signedIn = true
  serve({
    'GET /auth/current': () => (signedIn ? [200, asha] : [401]),
    'POST /auth/logout': () => {
      signedIn = false
      return [200, null]
    },
    'POST /invitations/view': () => [200, { ...invitation, reader: signedIn ? 'other' : 'signed_out' }],
  })
  const user = open('/join#secret')
  expect(await screen.findByText(m.join_other({ email: isolate('asha@example.com') }))).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.join_switch() }))
  expect(await screen.findByRole('button', { name: m.auth_register() })).toBeTruthy()
  expect(window.location.pathname + window.location.hash).toBe('/join#secret')
})

test('a link that ended says so', async () => {
  serve({ 'POST /invitations/view': () => [400, { error: 'invitation_ended' }] })
  open('/join#secret')
  expect(await screen.findByRole('heading', { name: m.join_ended_title() })).toBeTruthy()
})

test('Google sign-in, which ends on Home, still comes back to the invitation', async () => {
  let signedIn = false
  serve({
    'GET /auth/current': () => (signedIn ? [200, asha] : [401]),
    'POST /invitations/view': () => [200, { ...invitation, reader: signedIn ? 'invited' : 'signed_out' }],
  })
  open('/join#secret')
  await screen.findByRole('button', { name: m.auth_register() })
  cleanup()
  signedIn = true
  open('/')
  expect(await screen.findByRole('button', { name: m.join() })).toBeTruthy()
  // Once: "Not now" goes Home and stays there.
  expect(sessionStorage.length).toBe(0)
})

test('a role changed meanwhile loads the list again as that role sees it', async () => {
  let role: Organization['role'] = 'admin'
  const calls = serve({
    'GET /organizations': () => [200, [{ ...studio, role }]],
    'DELETE /organizations/o1/members/u3': () => {
      role = 'member'
      return [403, { error: 'forbidden' }]
    },
  })
  const user = open('/o/o1/members')
  await menuOf(user, 'Meera Das', m.member_remove())
  await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: m.member_remove() }))
  expect(await screen.findByText(m.role_lost())).toBeTruthy()
  await waitFor(() => expect(calls('GET', '/organizations/o1/members').length).toBeGreaterThan(1))
  await waitFor(() => expect(screen.queryByRole('button', { name: m.invite() })).toBeNull())
})
