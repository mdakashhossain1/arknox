import type { GatewayOrder, NewGatewayOrder } from '../balance/types'
import type { Part } from './split'

export type ProjectStatus = 'ongoing' | 'on_hold' | 'completed'

export type PaymentMethod = string

export type Payment = {
  at: string
  method: PaymentMethod
  charged: { amount: number; currency: string }
  exchangeRate?: number
}

export type Transfer = { pid: string; amount: number; reference: string; parts: Part[] }

/** `covered` is the part paid so far, before tax, however it was paid. */
export type Instalment = {
  pid: string
  title: string
  amount: number
  dueOn?: string
  covered: number
  /** Kept from auto-pay after a payment was reversed, until it is paid or staff release it. */
  held: boolean
  /** Decided by the server: not fully paid and due before the company's billing day. */
  overdue: boolean
  paid?: Payment
  fromBalance?: { amount: number; charged: number }
}

export type AmountChange = { pid: string; at: string; delta: number; reason: string }

export type Project = {
  pid: string
  name: string
  status: ProjectStatus
  currency: string
  agreedAt: string
  initialAmount: number
  taxBasisPoints: number
  gateways: string[]
  international: boolean
  changes: AmountChange[]
  instalments: Instalment[]
  transfers: Transfer[]
}

export type ProjectNotification = {
  pid: string
  at: string
  read: boolean
  projectPid: string
  projectName: string
  currency: string
} & (
  | { kind: 'projectCreated'; amount: number }
  | { kind: 'amountChanged'; from: number; to: number }
  | { kind: 'paymentReceived'; amount: number; method: PaymentMethod }
  | { kind: 'paymentReversed'; amount: number }
  | { kind: 'paymentDue'; amount: number; dueOn: string }
)

export type BankAccount = { on: boolean } & Partial<
  Record<'holder' | 'bankName' | 'accountNumber' | 'ifsc' | 'upiId' | 'swift' | 'instructions', string>
>

export interface ProjectsSource {
  bankAccount: (orgPid: string) => Promise<BankAccount>
  projects: (orgPid: string) => Promise<Project[]>
  notifications: (orgPid: string) => Promise<ProjectNotification[]>
  markRead: (orgPid: string, pids: string[]) => Promise<void>
  /** `amount` includes tax; `instalment` is paid first. One `key` per request opens one order. */
  openGatewayOrder: (orgPid: string, projectPid: string, order: NewProjectGatewayOrder, key: string) => Promise<GatewayOrder>
}

export type NewProjectGatewayOrder = NewGatewayOrder & { instalment?: string }
