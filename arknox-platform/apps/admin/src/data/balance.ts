import type { Period } from './hosting'
import type { Client } from './types'

export type BalanceKind = 'deposit' | 'extra' | 'hosting' | 'project' | 'refund' | 'adjustment' | 'reversal'
export type Money = { currency: string; amount: number }
export type AutoPay = { hosting: boolean; projects: boolean }

export type BalanceEntry = Money & {
  pid: string
  at: string
  kind: BalanceKind
  subject?: string
  period?: Period
  reason?: string
  by?: string
}
export type BalanceLine = BalanceEntry & { after: number }
export type ClientBalance = { client?: Client; balances: Money[]; autoPay: AutoPay; entries: BalanceLine[] }
export type BalanceSummary = { client: Client; balances: Money[]; lastAt: string }

export type BalanceDeposit = Money & {
  pid: string
  client: Client
  reference: string
  submittedAt: string
  status: 'pending' | 'approved' | 'rejected'
  received?: number
  reason?: string
  decidedBy?: string
  decidedAt?: string
}

export type BalanceChange = Money & { kind: 'refund' | 'adjustment'; reason: string; code: string }

// Clients are still sample data, so every real balance opens on its own page.
export const balanceHref = (client: Client) => `/billing/balances/${client.pid}`

export interface BalanceApi {
  balances(): Promise<BalanceSummary[]>
  clientBalance(clientPid: string): Promise<ClientBalance>
  balanceDeposits(): Promise<BalanceDeposit[]>
  decideDeposit(pid: string, decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string): Promise<void>
  changeBalance(clientPid: string, change: BalanceChange, key: string): Promise<void>
}
