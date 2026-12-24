import type { Money } from './balance'
import type { AttentionFilter, BankTransfer, OrganizationStatus, Page, ProjectSummary } from './types'

export const leadSources = ['website', 'referral', 'tender', 'gem', 'other'] as const
export type LeadSource = (typeof leadSources)[number]
export const leadStatuses = ['new', 'talking', 'quoted', 'won', 'lost'] as const
export type LeadStatus = (typeof leadStatuses)[number]
export const leadViews = ['open', 'won', 'lost'] as const
export type LeadView = (typeof leadViews)[number]

export type LeadFile = { pid: string; name: string; size: number; addedAt: string; url: string }

export type LeadInput = {
  pid?: string
  title: string
  source: LeadSource
  tenderNumber: string
  contactName: string
  email: string
  phone: string
  country: string
  value: number
  currency: string
  clientPid?: string
}

export type Lead = Omit<LeadInput, 'pid' | 'clientPid' | 'currency'> & {
  pid: string
  /** Empty or missing without a value. */
  currency?: string
  status: LeadStatus
  lostReason?: string
  client?: { pid: string; name: string }
  requirements: string
  files: LeadFile[]
  quotations: QuotationSummary[]
  updatedAt: string
}

export type LeadSummary = Pick<Lead, 'pid' | 'title' | 'source' | 'status' | 'value' | 'currency' | 'updatedAt'> & {
  contact: string
  clientPid?: string
}

export type LeadQuery = { view: LeadView; source?: LeadSource; search: string; page: number; pageSize: number }
export type LeadPage = Page<LeadSummary> & { counts: Record<LeadView, number> }

export type SalesClientInput = {
  pid?: string
  legalName: string
  contactName: string
  email: string
  phone: string
  country: string
  state: string
  taxId: string
  address: string
}

export type SalesClient = Omit<SalesClientInput, 'pid'> & {
  pid: string
  account: boolean
  status?: OrganizationStatus
}

export type ClientSummary = SalesClient & {
  projects: number
  owed: Money[]
  match?: { kind: 'email' | 'prefix'; value: string }
}

export type ClientQuery = {
  account?: 'yes' | 'no'
  status?: OrganizationStatus
  attention?: AttentionFilter
  search: string
  sort: 'name' | 'createdAt'
  descending: boolean
  page: number
  pageSize: number
}

export const quoteUnits = ['fixed', 'hour', 'day', 'month'] as const
export type QuoteUnit = (typeof quoteUnits)[number]
export const dueKinds = ['acceptance', 'milestone', 'date'] as const
export type DueKind = (typeof dueKinds)[number]
export const taxModes = ['auto', 'local', 'interstate', 'none'] as const
export type TaxMode = (typeof taxModes)[number]

export type QuoteLine = {
  pid: string
  name: string
  sac: string
  quantity: number
  unit: QuoteUnit
  rate: number
  details: string
}

export type QuoteStage = {
  pid: string
  title: string
  basis: 'percent' | 'amount'
  percent: number
  amount: number
  due: DueKind
  date?: string
}

export type QuoteSection = { pid: string; heading: string; body: string }

export const quoteBlocks = ['company', 'certificates', 'bank', 'signature'] as const
export type QuoteBlock = (typeof quoteBlocks)[number]

export type QuoteDocument = {
  clientPid: string
  title: string
  currency: string
  validUntil: string
  language: string
  lines: QuoteLine[]
  discount: number
  tax: TaxMode
  stages: QuoteStage[]
  sections: QuoteSection[]
  terms: string
  show: Record<QuoteBlock, boolean>
}

export type TaxLine = { kind: 'cgst' | 'sgst' | 'igst'; rate: number; amount: number }
export type QuoteTotals = { subtotal: number; discount: number; taxable: number; taxes: TaxLine[]; tax: number; total: number; sampleTax?: boolean }

export type QuoteVersion = { version: number; issuedAt: string; document: QuoteDocument; totals: QuoteTotals; pdfUrl?: string }

export const quotationStatuses = ['draft', 'sent', 'viewed', 'accepted', 'expired', 'withdrawn'] as const
export type QuotationStatus = (typeof quotationStatuses)[number]
export const quotationViews = ['draft', 'sent', 'accepted', 'closed'] as const
export type QuotationView = (typeof quotationViews)[number]

export type QuotationActivity = {
  pid: string
  at: string
  /** `numbered`: the first version was issued; `issued`: a later one. */
  kind: 'numbered' | 'issued' | 'sent' | 'opened' | 'link_revoked' | 'link_created' | 'withdrawn' | 'accepted'
  version?: number
  to?: string
  /** `sent` means the mail server took it, not that it arrived. */
  delivery?: 'queued' | 'sent' | 'failed'
  by?: string
}

export const acceptanceMethods = ['purchase_order', 'signed_copy', 'email', 'other'] as const
export type AcceptanceMethod = (typeof acceptanceMethods)[number]

export type Acceptance = {
  at: string
  version: number
  by: string
  how: AcceptanceMethod | 'link'
  designation?: string
  reference?: string
  proof?: string
  proofUrl?: string
  note?: string
}

export type ViewLink = { url: string; expiresAt: string }

