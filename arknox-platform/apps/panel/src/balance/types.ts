import type { Period } from '../hosting/types'
import type { PaymentMethod } from '../projects/types'
import type { RangeParams } from '../range/describeRange'

export type EntryKind = 'deposit' | 'hosting' | 'project' | 'extra' | 'refund' | 'adjustment' | 'reversal' | 'gateway_refund' | 'dispute'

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
  /** The month (`2026-12`) of the monthly service bill the entry pays or reverses. */
  billPeriod?: string
  /** The store order the entry pays or reverses, such as `SO-00001`. */
  storeOrder?: string
  period?: Period
}

export type AutoPay = { hosting: boolean; projects: boolean }

/** Money to the balance by bank transfer: waiting for staff, or rejected lately with the reason staff gave. */
export type Deposit = {
  pid: string
  amount: number
  currency: string
  reference: string
  status: 'pending' | 'rejected'
  at: string
  reason?: string
}

export type Money = { currency: string; amount: number }

/** One currency over a range: `opening + moneyIn - out = closing`. */
/** What the server resolved a range to; `from` is null for All time. */
export type RangeBlock = { from: string | null; to: string; preset: string | null }

export type BalanceRange = { currency: string; opening: number; moneyIn: number; out: number; closing: number }

/** One balance per currency. Entries are newest first; they and `summary` follow the range, `balances` is the balance now. */
export type Wallet = {
  balances: Money[]
  range?: RangeBlock
  summary?: BalanceRange[]
  localPerUsd?: number
  gateways: string[]
  /** The currencies money can be added in through `gateways`. */
  gatewayCurrencies: string[]
  /** Each gateway that is on, in the order to offer them, with the currencies it takes. */
  gatewayOffers: { gateway: string; currencies: string[]; maxAmount: number }[]
  international: boolean
  autoPay: AutoPay
  entries: Entry[]
  deposits: Deposit[]
  /** Today in the company's billing time zone (YYYY-MM-DD); "due" and "overdue" go by it. */
  billingDay: string
}

/** An order opened at a gateway to add money; `paid` turns true once the gateway confirms it to the server. */
export type GatewayOrder = {
  pid: string
  gateway: string
  keyId: string
  order: string
  amount: number
  currency: string
  paid: boolean
  paidAt?: string
  /** Cashfree's checkout session; only on an unpaid order just opened. */
  session?: string
  /** `sandbox` or `production`, for a Cashfree order. */
  mode?: string
}

export type NewGatewayOrder = { gateway: string; amount: number; currency: string }

export interface BalanceSource {
  wallet: (orgPid: string, range?: RangeParams) => Promise<Wallet>
  /** Answers the wallet with the switches as saved. */
  setAutoPay: (orgPid: string, autoPay: AutoPay) => Promise<Wallet>
  /** `key` is the same for a repeat of one request, so it opens one order. */
  openGatewayOrder: (orgPid: string, order: NewGatewayOrder, key: string) => Promise<GatewayOrder>
  gatewayOrder: (orgPid: string, pid: string) => Promise<GatewayOrder>
  /** Reports a bank transfer that adds `amount` of `currency` to the balance, for staff to approve. */
  reportTransfer: (orgPid: string, transfer: NewDeposit, key: string) => Promise<void>
}

export type NewDeposit = { amount: number; currency: string; reference: string; file?: File }
