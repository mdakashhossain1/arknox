import type { Period } from '../hosting/types'
import type { PaymentMethod } from '../projects/types'

export type EntryKind = 'deposit' | 'hosting' | 'project' | 'extra' | 'refund' | 'adjustment' | 'reversal'

export type Entry = {
  pid: string
  at: string
  kind: EntryKind
  amount: number
  currency: string
  /** The balance in this currency once this entry was written. */
  after: number
  method?: PaymentMethod
  subject?: string
  period?: Period
}

export type AutoPay = { hosting: boolean; projects: boolean }

export type Deposit = { pid: string; amount: number; currency: string; reference: string }

export type Money = { currency: string; amount: number }

/** One balance per currency. Entries are newest first. */
export type Wallet = {
  balances: Money[]
  localPerUsd?: number
  gateways: string[]
  international: boolean
  autoPay: AutoPay
  entries: Entry[]
  deposits: Deposit[]
}

export interface BalanceSource {
  wallet: (orgPid: string) => Promise<Wallet>
  setAutoPay: (orgPid: string, autoPay: AutoPay) => Promise<void>
  submitDeposit: (orgPid: string, deposit: { amount: number; reference: string }) => Promise<void>
}
