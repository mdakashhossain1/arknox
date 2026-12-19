import type { Secret } from './types'

// 'none' is for a local test server such as Mailpit; the server refuses it anywhere else.
export const mailEncryptions = ['ssl', 'tls', 'none'] as const
export type MailEncryption = (typeof mailEncryptions)[number]

export type MailConnection = {
  pid: string
  name: string
  host: string
  port: number
  encryption: MailEncryption
  username: string
  password: Secret
  lastSend?: { at: string; ok: boolean }
}
export type MailConnectionInput = Omit<MailConnection, 'pid' | 'password' | 'lastSend'> & { pid?: string; password?: string }

export type MailSender = {
  pid: string
  fromName: string
  fromAddress: string
  replyTo: string
  connection: string
  isDefault: boolean
  on: boolean
}
export type MailSenderInput = Omit<MailSender, 'pid' | 'isDefault'> & { pid?: string }

export const mailPurposes = ['account', 'billing', 'hosting', 'sales', 'general', 'marketing'] as const
export type MailPurpose = (typeof mailPurposes)[number]
export type MailAssignments = Partial<Record<MailPurpose, string>>

export type MailSettings = { connections: MailConnection[]; senders: MailSender[]; purposes: MailAssignments }

export interface MailApi {
  mailSettings(): Promise<MailSettings>
  saveMailSender(input: MailSenderInput, code: string): Promise<void>
  setDefaultMailSender(pid: string, code: string): Promise<void>
  removeMailSender(pid: string, code: string): Promise<void>
  saveMailConnection(input: MailConnectionInput, code: string): Promise<void>
  removeMailConnection(pid: string, code: string): Promise<void>
  saveMailPurposes(assignments: MailAssignments, code: string): Promise<void>
  // Goes to the signed-in staff member's own address, which the server takes from the session.
  sendTestEmail(senderPid: string): Promise<void>
}
