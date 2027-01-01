import { gateways, type GatewayId } from '../gateways'

import type { BalanceApi, BalanceLine, Money } from './balance'
import type { MailApi, MailSettings } from './mail'
import type { SalesApi } from './sales'

export type { GatewayId }

export const staffRoles = ['owner', 'support', 'finance'] as const
export type StaffRole = (typeof staffRoles)[number]

export type Staff = {
  pid: string
  name: string
  email: string
  role: StaffRole
  status: 'active' | 'invited' | 'disabled'
  twoFactor: boolean
  lastSignInAt?: string
  invitedAt: string
}

export const auditActions = [
  'store_order_placed',
  'member_invited',
  'invitation_cancelled',
  'member_joined',
  'member_role_changed',
  'member_owner_made',
  'member_removed',
  'member_left',
  'store_catalog_changed',
  'store_product_created',
  'store_product_updated',
  'store_product_status_changed',
  'store_order_status_changed',
  'store_file_downloaded',
  'service_created',
  'service_updated',
  'service_status_changed',
  'service_deleted',
  'service_billed',
  'hosting_site_assigned',
  'hosting_site_updated',
  'hosting_site_secret_replaced',
  'hosting_site_removed',
  'hosting_billed',
  'kyc_check_run',
  'kyc_evidence_viewed',
  'kyc_settings_changed',
  'sign_in',
  'sign_in_failed',
  'password_reset',
  'password_changed',
  'organization_renamed',
  'key_created',
  'key_revoked',
  'organization_suspended',
  'organization_unsuspended',
  'verification_resent',
  'password_reset_sent',
  'staff_invited',
  'staff_role_changed',
  'staff_two_factor_reset',
  'staff_disabled',
  'staff_enabled',
  'invite_resent',
  'invite_cancelled',
  'settings_updated',
  'test_email_sent',
  'profile_updated',
  'authenticator_changed',
  'backup_codes_replaced',
  'invite_accepted',
  'two_factor_enrolled',
  'backup_code_used',
  'account_locked',
  'lockouts_repeated',
  'sms_daily_limit',
  'code_failed',
  'project_created',
  'project_updated',
  'project_status_changed',
  'amount_changed',
  'instalments_changed',
  'payment_recorded',
  'message_resent',
  'reminder_sent',
  'transfer_approved',
  'transfer_rejected',
  'site_added',
  'site_updated',
  'mark_paid_retried',
  'job_retried',
  'balance_refunded',
  'balance_adjusted',
  'client_saved',
  'lead_created',
  'lead_updated',
  'lead_file_changed',
  'contact_message_handled',
  'quotation_issued',
  'quotation_withdrawn',
  'quotation_accepted',
  'quotation_sent',
  'quotation_link_changed',
  'auto_pay_changed',
  'transfer_reported',
  'balance_deducted',
  'balance_deposited',
  'gateway_payment_uncredited',
  'gateway_payment_credited',
  'gateway_payment_refunded',
  'gateway_payment_reversed',
  'gateway_reversal_taken_back',
  'gateway_reversal_closed',
  'gateway_project_unpaid',
  'payment_reversed',
  'exchange_rate_held',
  'exchange_rate_confirmed',
  'exchange_rate_rejected',
  'account_deleted',
  'organization_deleted',
  'google_linked',
  'oauth_signed_in',
  'oauth_linked',
  'oauth_registered',
  'oauth_unlinked',
  'phone_verified',
  'content_published',
  'content_unpublished',
  'content_deleted',
  'mcp_call',
  'mcp_token_created',
  'mcp_token_revoked',
  'activity_archive_created',
  'activity_archive_failed',
  'activity_archive_downloaded',
  'activity_delete_started',
  'activity_delete_completed',
  'activity_delete_failed',
  'activity_retention_changed',
] as const
export type AuditAction = (typeof auditActions)[number]

