import { ApiError } from '../api'
import type { PublicQuote, PublicQuoteApi, QuoteErrorCode } from './sales'

const scenario = () => new URLSearchParams(location.search).get('mock')

const day = (offset: number) => new Date(Date.now() + offset * 86_400_000).toISOString().slice(0, 10)

const fail = (code: QuoteErrorCode) => new ApiError(code === 'link_unavailable' ? 404 : 409, code, code)

async function reply<T>(value: () => T) {
  const mode = scenario()
  await new Promise((resolve) => setTimeout(resolve, mode === 'slow' ? 4000 : 300))
  if (mode === 'error') throw new TypeError('network')
  return structuredClone(value())
}

function sample(number: string, status: PublicQuote['status']): PublicQuote {
  return {
    number,
    version: 2,
    status,
    language: 'en',
    clientName: 'Asha Studio',
    company: {
      name: 'ARKnox',
      legalName: 'Akash Hossain',
      address: 'Sample address line, replace before launch, Agartala 799001',
      email: 'support@arknox.in',
      gstin: '16BIHPH4252H1ZE',
      logoUrl: '/favicon.svg',
    },
    title: 'Shop website',
    currency: 'INR',
    validUntil: day(status === 'expired' ? -6 : 15),
    sections: [
      {
        pid: '1f6c1f0e-4f55-4c4e-9a53-2d9f4b0c7a11',
        heading: 'About this work',
        body: '<p>Shop website: design, build and launch, followed by a short period of fixes at no extra charge.</p>',
      },
    ],
    lines: [
      {
        pid: '8a0c5d52-2a7b-4d0e-8f3a-6b1a9b2e4c22',
        name: 'Shop website',
        details: '<p>Up to ten pages, mobile first.</p>',
        quantity: 1,
        unit: 'fixed',
        rate: 4_000_000,
        amount: 4_000_000,
      },
      {
        pid: 'b3d9e7a1-6c44-4f8e-b1d2-0e7f5a9c3d33',
        name: 'Maintenance',
        details: '',
        quantity: 4,
        unit: 'month',
        rate: 500_000,
        amount: 2_000_000,
      },
    ],
    subtotal: 6_000_000,
    discount: 0,
    taxes: [{ kind: 'igst', rate: 1800, amount: 1_080_000 }],
    tax: 1_080_000,
    total: 7_080_000,
    stages: [
      { pid: 'c1a2b3d4-1111-4a2b-9c3d-4e5f60718293', title: 'Advance', amount: 1_800_000, due: 'acceptance' },
      { pid: 'c1a2b3d4-2222-4a2b-9c3d-4e5f60718293', title: 'Design', amount: 2_400_000, due: 'milestone' },
      { pid: 'c1a2b3d4-3333-4a2b-9c3d-4e5f60718293', title: 'Delivery', amount: 1_800_000, due: 'date', date: day(45) },
    ],
    terms:
      '<p>Prices are valid until the date on this quotation.</p><ul><li>Work starts after the advance is received.</li><li>Changes to the scope are quoted separately.</li><li>Third-party charges, such as hosting and domains, are billed at cost unless listed above.</li></ul>',
    emailHint: 'h***@asha.example',
  }
}

const quotes = new Map<string, PublicQuote>([
  ['sample-quotation-0012-open', sample('Q-0012', 'open')],
  ['sample-quotation-0007-expired', sample('Q-0007', 'expired')],
  [
    'sample-quotation-0003-accepted',
    { ...sample('Q-0003', 'accepted'), acceptance: { name: 'Asha Rao', at: new Date(Date.now() - 172_800_000).toISOString() } },
  ],
])

let wrongCodes = 0

function find(token: string) {
  const quote = quotes.get(token)
  if (!quote) throw fail('link_unavailable')
  return quote
}

function open(token: string, version: number) {
  const quote = find(token)
  if (scenario() === 'updated' && quote.version === 2) quote.version = 3
  if (quote.version !== version) throw fail('version_changed')
  if (quote.status === 'accepted') throw fail('already_accepted')
  if (quote.status === 'expired') throw fail('expired')
  return quote
}

export const quoteApi: PublicQuoteApi = {
  quote: (token) => reply(() => find(token)),
  sendCode: (token, version) =>
    reply(() => {
      open(token, version)
    }),
  accept: (token, { version, name, code }) =>
    reply(() => {
      const quote = open(token, version)
      if (wrongCodes >= 5) throw fail('too_many_attempts')
      if (code === '000000') {
        wrongCodes++
        throw fail(wrongCodes >= 5 ? 'too_many_attempts' : 'invalid_code')
      }
      quote.status = 'accepted'
      quote.acceptance = { name, at: new Date().toISOString() }
      return quote
    }),
}
