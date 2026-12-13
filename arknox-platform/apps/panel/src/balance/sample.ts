import { payOverdue } from './payOverdue'
import type { BalanceSource, Entry, Wallet } from './types'

const entry = (pid: string, values: Omit<Entry, 'pid' | 'currency'>): Entry => ({ pid, currency: 'INR', ...values })

let wallet: Wallet = {
  currency: 'INR',
  localPerUsd: 95,
  gateways: ['razorpay', 'cashfree'],
  international: false,
  autoPay: { hosting: false, projects: true },
  deposits: [],
  entries: [
    entry('2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f01', {
      at: '2026-11-20T09:00:00Z',
      kind: 'deposit',
      amount: 1_500_000,
      method: 'bankTransfer',
    }),
    entry('2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f02', {
      at: '2026-11-28T11:20:00Z',
      kind: 'instalment',
      amount: -1_180_000,
      subject: 'Shop website: Design',
    }),
    entry('2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f03', {
      at: '2026-12-01T09:00:00Z',
      kind: 'hosting',
      amount: -320_000,
      subject: 'shop.example.com',
      period: { year: 2026, month: 11 },
    }),
    entry('2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f05', {
      at: '2026-12-04T09:00:00Z',
      kind: 'deposit',
      amount: 6_000_000,
      method: 'razorpay',
    }),
    entry('2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f06', {
      at: '2026-12-05T09:00:00Z',
      kind: 'instalment',
      amount: -5_310_000,
      subject: 'Booking app: Test release',
    }),
    entry('2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f04', {
      at: '2026-12-10T09:00:00Z',
      kind: 'extra',
      amount: 102_273,
      subject: 'blog.example.com',
      period: { year: 2026, month: 11 },
    }),
  ],
}

export const balanceSource: BalanceSource = {
  wallet: async () => wallet,
  setAutoPay: async (orgPid, autoPay) => {
    const turnedOn = (['hosting', 'projects'] as const).filter((kind) => autoPay[kind] && !wallet.autoPay[kind])
    wallet = { ...wallet, autoPay }
    for (const kind of turnedOn) {
      const entries = await payOverdue(orgPid, wallet, kind)
      wallet = { ...wallet, entries: [...wallet.entries, ...entries] }
    }
  },
  submitDeposit: async (_orgPid, deposit) => {
    const pending = { pid: crypto.randomUUID(), currency: wallet.currency, ...deposit }
    wallet = { ...wallet, deposits: [...wallet.deposits, pending] }
  },
}