export type AuditEvent = {
  pid: string
  at: string
  actor: { pid: string; name: string; kind: 'staff' | 'customer' }
  action: AuditAction
  organization?: { pid: string; name: string }
  target?: string
  ip?: string
  reason?: string
  amount?: Money
  claimed?: Money
}

export type OrganizationStatus = 'active' | 'suspended'
export const attentionFilters = ['failed_sign_ins', 'unverified'] as const
export type AttentionFilter = (typeof attentionFilters)[number]

export type OrganizationSummary = {
  pid: string
  name: string
  owner: { name: string; email: string }
  members: number
  activeKeys: number
  createdAt: string
  status: OrganizationStatus
  match?: { kind: 'email' | 'prefix'; value: string }
}

export type Member = {
  pid: string
  name: string
  email: string
  role: 'owner' | 'admin' | 'member'
  verified: boolean
  lastSignInAt?: string
}

export type ApiKey = {
  pid: string
  name: string
  prefix: string
  createdAt: string
  lastUsedAt?: string
  revokedAt?: string
}

export type OrganizationDetail = OrganizationSummary & {
  suspension?: { reason: string; by: string; at: string }
  people: Member[]
  keys: ApiKey[]
}

export type SortKey = 'name' | 'members' | 'activeKeys' | 'createdAt'

export type OrganizationQuery = {
  search: string
  status?: OrganizationStatus
  attention?: AttentionFilter
  sort: SortKey
  descending: boolean
  page: number
  pageSize: number
}

export type Page<T> = { items: T[]; total: number; totalUnfiltered: number }

export type RangeBucket = 'day' | 'week' | 'month'

/** What the server resolved a range to; `from` is null for All time. */
export type RangeBlock = { from: string | null; to: string; zone: string; preset: string | null; dateField: string; bucket?: RangeBucket }

/** `range` is a preset, or `from` and `to` are the two days of a custom range. */
export type RangeParams = Partial<Record<'range' | 'from' | 'to', string>>

export type Overview = {
  totals: { users: number; organizations: number; activeKeys: number }
  lastDay: { signUps: number; keysCreated: number; keysRevoked: number }
  range: RangeBlock
  rangeTotals: { signUps: number; keysCreated: number; keysRevoked: number }
  /** One point per bucket of the range; `date` is the bucket's first day. */
  signUps: { date: string; count: number }[]
  /** `uncredited` and `reversals` are missing for staff who may not see billing. */
  attention: { failedSignIns: number; unverified: number; suspended: number; uncredited?: number; reversals?: number }
  recent: AuditEvent[]
}

/** Money in integer minor units. One series per currency: never added across currencies. */
export type Revenue = {
  range: RangeBlock
  /** Only currencies with a payment in the range. */
  currencies: { currency: string; buckets: { start: string; net: number }[]; total: number }[]
  due: { currency: string; due: number; overdue: number }[]
}

export type AuditQuery = {
  actor?: string
  action?: AuditAction
  organization?: string
  range?: string
  from?: string
  to?: string
  cursor?: string
}

export type AuditPage = { items: AuditEvent[]; next?: string }

export type Session = { step: 'anonymous' | 'code' | 'setup' } | { step: 'ready'; staff: Staff; expiresAt: number }

