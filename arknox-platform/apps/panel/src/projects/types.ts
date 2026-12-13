import type { Part } from './split'

export type ProjectStatus = 'ongoing' | 'onHold' | 'completed'

export type PaymentMethod = string

export type Payment = {
  at: string
  method: PaymentMethod
  charged: { amount: number; currency: string }
  exchangeRate?: number
}

export type TransferRequest = { amount: number; reference: string; instalmentPid?: string }

export type Transfer = { pid: string; amount: number; reference: string; parts: Part[] }

export type Instalment = {
  pid: string
  title: string
  amount: number
  dueOn: string
  paid?: Payment
  fromBalance?: { amount: number; charged: number }
}

export type AmountChange = { pid: string; at: string; delta: number; reason: string; by: string }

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
  | { kind: 'amountChanged'; from: number; to: number }
  | { kind: 'paymentReceived'; amount: number; method: PaymentMethod }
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
  submitTransfer: (orgPid: string, projectPid: string, request: TransferRequest) => Promise<void>
}
