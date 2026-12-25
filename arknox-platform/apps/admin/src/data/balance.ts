import type { Period } from './hosting'
import type { Client, RangeBlock, RangeParams } from './types'

export type BalanceKind = 'deposit' | 'extra' | 'hosting' | 'project' | 'refund' | 'adjustment' | 'reversal' | 'gateway_refund' | 'dispute'
export type Money = { currency: string; amount: number }
export type AutoPay = { hosting: boolean; projects: boolean }

export type BalanceEntry = Money & {
  pid: string
  at: string
  kind: BalanceKind
  subject?: string
  period?: Period
  /** The store order of the project the entry pays (`SO-00001`). */
  storeOrder?: string
  /** The month (`2026-12`) when the entry pays or reverses a monthly service bill; `subject` ends with it. */
  billPeriod?: string
  reason?: string
  by?: string
}
export type BalanceLine = BalanceEntry & { after: number }
/** One currency over a range: `opening + moneyIn - out = closing`, all in minor units. */
export type BalanceRange = { currency: string; opening: number; moneyIn: number; out: number; closing: number }
/** `balances` is the balance now; `summary` and `entries` follow the range. */
export type ClientBalance = { client?: Client; balances: Money[]; range?: RangeBlock; summary?: BalanceRange[]; autoPay: AutoPay; entries: BalanceLine[] }
export type BalanceSummary = { client: Client; balances: Money[]; lastAt: string }

export type BalanceDeposit = Money & {
  pid: string
  client: Client
  reference: string
  duplicate?: boolean
  file?: { name: string; contentType: string }
  submittedAt: string
  status: 'pending' | 'approved' | 'rejected'
  received?: number
  reason?: string
  decidedBy?: string
  decidedAt?: string
}

export type BalanceChange = Money & { kind: 'refund' | 'adjustment'; reason: string; code: string }

// Every billing client is a client with its own page, where the balance is a tab.
export const balanceHref = (client: Client) => `/clients/${client.pid}?tab=balance`

export interface BalanceApi {
  balances(): Promise<BalanceSummary[]>
  clientBalance(clientPid: string, range?: RangeParams): Promise<ClientBalance>
  balanceDeposits(): Promise<BalanceDeposit[]>
  decideDeposit(pid: string, decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string): Promise<void>
  changeBalance(clientPid: string, change: BalanceChange, key: string): Promise<void>
}