export const errorCodes = [
  'invalid_slug',
  'slug_taken',
  'invalid_summary',
  'invalid_description',
  'no_files',
  'mixed_currency',
  'already_owned',
  'order_open',
  'order_closed',
  'not_paid',
  'download_expired',
  'download_limit',
  'organization_suspended',
  'invalid_date',
  'service_ended',
  'invalid_monitor_url',
  'invalid_monitor_secret',
  'monitor_blocked',
  'monitor_unreachable',
  'monitor_timeout',
  'monitor_status',
  'monitor_too_large',
  'monitor_malformed',
  'monitor_rejected',
  'kyc_unavailable',
  'kyc_daily_cap',
  'kyc_rate_limited',
  'kyc_invalid_key',
  'kyc_key_required',
  'kyc_key_rejected',
  'kyc_provider_balance',
  'kyc_provider_duplicate',
  'kyc_session_not_found',
  'kyc_provider_unavailable',
  'kyc_provider_unreachable',
  'kyc_provider_timeout',
  'kyc_provider_too_large',
  'kyc_provider_malformed',
  'kyc_provider_rejected',
  'secret_required',
  'site_exists',
  'site_billed',
  'service_billed',
  'invalid_credentials',
  'bot_check_failed',
  'too_many_attempts',
  'invalid_code',
  'invite_expired',
  'already_invited',
  'email_failed',
  'weak_password',
  'invalid_name',
  'invalid_request',
  'slug_taken',
  'invalid_slug',
  'image_required',
  'group_not_empty',
  'last_owner',
  'not_yourself',
  'already_revoked',
  'too_many_tokens',
  'wrong_password',
  'same_password',
  'send_failed',
  'sender_in_use',
  'connection_in_use',
  'sender_must_stay_on',
  'marketing_not_separate',
  'password_required',
  'already_removed',
  'already_paid',
  'below_paid',
  'below_scheduled',
  'over_pending',
  'over_unscheduled',
  'invalid_amount',
  'invalid_month',
  'invalid_range',
  'not_pending',
  'not_payable',
  'rate_unavailable',
  'token_required',
  'transfer_pending',
  'reference_required',
  'insufficient_balance',
  'owner_only',
  'keys_missing',
  'not_found',
  'network',
  'stale',
  'email_in_use',
  'build_failed',
  'no_sender',
  'already_accepted',
  'proof_required',
  'over_schedule',
  'client_exists',
  'email_unverified',
  'invalid_tax_id',
  'address_too_long',
  'invalid_email',
  'invalid_currency',
  'file_type',
  'file_too_large',
  'file_limit',
  'lost_reason_required',
  'locked',
  'reference_used',
  'idempotency_mismatch',
  'already_reversed',
  'already_decided',
  'changed',
  'not_failed',
  'payment_refunded',
  'payment_disputed',
  'nothing_to_take',
  'partly_refunded',
  'invalid_refund',
  'incomplete',
  'unsupported_characters',
  'not_available',
  'no_recipient',
  'version_changed',
  'store_order_bill',
  'service_project',
  'activity_unavailable',
  'month_busy',
  'too_recent',
  'nothing_to_delete',
  'nothing_to_archive',
  'archive_not_ready',
  'archive_unreadable',
] as const
export type ErrorCode = (typeof errorCodes)[number]

export class ApiError extends Error {
  code: ErrorCode
  detail?: string
  /** With `incomplete`: the keys of what a quotation still lacks, see `missingLabel`. */
  missing?: string[]
  constructor(code: ErrorCode, detail?: string, missing?: string[]) {
    super(code)
    this.code = code
    this.detail = detail
    this.missing = missing
  }
}

export type Secret = { set: boolean; updatedAt?: string }

export const socialPlatforms = ['facebook', 'instagram', 'x', 'linkedin', 'youtube', 'github', 'whatsapp'] as const
export type SocialPlatform = (typeof socialPlatforms)[number]
export type SocialLink = { pid: string; platform: SocialPlatform; url: string; active: boolean }

export const textLanguages = ['en', 'hi', 'ar'] as const
export type TextLanguage = (typeof textLanguages)[number]
export type MaintenanceText = { title: string; message: string }
/** English is required; Hindi and Arabic fall back to it when left out. */
export type Maintenance = { on: boolean; texts: Partial<Record<TextLanguage, MaintenanceText>> }
export type SignInProviderId = 'google' | 'github' | 'claude' | 'chatgpt'
/** `configured`: on with an id and, where one is needed, a readable secret, so clients see the button. */
export type SignInProvider = { on: boolean; clientId: string; clientSecret: Secret; configured: boolean; redirectUri: string }
/** `configured`: required with both keys readable, so the sign-in forms ask for a check now. */
export type BotCheck = { required: boolean; staffRequired: boolean; siteKey: string; secretKey: Secret; configured: boolean }

