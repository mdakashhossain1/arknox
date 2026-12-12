import { splitPayment } from './split'
import { totals } from './totals'
import type { Project, ProjectNotification, ProjectsSource } from './types'

const shop = '7c0f4a52-3c1e-4a8e-9a43-1f6f0f0a9b11'
const booking = 'b3a1d9e4-58b2-4d0f-8c6a-2b7e4c9d5a22'
const brand = 'e58c2b17-9f43-4c7a-a1d5-6d3b8e2f7c33'
const landing = '2d9f6a83-1b7c-4e25-b0f4-9a5c3e1d8f44'

const terms = {
  taxBasisPoints: 1800,
  gateways: ['razorpay', 'cashfree'],
  international: false,
  transfers: [],
}

let projects: Project[] = [
  {
    pid: shop,
    name: 'Shop website',
    status: 'ongoing',
    currency: 'INR',
    ...terms,
    agreedAt: '2026-11-12T06:30:00Z',
    initialAmount: 5_000_000,
    changes: [
      {
        pid: 'a1f3c5d7-2b4e-4f60-8a1c-3e5d7f9b1c01',
        at: '2026-12-02T09:15:00Z',
        delta: 1_000_000,
        reason: 'Two more pages',
        by: 'Riya',
      },
    ],
    instalments: [
      {
        pid: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b01',
        title: 'Advance',
        amount: 2_000_000,
        dueOn: '2026-11-12',
        paid: { at: '2026-11-12T07:00:00Z', method: 'razorpay', charged: { amount: 2_360_000, currency: 'INR' } },
      },
      {
        pid: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b02',
        title: 'Design',
        amount: 1_000_000,
        dueOn: '2026-11-28',
        paid: { at: '2026-11-28T11:20:00Z', method: 'bankTransfer', charged: { amount: 1_180_000, currency: 'INR' } },
      },
      { pid: 'c4e8a2b6-7d1f-4a93-b5c0-8e2f4a6d9b03', title: 'Development', amount: 2_000_000, dueOn: '2027-01-05' },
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
        title: 'Advance',
        amount: 4_500_000,
        dueOn: '2026-10-03',
        paid: { at: '2026-10-03T05:30:00Z', method: 'bankTransfer', charged: { amount: 5_310_000, currency: 'INR' } },
      },
      { pid: 'd5f9b3c7-8e2a-4ba4-86d1-9f3a5b7e0c02', title: 'Test release', amount: 4_500_000, dueOn: '2026-12-05' },
    ],
  },
  {
    pid: brand,
    name: 'Brand refresh',
    status: 'onHold',
    currency: 'USD',
    ...terms,
    international: true,
    agreedAt: '2026-09-14T14:00:00Z',
    initialAmount: 240_000,
    changes: [],
    instalments: [
      {
        pid: 'e6a0c4d8-9f3b-4cb5-97e2-0a4b6c8f1d01',
        title: 'Advance',
        amount: 120_000,
        dueOn: '2026-09-14',
        paid: {
          at: '2026-09-15T10:00:00Z',
          method: 'cashfree',
          charged: { amount: 130_272, currency: 'EUR' },
          exchangeRate: 0.92,
        },
      },
      { pid: 'e6a0c4d8-9f3b-4cb5-97e2-0a4b6c8f1d02', title: 'Final files', amount: 120_000, dueOn: '2027-02-01' },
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
        paid: { at: '2026-07-01T08:00:00Z', method: 'razorpay', charged: { amount: 2_950_000, currency: 'INR' } },
      },
    ],
  },
]

const about = (projectPid: string) => {
  const { name, currency } = projects.find((project) => project.pid === projectPid)!
  return { projectPid, projectName: name, currency }
}

let notifications: ProjectNotification[] = [
  {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c01',
    at: '2026-12-02T09:15:00Z',
    read: false,
    ...about(shop),
    kind: 'amountChanged',
    from: 5_000_000,
    to: 6_000_000,
  },
  {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c02',
    at: '2026-11-29T04:00:00Z',
    read: false,
    ...about(booking),
    kind: 'paymentDue',
    amount: 4_500_000,
    dueOn: '2026-12-05',
  },
  {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c03',
    at: '2026-11-28T11:20:00Z',
    read: true,
    ...about(shop),
    kind: 'paymentReceived',
    amount: 1_000_000,
    method: 'bankTransfer',
  },
]

export const projectsSource: ProjectsSource = {
  projects: async () => projects,
  notifications: async () => notifications,
  markRead: async (_orgPid, pids) => {
    notifications = notifications.map((item) => (pids.includes(item.pid) ? { ...item, read: true } : item))
  },
  submitTransfer: async (_orgPid, projectPid, { amount, reference, instalmentPid }) => {
    projects = projects.map((project) => {
      if (project.pid !== projectPid) return project
      const dues = totals(project).dues.filter((due) => !instalmentPid || due.pid === instalmentPid)
      const transfer = { pid: crypto.randomUUID(), amount, reference, parts: splitPayment(dues, amount) }
      return { ...project, transfers: [...project.transfers, transfer] }
    })
  },
}
