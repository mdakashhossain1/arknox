// The client's quotation page, as `/api/v1/sales/quotation-link/view` answers it
// (`PublicQuotationResponse` in `apps/api/src/dtos/sales.rs`). No ids: the link token is the only key.

export type QuoteUnit = 'fixed' | 'hour' | 'day' | 'month'
export type DueKind = 'acceptance' | 'milestone' | 'date'
export type TaxKind = 'cgst' | 'sgst' | 'igst'
export type PublicQuoteState = 'open' | 'expired' | 'accepted'

export type PublicQuote = {
  state: PublicQuoteState
  number: string
  version: number
  title: string
  /** The document language: `en`, `hi` or `ar`. */
  language: string
  currency: string
  /** `YYYY-MM-DD`. */
  validUntil: string
  /** The last day the link opens, `YYYY-MM-DD`. */
  linkExpiresOn: string
  company: { name: string; lines: string[]; taxId: string; email: string }
  client: string
  /** Money is in minor units of `currency`; text fields marked rich are sanitized HTML. */
  lines: { name: string; details: string; quantity: number; unit: QuoteUnit; rate: number; amount: number }[]
  stages: { title: string; amount: number; due: DueKind; date?: string }[]
  sections: { heading: string; body: string }[]
  terms: string
  totals: {
    subtotal: number
    discount: number
    taxable: number
    /** `rate` is in basis points. */
    taxes: { kind: TaxKind; rate: number; amount: number }[]
    tax: number
    total: number
    /** The tax rules are not settled yet, so the tax figures are a sample. */
    sampleTax: boolean
  }
  /** `name` is empty when staff recorded the acceptance. */
  accepted?: { on: string; name: string }
}

/** `ticket` is what `/code` handed this browser; only its code can be tried with it. */
export type AcceptanceInput = { version: number; code: string; ticket: string; name: string; designation: string }

export type QuoteErrorCode =
  | 'link_unavailable'
  | 'expired'
  | 'already_accepted'
  | 'too_many_attempts'
  | 'version_changed'
  | 'invalid_code'
  | 'invalid_name'
  | 'invalid_request'

export type PublicQuoteSource = {
  view: (token: string) => Promise<PublicQuote>
  /** The PDF of the current version. */
  pdf: (token: string) => Promise<Blob>
  /** Mails a new code and answers the masked address it went to and this browser's ticket. */
  sendCode: (token: string) => Promise<{ email: string; ticket: string }>
  accept: (token: string, input: AcceptanceInput) => Promise<void>
}