export type Settings = {
  maintenance: Maintenance
  links: SocialLink[]
  mail: MailSettings
  google: SignInProvider
  github: SignInProvider
  claude: SignInProvider
  chatgpt: SignInProvider
  botCheck: BotCheck
  taxRate: number
  billing: { fiscalYearStartMonth: number; timeZone: string }
}

export type Account = { backupCodesLeft: number; passwordChangedAt: string; authenticatorSince: string }

export const projectStatuses = ['ongoing', 'on_hold', 'completed'] as const
export type ProjectStatus = (typeof projectStatuses)[number]
export const paymentMethods = [...gateways.map((gateway) => gateway.id), 'bank_transfer', 'upi', 'card', 'cash', 'cheque', 'other', 'balance'] as const
export type PaymentMethod = (typeof paymentMethods)[number]
export const recordableMethods = paymentMethods.filter((method) => method !== 'balance')

export type Client = { pid: string; name: string; email: string; customer: boolean }
/** `held`: kept from auto-pay after a reversal, until it is paid or staff release it. */
export type Instalment = {
  pid: string
  title: string
  /** For a monthly service bill, its month (`2026-12`); show the title with `billTitle`. */
  period?: string
  amount: number
  due?: string
  held?: boolean
  /** Decided by the server: something is still owed and the due day is before its billing day. */
  overdue: boolean
}
export type Payment = {
  pid: string
  number: string
  /** The receipt number, such as RCT-00042, with a PDF to download; a reversal has none. */
  receipt?: string
  date: string
  amount: number
  tax: number
  taxRate: number
  method: PaymentMethod
  reference?: string
  by: string
  charged?: { amount: number; currency: string; rate: number }
  extra?: Money
  /** On a reversal: the pid of the payment it undoes. Its amounts are negative. */
  reverses?: string
  /** On a reversed payment: the pid of its reversal. */
  reversedBy?: string
  reason?: string
}
export type Application = { paymentPid: string; instalmentPid: string; amount: number }
/** `billPeriod`: the month (`2027-01`) when the server made the change for a monthly bill; shown in place of `reason`. */
export type AmountChange = { pid: string; at: string; by: string; delta: number; reason: string; billPeriod?: string }
export type ProjectMessage = {
  pid: string
  at: string
  channel: 'email' | 'notification'
  kind: 'project_created' | 'payment_received' | 'payment_reversed' | 'amount_changed' | 'reminder' | 'transfer_rejected' | 'payment_due' | 'service_bill'
  to: string
  /** By mail: `delivered`, `failed` or `sending`; `not_sent` when only the panel notice was written. */
  status: 'delivered' | 'failed' | 'sending' | 'not_sent'
}
export type Project = {
  pid: string
  name: string
  /** The store order this bill belongs to (`SO-00001`): show the name with `projectName`; amount and instalments are fixed. */
  storeOrder?: string
  /** The company's billing day today, as the server counts it. */
  billingDay: string
  client: Client
  currency: string
  status: ProjectStatus
  description: string
  createdAt: string
  createdBy: string
  agreedAmount: number
  /** Still to be paid before tax: nothing for a closed store order. Sample projects leave it out. */
  pending?: number
  taxRate: number
  changes: AmountChange[]
  instalments: Instalment[]
  payments: Payment[]
  applications: Application[]
  messages: ProjectMessage[]
  quotation?: { pid: string; number: string }
}
export type ProjectSummary = Pick<Project, 'pid' | 'name' | 'storeOrder' | 'currency' | 'status'> & {
  client: string
  total: number
  paid: number
  pending: number
  overdue: number
  nextDue?: string
}
export type ProjectSortKey = 'name' | 'client' | 'total' | 'paid' | 'pending' | 'nextDue'
export type ProjectQuery = {
  status: ProjectStatus
  search: string
  sort: ProjectSortKey
  descending: boolean
  page: number
  pageSize: number
}
export type ProjectPage = { items: ProjectSummary[]; total: number; counts: Record<ProjectStatus, number> }
export type PaymentInput = {
  amount: number
  date: string
  method: PaymentMethod
  reference?: string
  instalmentPid?: string
  title?: string
  charged?: { amount: number; currency: string }
  /** Authenticator code, needed when the payment adds extra money to the client's balance. */
  code?: string
}
export type InstalmentInput = { pid?: string; title: string; amount: number; due?: string }
export type NewProjectInput = {
  client: { pid: string } | { name: string; email: string }
  name: string
  currency: string
  amount: number
  advance?: { amount: number; method: PaymentMethod; title: string; reference?: string }
  instalments?: Omit<InstalmentInput, 'pid'>[]
  taxRate?: number
  quotation?: { pid: string; number: string }
}