export type Quotation = {
  pid: string
  number?: string
  status: QuotationStatus
  revision: number
  leadPid?: string
  client: SalesClient
  versions: QuoteVersion[]
  draft?: QuoteDocument
  totals: QuoteTotals
  link?: ViewLink
  opened: { count: number; at?: string }
  activity: QuotationActivity[]
  acceptance?: Acceptance
  project?: { pid: string; name: string }
}

export type QuotationSummary = {
  pid: string
  number?: string
  version: number
  client: string
  clientPid: string
  title: string
  total: number
  currency: string
  status: QuotationStatus
  validUntil: string
}

export type QuotationQuery = { view: QuotationView; search: string; clientPid?: string; page: number; pageSize: number }
export type QuotationPage = Page<QuotationSummary> & { counts: Record<QuotationView, number> }

export type QuotationSave = { pid?: string; revision?: number; leadPid?: string; document: QuoteDocument }

export type SendInput = {
  to: string
  copyTo: string
  subject: string
  message: string
  attachPdf: boolean
  validUntil: string
}

export type AcceptanceInput = {
  /** The version on screen; `version_changed` when another was issued meanwhile. */
  version: number
  date: string
  how: AcceptanceMethod
  reference: string
  proof?: File
  note: string
  projectName: string
}

export const businessTypes = ['proprietorship', 'partnership', 'llp', 'private_limited', 'other'] as const
export type BusinessType = (typeof businessTypes)[number]

export type CompanyDetails = {
  legalName: string
  tradeName: string
  businessType: BusinessType
  website: string
  email: string
  phone: string
  address: string
  city: string
  state: string
  postalCode: string
  country: string
}

export type StoredFile = { name: string; size: number; url: string }

export type Registration = {
  pid: string
  name: string
  number: string
  from?: string
  until?: string
  nextAudit?: string
  file?: StoredFile
  show: boolean
}
export type RegistrationInput = Omit<Registration, 'pid' | 'file'> & { pid?: string; upload?: File }

export type Signature = { name: string; role: string; show: boolean; image?: StoredFile }
export type SignatureInput = Omit<Signature, 'image'> & { upload?: File; remove?: boolean }

export type Company = {
  details: CompanyDetails
  logo?: StoredFile
  registrations: Registration[]
  /** `show`: on documents; `clients`: in the client panel's pay dialogs and balance page. */
  bank: { bankName: string; accountEnding: string; code: string; show: boolean; clients: boolean }
  signature: Signature
  defaultTerms: string
}

export type SalesDefaults = {
  taxRate: number
  seller: { country: string; state: string }
  terms: string
  companyName: string
  /** Today in the billing time zone, as the server counts it. */
  today: string
  sender?: { fromName: string; fromAddress: string }
}

export type Uploading = (percent: number) => void

export interface SalesApi {
  salesDefaults(): Promise<SalesDefaults>
  leads(query: LeadQuery): Promise<LeadPage>
  lead(pid: string): Promise<Lead>
  saveLead(input: LeadInput): Promise<string>
  setLeadStatus(pid: string, status: 'new' | 'talking' | 'lost', reason?: string): Promise<void>
  saveRequirements(pid: string, requirements: string): Promise<void>
  addLeadFile(pid: string, file: File, onProgress: Uploading): Promise<void>
  removeLeadFile(pid: string, filePid: string): Promise<void>

  salesClients(query: ClientQuery): Promise<Page<ClientSummary>>
  clientOptions(): Promise<SalesClient[]>
  salesClient(pid: string): Promise<SalesClient>
  findClient(email: string): Promise<SalesClient | null>
  saveSalesClient(input: SalesClientInput): Promise<string>
  clientProjects(pid: string): Promise<ProjectSummary[]>

  quotations(query: QuotationQuery): Promise<QuotationPage>
  quotation(pid: string): Promise<Quotation>
  /** `key` is the Idempotency-Key of a new quotation: the same key for the same document makes one draft. */
  saveQuotation(input: QuotationSave, key?: string): Promise<Quotation>
  duplicateQuotation(pid: string): Promise<string>
  newVersion(pid: string): Promise<void>
  issueQuotation(pid: string): Promise<Quotation>
  /** `key` is the Idempotency-Key: the same key for the same request sends the mail once. */
  sendQuotation(pid: string, input: SendInput, key?: string): Promise<void>
  resendQuotation(pid: string, activityPid: string): Promise<void>
  revokeViewLink(pid: string): Promise<void>
  createViewLink(pid: string): Promise<Quotation>
  withdrawQuotation(pid: string): Promise<void>
  /** The PDF as an object URL to show; empty when there is no PDF to show (sample data). */
  buildPreview(pid: string): Promise<string>
  recordAcceptance(pid: string, input: AcceptanceInput): Promise<string>

  company(): Promise<Company>
  saveCompanyDetails(details: CompanyDetails, code: string): Promise<void>
  saveLogo(file: File, onProgress: Uploading): Promise<void>
  saveRegistration(input: RegistrationInput, onProgress: Uploading): Promise<void>
  removeRegistration(pid: string): Promise<void>
  saveSignature(input: SignatureInput, code: string): Promise<void>
  saveDefaultTerms(terms: string): Promise<void>
  saveBankOnDocuments(show: boolean, code: string): Promise<void>
  saveBankForClients(show: boolean, code: string): Promise<void>
  /** The whole bank account, numbers included, for editing it. */
  bankTransfer(): Promise<BankTransfer>
}
