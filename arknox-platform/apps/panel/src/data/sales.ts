export type QuoteUnit = 'fixed' | 'hour' | 'day' | 'month'
export type DueKind = 'acceptance' | 'milestone' | 'date'
export type TaxKind = 'cgst' | 'sgst' | 'igst'
export type PublicQuoteStatus = 'open' | 'expired' | 'accepted'

export type PublicQuote = {
  number: string
  version: number
  status: PublicQuoteStatus
  language: string
  clientName: string
  company: { name: string; legalName: string; address: string; email: string; gstin?: string; logoUrl?: string }
  title: string
  currency: string
  validUntil: string
  sections: { pid: string; heading: string; body: string }[]
  lines: { pid: string; name: string; details: string; quantity: number; unit: QuoteUnit; rate: number; amount: number }[]
  subtotal: number
  discount: number
  taxes: { kind: TaxKind; rate: number; amount: number }[]
  tax: number
  total: number
  stages: { pid: string; title: string; amount: number; due: DueKind; date?: string }[]
  terms: string
  emailHint: string
  acceptance?: { name: string; at: string }
}

export type AcceptanceInput = { version: number; name: string; designation: string; code: string }

export type QuoteErrorCode =
  | 'link_unavailable'
  | 'too_many_attempts'
  | 'invalid_code'
  | 'version_changed'
  | 'already_accepted'
  | 'expired'

export type PublicQuoteApi = {
  quote: (token: string) => Promise<PublicQuote>
  sendCode: (token: string, version: number) => Promise<void>
  accept: (token: string, input: AcceptanceInput) => Promise<PublicQuote>
}