type ProjectRef = { projectPid: string; project: string; storeOrder?: string; client: string; currency: string }
export type DueItem = ProjectRef & { instalmentPid: string; title: string; period?: string; due: string; remaining: number; overdue: boolean }
/** The screenshot or PDF a client sent with a transfer. */
export type TransferFile = { name: string; contentType: string }
/** `amount` is before tax; `amount + tax` was claimed. `duplicate`: another transfer or payment has the reference. */
export type Transfer = ProjectRef & {
  pid: string
  instalmentPid?: string
  instalment?: string
  instalmentPeriod?: string
  duplicate?: boolean
  file?: TransferFile
  amount: number
  tax: number
  reference: string
  submittedAt: string
  status: 'pending' | 'approved' | 'rejected'
  received?: number
  decidedBy?: string
  decidedAt?: string
  reason?: string
}
export type HistoryItem = ProjectRef & { payment: Payment }
export const bankAccountFields = ['holder', 'bankName', 'accountNumber', 'ifsc', 'upiId', 'swift'] as const
export type BankAccountField = (typeof bankAccountFields)[number]
export type BankTransfer = { on: boolean; instructions: string } & Record<BankAccountField, string>
export type BillingOverview = { range?: RangeBlock; due: DueItem[]; transfers: Transfer[]; history: HistoryItem[]; bankTransfer: BankTransfer }

/** Settings › Payments: what the API host has set for Razorpay, read only. No secret is ever sent; the key id comes
 * as its last four characters. `maxAmount` is in minor units of any currency. */
export type RazorpayStatus = {
  on: boolean
  mode?: 'test' | 'live'
  liveAllowed: boolean
  keyIdEnd?: string
  webhookSecretSet: boolean
  webhookUrl?: string
  webhookPath: string
  events: string[]
  currencies: string[]
  maxAmount?: number
  lastCredited?: string
  /** Payments taken that no balance shows and staff have not decided. */
  uncredited: number
  projectUnpaid30d: number
}
/** What the API host has set for Cashfree, read only. `mode` is Cashfree's own environment name; the app id comes as its
 * last four characters and the secret key (which also signs the webhook) only as set or not. */
export type CashfreeStatus = {
  on: boolean
  mode?: 'sandbox' | 'production'
  liveAllowed: boolean
  appIdEnd?: string
  secretKeySet: boolean
  webhookUrl?: string
  webhookPath: string
  events: string[]
  currencies: string[]
  maxAmount?: number
  lastCredited?: string
}
export type PaymentSettings = { cashfree: CashfreeStatus; razorpay: RazorpayStatus }

export const jobStatuses = ['failed', 'queued', 'running', 'done'] as const
export type JobStatus = (typeof jobStatuses)[number]
export const scheduleNames = ['daily', 'monthly', 'sweep'] as const
export type ScheduleName = (typeof scheduleNames)[number]
export type ScheduleRun = { name: ScheduleName; startedAt: string; finishedAt?: string; outcome?: 'ok' | 'failed'; jobsStarted: number }
export type ActivityHealth = { writeFailures: number; lastFailureAt?: string; failedMonths: number }
export type JobsSummary = { counts: Record<JobStatus, number>; runs: ScheduleRun[]; noDailyRun26h: boolean; kinds: string[]; activity?: ActivityHealth }
/** A background job. Its arguments never reach the admin; `lastError` is cut to 300 characters. */
export type Job = {
  pid: string
  kind: string
  status: JobStatus
  attempts: number
  createdAt: string
  startedAt?: string
  finishedAt?: string
  lastError?: string
}
export type JobQuery = { status?: JobStatus; kind?: string; page: number }
export type JobPage = { items: Job[]; total: number; page: number; pageSize: number }

