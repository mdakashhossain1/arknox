import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { ProjectSummary, SalesClient, Session, Staff } from '../data'
import type { ClientBalance } from '../data/balance'
import { m } from '../paraglide/messages'

const staff = (role: Staff['role']): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

const clientPid = '4d1c2b3a-0000-4000-8000-0000000000c1'
const projectPid = '4d1c2b3a-0000-4000-8000-0000000000a1'

const client: SalesClient = {
  pid: clientPid,
  legalName: 'Meera Traders',
  contactName: 'Meera Das',
  email: 'accounts@example.com',
  phone: '',
  country: 'IN',
  state: '16',
  taxId: '',
  address: '',
  account: false,
}

const projects: ProjectSummary[] = [
  { pid: projectPid, name: 'Shop website', currency: 'INR', status: 'ongoing', client: 'Meera Traders', total: 3_000_000, paid: 1_000_000, pending: 2_000_000, overdue: 0 },
]

const balance: ClientBalance = {
  balances: [{ currency: 'INR', amount: 250_000 }],
  autoPay: { hosting: false, projects: true },
  entries: [{ pid: 'e1', at: '2026-11-20T06:00:00Z', kind: 'extra', subject: 'Shop website', currency: 'INR', amount: 250_000, after: 250_000 }],
}

/** The staff API: routes match "METHOD /path" without the query; anything else is not_found. */
function serve(role: Staff['role'], routes: Record<string, unknown>) {
  const paths: string[] = []
  const session: Session = { step: 'ready', staff: staff(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '').split('?')[0]
    const key = `${init?.method ?? 'GET'} ${path}`
    paths.push(key)
    if (path === '/auth/session') return new Response(JSON.stringify(session))
    if (key in routes) return new Response(JSON.stringify(routes[key]))
    return new Response(JSON.stringify({ error: 'not_found' }), { status: 404 })
  })
  return paths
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

const routes = {
  [`GET /clients/${clientPid}`]: client,
  [`GET /clients/${clientPid}/projects`]: projects,
  [`GET /balances/${clientPid}`]: balance,
}

test("a client's projects tab lists its real projects", async () => {
  const paths = serve('finance', routes)
  open(`/clients/${clientPid}?tab=projects`)
  // The first render loads the lazy route chunks, which can take over a second on a busy machine.
  const link = await screen.findByRole('link', { name: 'Shop website' }, { timeout: 5000 })
  expect(link.getAttribute('href')).toBe(`/projects/${projectPid}`)
  expect(paths).toContain(`GET /clients/${clientPid}/projects`)
})

test('a client without an account still shows its balance tab', async () => {
  const paths = serve('owner', routes)
  const user = open(`/clients/${clientPid}`)
  await user.click(await screen.findByRole('tab', { name: m.balance_title() }, { timeout: 5000 }))
  const panel = within(await screen.findByRole('tabpanel'))
  expect(await panel.findByText(m.balance_history())).toBeTruthy()
  expect(panel.getAllByText('₹2,500.00').length).toBeGreaterThan(0)
  expect(paths).toContain(`GET /balances/${clientPid}`)
})

test('a client with no projects says so', async () => {
  serve('finance', { ...routes, [`GET /clients/${clientPid}/projects`]: [] })
  open(`/clients/${clientPid}?tab=projects`)
  expect(await screen.findByText(m.client_no_projects(), {}, { timeout: 5000 })).toBeTruthy()
})

const account = {
  pid: clientPid,
  name: 'Meera Traders',
  owner: { name: 'Meera Das', email: 'meera@example.com' },
  members: 1,
  activeKeys: 1,
  createdAt: '2026-11-01T00:00:00.000Z',
  status: 'active',
  people: [{ pid: 'u-1', name: 'Meera Das', email: 'meera@example.com', role: 'owner', verified: false }],
  keys: [{ pid: 'k-1', name: 'Live', prefix: 'ak_9fQ2xLm', createdAt: '2026-11-02T00:00:00.000Z' }],
}

test("support resends a member's verification from the client page, with a reason", async () => {
  const sent: unknown[] = []
  const paths = serve('support', {
    [`GET /clients/${clientPid}`]: { ...client, account: true, status: 'active' },
    [`GET /clients/${clientPid}/account`]: account,
    [`POST /clients/${clientPid}/members/u-1/verification`]: {},
  })
  const fetchStub = globalThis.fetch
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    if (init?.method === 'POST') sent.push(JSON.parse(String(init.body)))
    return fetchStub(url, init)
  })
  const user = open(`/clients/${clientPid}?tab=members`)
  const panel = within(await screen.findByRole('tabpanel', {}, { timeout: 5000 }))
  await user.click((await panel.findAllByRole('button', { name: /Meera Das/ }))[0]!)
  await user.click(await screen.findByRole('menuitem', { name: m.resend_verification() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.type(dialog.getByLabelText(m.reason_label()), 'Ticket 42')
  await user.click(dialog.getByRole('button', { name: m.resend_verification() }))
  await vi.waitFor(() => expect(paths).toContain(`POST /clients/${clientPid}/members/u-1/verification`))
  expect(sent).toEqual([{ reason: 'Ticket 42' }])
  // Support cannot suspend.
  expect(screen.queryByRole('button', { name: m.suspend_menu() })).toBeNull()
})

test('an action refused because the page is out of date keeps its dialog and message while the page reloads', async () => {
  let reads = 0
  const revoked = { ...account, keys: [{ ...account.keys[0]!, revokedAt: '2026-12-20T00:00:00.000Z' }] }
  serve('support', { [`GET /clients/${clientPid}`]: { ...client, account: true, status: 'active' } })
  const others = globalThis.fetch
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    if (url.endsWith('/revoke')) return new Response(JSON.stringify({ error: 'already_revoked' }), { status: 409 })
    if (url.endsWith(`/clients/${clientPid}/account`)) return new Response(JSON.stringify(++reads === 1 ? account : revoked))
    return others(url, init)
  })
  const user = open(`/clients/${clientPid}?tab=keys`)
  await user.click((await screen.findAllByRole('button', { name: new RegExp(m.revoke()) }))[0]!)
  const dialog = within(await screen.findByRole('dialog'))
  await user.type(dialog.getByLabelText(m.reason_label()), 'Posted publicly')
  await user.click(dialog.getByRole('button', { name: new RegExp(m.revoke()) }))
  await vi.waitFor(() => expect(reads).toBe(2))
  expect(await screen.findByText(m.error_already_revoked())).toBeTruthy()
  await new Promise((done) => setTimeout(done, 50))
  expect(screen.getByText(m.error_already_revoked())).toBeTruthy()
})

test('a client without a contact name, email or phone shows a dash for each', async () => {
  serve('finance', { ...routes, [`GET /clients/${clientPid}`]: { ...client, contactName: '', email: '' } })
  open(`/clients/${clientPid}`)
  for (const label of [m.client_contact_name(), m.email(), m.phone()]) {
    expect((await screen.findByText(label, { selector: 'dt' }, { timeout: 5000 })).nextElementSibling?.textContent).toBe('—')
  }
})
