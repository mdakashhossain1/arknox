import { vi } from 'vitest'
import type { Wallet } from '../balance/types'
import type { Project, ProjectNotification } from '../projects/types'

// API responses for organization o1, in the shape the server sends them.

export const shop = '7c0f4a52-3c1e-4a8e-9a43-1f6f0f0a9b11'
export const booking = 'b3a1d9e4-58b2-4d0f-8c6a-2b7e4c9d5a22'
export const brand = 'e58c2b17-9f43-4c7a-a1d5-6d3b8e2f7c33'
export const landing = '2d9f6a83-1b7c-4e25-b0f4-9a5c3e1d8f44'

const terms = { taxBasisPoints: 1800, gateways: [], international: false, transfers: [] }

export const projects = (): Project[] => [
  {
    pid: shop,
    name: 'Shop website',
    status: 'ongoing',
    currency: 'INR',
    ...terms,
    agreedAt: '2026-11-12T06:30:00Z',
    initialAmount: 5_000_000,
    changes: [{ pid: 'a1f3c5d7-2b4e-4f60-8a1c-3e5d7f9b1c01', at: '2026-12-02T09:15:00Z', delta: 1_000_000, reason: 'Two more pages' }],
    instalments: [
      {
        pid: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b01',
        title: 'Down payment',
        amount: 2_000_000,
        dueOn: '2026-11-12',
        covered: 2_000_000,
        held: false,
        overdue: false,
        paid: { at: '2026-11-12', method: 'razorpay', charged: { amount: 2_360_000, currency: 'INR' } },
      },
      {
        pid: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b02',
        title: 'Design',
        amount: 1_000_000,
        dueOn: '2026-11-28',
        covered: 1_000_000,
        held: false,
        overdue: false,
        paid: { at: '2026-11-28', method: 'balance', charged: { amount: 1_180_000, currency: 'INR' } },
      },
      { pid: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b03', title: 'Development', amount: 2_000_000, dueOn: '2027-01-05', covered: 0, held: false, overdue: false },
    ],
  },
  {
    pid: booking,
    name: 'Booking app',
    status: 'ongoing',
    currency: 'INR',
    ...terms,
    agreedAt: '2026-10-03T05:00:00Z',
    initialAmount: 9_000_000,
    changes: [],
    instalments: [
      {
        pid: 'd5f9b3c7-8e2a-4ba4-86d1-9f3a5b7e0c01',
        title: 'Down payment',
        amount: 4_500_000,
        dueOn: '2026-10-03',
        covered: 4_500_000,
        held: false,
        overdue: false,
        paid: { at: '2026-10-03', method: 'bank_transfer', charged: { amount: 5_310_000, currency: 'INR' } },
      },
      {
        pid: 'd5f9b3c7-8e2a-4ba4-86d1-9f3a5b7e0c02',
        title: 'Test release',
        amount: 4_500_000,
        dueOn: '2026-12-05',
        covered: 4_500_000,
        held: false,
        overdue: false,
        paid: { at: '2026-12-05', method: 'balance', charged: { amount: 5_310_000, currency: 'INR' } },
      },
    ],
  },
  {
    pid: brand,
    name: 'Brand refresh',
    status: 'on_hold',
    currency: 'USD',
    ...terms,
    agreedAt: '2026-09-14T14:00:00Z',
    initialAmount: 240_000,
    changes: [],
    instalments: [
      {
        pid: 'e6a0c4d8-9f3b-4cb5-97e2-0a4b6c8f1d01',
        title: 'Down payment',
        amount: 120_000,
        dueOn: '2026-09-14',
        covered: 120_000,
        held: false,
        overdue: false,
        paid: { at: '2026-09-15', method: 'cashfree', charged: { amount: 130_272, currency: 'EUR' }, exchangeRate: 0.92 },
      },
      { pid: 'e6a0c4d8-9f3b-4cb5-97e2-0a4b6c8f1d02', title: 'Final files', amount: 120_000, dueOn: '2027-02-01', covered: 0, held: false, overdue: false },
    ],
  },
  {
    pid: landing,
    name: 'Landing page',
    status: 'completed',
    currency: 'INR',
    ...terms,
    agreedAt: '2026-07-01T06:00:00Z',
    initialAmount: 2_500_000,
    changes: [],
    instalments: [
      {
        pid: 'f7b1d5e9-0a4c-4dc6-a8f3-1b5c7d9a2e01',
        title: 'Full payment',
        amount: 2_500_000,
        dueOn: '2026-07-01',
        covered: 2_500_000,
        held: false,
        overdue: false,
        paid: { at: '2026-07-01', method: 'razorpay', charged: { amount: 2_950_000, currency: 'INR' } },
      },
    ],
  },
]

export const notifications = (): ProjectNotification[] => [
  {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c01',
    at: '2026-12-02T09:15:00Z',
    read: false,
    projectPid: shop,
    projectName: 'Shop website',
    currency: 'INR',
    kind: 'amountChanged',
    from: 5_000_000,
    to: 6_000_000,
  },
  {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c02',
    at: '2026-12-05T09:00:00Z',
    read: false,
    projectPid: booking,
    projectName: 'Booking app',
    currency: 'INR',
    kind: 'paymentReceived',
    amount: 5_310_000,
    method: 'balance',
  },
  {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c03',
    at: '2026-11-28T11:20:00Z',
    read: true,
    projectPid: shop,
    projectName: 'Shop website',
    currency: 'INR',
    kind: 'paymentReceived',
    amount: 1_180_000,
    method: 'bank_transfer',
  },
]

/** Newest first, each entry with the balance after it, as the server sends them. */
export const wallet = (): Wallet => ({
  balances: [{ currency: 'INR', amount: 1_112_273 }],
  autoPay: { hosting: false, projects: true },
  gateways: [],
  gatewayCurrencies: [],
  gatewayOffers: [],
  international: false,
  deposits: [],
  billingDay: '2026-12-13',
  entries: [
    { pid: '2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f05', at: '2026-12-10T09:00:00Z', kind: 'extra', amount: 102_273, after: 1_112_273, currency: 'INR', subject: 'Booking app', method: 'bank_transfer' },
    { pid: '2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f04', at: '2026-12-05T09:00:00Z', kind: 'project', amount: -5_310_000, after: 1_010_000, currency: 'INR', subject: 'Booking app: Test release', method: 'balance' },
    { pid: '2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f03', at: '2026-12-04T09:00:00Z', kind: 'deposit', amount: 6_000_000, after: 6_320_000, currency: 'INR' },
    { pid: '2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f02', at: '2026-11-28T11:20:00Z', kind: 'project', amount: -1_180_000, after: 320_000, currency: 'INR', subject: 'Shop website: Design', method: 'balance' },
    { pid: '2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f01', at: '2026-11-20T09:00:00Z', kind: 'deposit', amount: 1_500_000, after: 1_500_000, currency: 'INR' },
  ],
})

type Data = {
  projects: Project[]
  notifications: ProjectNotification[]
  wallet: Wallet
  /** Fixed answers by `METHOD /path`, such as a refusal. */
  answers?: Record<string, { status: number; body: unknown }>
}

export type Call = { method: string; path: string; body?: unknown; headers?: Record<string, string> }

/**
 * Serves the session, the organization and its billing data from memory. Reading
 * notifications and switching auto-pay change that memory, as the server would.
 */
export function serve(role = 'owner', data: Partial<Data> = {}) {
  const state: Data = { projects: projects(), notifications: notifications(), wallet: wallet(), ...data }
  const calls: Call[] = []
  const reply = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status })

  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const method = init?.method ?? 'GET'
    const path = url.replace(/^\/api\/v1/, '')
    const form = init?.body instanceof FormData ? init.body : undefined
    const body = form ? Object.fromEntries(form) : init?.body ? JSON.parse(String(init.body)) : undefined
    calls.push({ method, path, body, headers: init?.headers as Record<string, string> | undefined })
    const bare = path.split('?')[0]
    const answer = state.answers?.[`${method} ${path}`] ?? state.answers?.[`${method} ${bare}`]
    if (answer) return reply(answer.body, answer.status)
    if (path === '/auth/current') return reply({ pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true, language: 'en' })
    if (path === '/organizations') return reply([{ pid: 'o1', name: 'Asha Studio', role }])
    if (path === '/organizations/o1/projects') return reply(state.projects)
    if (path === '/organizations/o1/notifications') return reply(state.notifications)
    if (bare === '/organizations/o1/balance') return reply(state.wallet)
    if (path === '/organizations/o1/notifications/read' && method === 'POST') {
      const pids = (body as { pids: string[] }).pids
      state.notifications = state.notifications.map((item) => (pids.includes(item.pid) ? { ...item, read: true } : item))
      return reply({})
    }
    if (path === '/organizations/o1/balance/auto-pay' && method === 'PUT') {
      state.wallet = { ...state.wallet, autoPay: body as Wallet['autoPay'] }
      return reply(state.wallet)
    }
    return reply([])
  })
  return { state, calls }
}