/** The API's `RETRY_LIMIT`. */
export const retryLimit = 100

/** Owner only: Settings › Payments and Operations. */
export interface OpsApi {
  paymentSettings(): Promise<PaymentSettings>
  jobsSummary(): Promise<JobsSummary>
  jobs(query: JobQuery): Promise<JobPage>
  retryJob(pid: string): Promise<void>
  /** Puts back the oldest failed jobs, at most `retryLimit` at a time; answers how many. */
  retryJobs(kind?: string): Promise<number>
}

/** Methods whose money must be traceable to one bank record, so a reference is required. */
export const referencedMethods: readonly PaymentMethod[] = ['bank_transfer', 'upi', 'cheque']

/**
 * Calls that create money records or schedule lines take `key`, one random id per opened
 * form: sending the same form twice then records it once.
 */
export interface ProjectApi {
  /** `range` narrows the payment history by the day it was paid; what is due is not touched. */
  billing(range?: RangeParams): Promise<BillingOverview>
  decideTransfer(pid: string, decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string): Promise<void>
  saveBankTransfer(input: BankTransfer, code: string): Promise<void>
  /** Lets clients report bank transfers for approval, or stops new reports. Owner only, with a code. */
  saveClientTransfers(on: boolean, code: string): Promise<void>
  /** The screenshot or PDF a client sent with a transfer, as an object URL. */
  transferFile(pid: string): Promise<string>
  projects(query: ProjectQuery): Promise<ProjectPage>
  project(pid: string): Promise<Project>
  clients(): Promise<Client[]>
  createProject(input: NewProjectInput, key: string): Promise<string>
  setProjectStatus(pid: string, status: ProjectStatus): Promise<void>
  saveProjectDetails(pid: string, input: { name: string; description: string }): Promise<void>
  changeAmount(pid: string, delta: number, reason: string, key: string): Promise<void>
  saveInstalment(pid: string, input: InstalmentInput, key: string): Promise<void>
  splitInstalment(pid: string, instalmentPid: string, part: { title: string; amount: number; due?: string }, key: string): Promise<void>
  removeInstalment(pid: string, instalmentPid: string): Promise<void>
  releaseInstalment(pid: string, instalmentPid: string): Promise<void>
  recordPayment(pid: string, input: PaymentInput, key: string): Promise<void>
  /** Undoes a payment recorded by mistake with a negative one. Owner only, with a code. */
  reversePayment(pid: string, paymentPid: string, input: { reason: string; code: string }, key: string): Promise<void>
  remindInstalment(pid: string, instalmentPid: string): Promise<void>
  resendMessage(pid: string, messagePid: string): Promise<void>
  /** A payment's receipt PDF in `language`, as an object URL. */
  receiptPdf(pid: string, paymentPid: string, language: string): Promise<string>
  reminderSettings(): Promise<ReminderSettings>
  saveReminderSettings(settings: ReminderSettings): Promise<void>
}

/** Automatic payment reminders: every `everyDays` days, listing bills overdue or due within `daysBefore` days. */
export type ReminderSettings = { on: boolean; everyDays: number; daysBefore: number }

/** A published exchange rate held because it moved too far (billing-backend.md, decision 13). Rates are millionths of a
 * unit of `currency` per US dollar. `previousRateMicros` and `changeBp` are missing for a currency's first rate;
 * `storedRateMicros` is the rate in use now, which a rejection keeps. */
