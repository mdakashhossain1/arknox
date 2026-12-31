import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { ContactMessage, Session, Staff, StaffRole } from '../data'
import { m } from '../paraglide/messages'

const person = (role: StaffRole): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

type Reply = { status?: number; body?: unknown }

function serve(role: StaffRole, routes: Record<string, Reply | ((query: URLSearchParams) => Reply)>) {
  const asked: string[] = []
  const session: Session = { step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const [path, search] = url.replace('/api/v1/admin', '').split('?')
    asked.push(`${init?.method ?? 'GET'} ${path}?${search ?? ''}`)
    const route = routes[`${init?.method ?? 'GET'} ${path}`] ?? (path === '/auth/session' ? { body: session } : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? route(new URLSearchParams(search)) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return asked
}

function open(path: string) {
  window.history.pushState(null, '', path)
  render(<App />)
  return userEvent.setup()
}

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

const PID = '5d2f3a60-1111-4222-8333-444455556666'
const summary = { pid: PID, name: 'Asha Verma', email: 'asha@example.org', service: 'Web Development', status: 'new' as const, createdAt: new Date(Date.now() - 3_600_000).toISOString() }
const full: ContactMessage = { ...summary, phone: '+91 98765 43210', message: 'I need a small website for my shop.', country: 'IN' }

test('the inbox lists new messages first and reads one in a sheet', async () => {
  const asked = serve('support', {
    'GET /contact-messages': { body: { items: [summary], total: 1, page: 1, pageSize: 20 } },
    [`GET /contact-messages/${PID}`]: { body: full },
  })
  const user = open('/messages')
  expect((await screen.findAllByText('Asha Verma', {}, { timeout: 5000 })).length).toBeGreaterThan(0)
  expect(asked.some((line) => line.startsWith('GET /contact-messages?') && line.includes('status=new'))).toBe(true)
  await user.click(screen.getAllByText('Asha Verma')[0])
  expect(await screen.findByText('I need a small website for my shop.')).toBeDefined()
  expect(screen.getByText('+91 98765 43210')).toBeDefined()
  expect(screen.getByRole('button', { name: m.message_mark_handled() })).toBeDefined()
  expect(screen.getByText('India')).toBeDefined()
  expect(screen.queryByText('IN')).toBeNull()
})

test('Mark handled calls the API once and shows the message as handled', async () => {
  const asked = serve('owner', {
    'GET /contact-messages': { body: { items: [summary], total: 1, page: 1, pageSize: 20 } },
    [`GET /contact-messages/${PID}`]: { body: full },
    [`POST /contact-messages/${PID}/handle`]: { body: { ...full, status: 'handled', handledAt: new Date().toISOString() } },
  })
  const user = open(`/messages?message=${PID}`)
  const button = await screen.findByRole('button', { name: m.message_mark_handled() }, { timeout: 5000 })
  await user.click(button)
  await waitFor(() => expect(screen.queryByRole('button', { name: m.message_mark_handled() })).toBeNull())
  expect(asked.filter((line) => line.includes('/handle')).length).toBe(1)
  expect(within(screen.getByRole('dialog')).getAllByText(m.messages_status_handled()).length).toBeGreaterThan(0)
})

test('an empty inbox says so', async () => {
  serve('support', { 'GET /contact-messages': { body: { items: [], total: 0, page: 1, pageSize: 20 } } })
  open('/messages')
  expect(await screen.findByText(m.messages_empty_new(), {}, { timeout: 5000 })).toBeDefined()
})

test('Finance has no inbox: no menu entry and the page is not found', async () => {
  serve('finance', {})
  open('/messages')
  expect(await screen.findByText(m.error_not_found(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.queryByText(m.nav_messages())).toBeNull()
})

test('the reply link keeps an address with mailto syntax from adding fields', async () => {
  const odd = { ...full, email: 'a?cc=x@example.org' }
  serve('support', {
    'GET /contact-messages': { body: { items: [{ ...summary, email: odd.email }], total: 1, page: 1, pageSize: 20 } },
    [`GET /contact-messages/${PID}`]: { body: odd },
  })
  const user = open('/messages')
  await user.click((await screen.findAllByText('Asha Verma', {}, { timeout: 5000 }))[0])
  const reply = await screen.findByRole('link', { name: m.message_reply_email() })
  expect(reply.getAttribute('href')).toBe('mailto:a%3Fcc%3Dx%40example.org')
})