export type RateHold = {
  pid: string
  currency: string
  rateMicros: number
  previousRateMicros?: number
  changeBp?: number
  storedRateMicros?: number
  storedRatedAt?: string
  source: string
  ratedAt: string
  heldAt: string
  status: 'pending' | 'confirmed' | 'rejected' | 'superseded'
  decidedAt?: string
  reason?: string
}

export interface RateHoldApi {
  rateHolds(): Promise<RateHold[]>
  confirmRateHold(pid: string, code: string): Promise<void>
  rejectRateHold(pid: string, reason: string, code: string): Promise<void>
}

/** Money Razorpay took that no balance shows (payments-razorpay.md, "Payments that were not credited"). Amounts are
 * minor units. */
export type UncreditedPayment = {
  pid: string
  client: Client
  amount: number
  currency: string
  why: 'order_paid' | 'amount_differs'
  asked: number
  askedCurrency: string
  payment: string
  /** The payment that paid the order. */
  paidBy?: string
  arrivedAt: string
  /** What Razorpay reported as refunded of it, with the newest refund's id. */
  refunded: number
  refundedAt?: string
  refund?: string
  disputed: boolean
  /** The client's balance now; only while waiting. */
  balance?: number
  status: 'waiting' | 'credited' | 'refunded'
  credited?: number
  decidedAt?: string
  decidedBy?: string
  note?: string
}

/** A refund or dispute Razorpay reported of money that was added to a balance (payments-razorpay.md, "Refunds,
 * disputes and the balance"). Amounts are minor units. */
export type GatewayReversal = {
  pid: string
  client: Client
  kind: 'refund' | 'dispute'
  amount: number
  currency: string
  /** Razorpay's id of the refund or dispute. */
  reference: string
  reportedAt: string
  payment: string
  /** What the payment added to the balance, and when. */
  added: number
  addedAt: string
  /** `open` is a dispute the bank has not decided. */
  status: 'open' | 'waiting' | 'taken' | 'closed'
  taken?: number
  decidedAt?: string
  decidedBy?: string
  note?: string
}

/** What taking the money back would do now. Without `after` the balance cannot give it. */
export type TakeBackPreview = {
  take: number
  balance: number
  after?: number
  /** What the balance paid that would be reversed; `owed` when its bill is owed again. */
  bills: (BalanceLine & { owed: boolean })[]
  /** What staff took out of the balance since the money came, and the last time. */
  staffTook?: { amount: number; at: string }
}

export interface GatewayPaymentApi {
  gatewayReversals(): Promise<GatewayReversal[]>
  previewTakeBack(pid: string): Promise<TakeBackPreview>
  /** Refused with `changed` when it would no longer do what `seen` shows. */
  takeBack(pid: string, seen: TakeBackPreview, note: string | undefined, code: string): Promise<void>
  closeReversal(pid: string, reason: string, code: string): Promise<void>
  uncreditedPayments(): Promise<UncreditedPayment[]>
  creditPayment(pid: string, note: string | undefined, code: string): Promise<void>
  markPaymentRefunded(pid: string, refund: string, code: string): Promise<void>
}

export type ContactStatus = 'new' | 'handled'
export const contactStatuses: readonly ContactStatus[] = ['new', 'handled']
export const contactServices = ['App Development', 'Web Development', 'Source Code Purchase', 'Consultation', 'Other'] as const
export type ContactMessageSummary = { pid: string; name: string; email: string; service: string; status: ContactStatus; createdAt: string }
export type ContactMessage = ContactMessageSummary & { phone: string; message: string; country?: string; handledAt?: string }
export type ContactQuery = { status?: ContactStatus; page: number }
export type ContactPage = { items: ContactMessageSummary[]; total: number; page: number; pageSize: number }

/** Messages from the website contact form; Owner and Support. */
export interface ContactApi {
  contactMessages(query: ContactQuery): Promise<ContactPage>
  contactMessage(pid: string): Promise<ContactMessage>
  handleContactMessage(pid: string): Promise<ContactMessage>
}

export interface AdminApi extends ProjectApi, BalanceApi, MailApi, SalesApi, RateHoldApi, GatewayPaymentApi, OpsApi, ContactApi {
  saveTaxRate(rate: number): Promise<void>
  settings(): Promise<Settings>
  saveMaintenance(input: Maintenance): Promise<void>
  saveSocialLink(input: Omit<SocialLink, 'pid'> & { pid?: string }): Promise<void>
  removeSocialLink(pid: string): Promise<void>
  saveSignIn(provider: SignInProviderId, input: { on: boolean; clientId: string; clientSecret?: string }, code: string): Promise<void>
  /** Owner only, with the authenticator code: the month, 1 to 12, that "This year" starts in. */
  saveFiscalYear(month: number, code: string): Promise<void>
  saveBotCheck(input: { required: boolean; staffRequired: boolean; siteKey: string; secretKey?: string }, code: string): Promise<void>
  account(): Promise<Account>
  updateProfile(name: string): Promise<Session>
  changePassword(current: string, next: string): Promise<void>
  checkOwnCode(code: string): Promise<void>
  replaceBackupCodes(code: string): Promise<{ backupCodes: string[] }>
  session(): Promise<Session>
  signIn(email: string, password: string, botToken?: string): Promise<Session>
  /** The Turnstile site key sign-in must pass, or `null` while staff sign-in asks for no check. */
  signInBotCheck(): Promise<string | null>
  acceptInvite(token: string, name: string, password: string): Promise<Session>
  invite(token: string): Promise<{ email: string }>
  twoFactorSecret(): Promise<{ secret: string; uri: string }>
  confirmTwoFactor(code: string): Promise<{ backupCodes: string[] }>
  finishTwoFactor(): Promise<Session>
  verifyCode(code: string): Promise<{ session: Session; backupCodesLeft?: number }>
  extendSession(): Promise<Session>
  signOut(): Promise<void>

  overview(range: RangeParams): Promise<Overview>
  /** Owner and Finance only. */
  revenue(range: RangeParams): Promise<Revenue>
  organizations(query: OrganizationQuery): Promise<Page<OrganizationSummary>>
  organization(pid: string): Promise<OrganizationDetail>
  organizationActivity(pid: string, scope: 'organization' | 'sign_ins'): Promise<AuditEvent[]>
  suspend(pid: string, reason: string): Promise<void>
  unsuspend(pid: string, reason: string): Promise<void>
  revokeKey(organizationPid: string, keyPid: string, reason: string): Promise<void>
  resendVerification(organizationPid: string, memberPid: string, reason: string): Promise<void>
  sendPasswordReset(organizationPid: string, memberPid: string, reason: string): Promise<void>

  staff(): Promise<Staff[]>
  inviteStaff(email: string, role: StaffRole, code: string): Promise<void>
  changeStaff(
    pid: string,
    change:
      | { kind: 'role'; role: StaffRole }
      | { kind: 'reset_two_factor' | 'disable' | 'enable' | 'resend_invite' | 'cancel_invite' },
    reason: string,
    code: string,
  ): Promise<void>

  audit(query: AuditQuery): Promise<AuditPage>
}

export type StaffApi = Pick<
  AdminApi,
  | 'session'
  | 'signIn'
  | 'signInBotCheck'
  | 'verifyCode'
  | 'twoFactorSecret'
  | 'confirmTwoFactor'
  | 'finishTwoFactor'
  | 'extendSession'
  | 'signOut'
  | 'invite'
  | 'acceptInvite'
  | 'account'
  | 'updateProfile'
  | 'changePassword'
  | 'checkOwnCode'
  | 'replaceBackupCodes'
  | 'overview'
  | 'revenue'
  | 'staff'
  | 'inviteStaff'
  | 'changeStaff'
  | 'audit'
>

/** A client's account: members, keys, activity and the actions on them. */
export type AccountApi = Pick<
  AdminApi,
  'organization' | 'organizationActivity' | 'suspend' | 'unsuspend' | 'revokeKey' | 'resendVerification' | 'sendPasswordReset'
>
