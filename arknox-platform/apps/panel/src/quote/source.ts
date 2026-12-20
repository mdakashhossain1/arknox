import { api, ApiError } from '../api'
import type { PublicQuote, PublicQuoteSource } from '../data/sales'
import { m } from '../paraglide/messages'

const base = '/sales/quotation-link'

/** The token always travels in the body, so it stays out of addresses and server logs. */
export const quoteSource: PublicQuoteSource = {
  view: (token) => api<PublicQuote>(`${base}/view`, 'POST', { token }),
  pdf: async (token) => {
    const response = await fetch(`/api/v1${base}/pdf`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ token }),
    })
    if (!response.ok) {
      const data = await response.json().catch(() => null)
      const code = typeof data?.error === 'string' ? data.error : undefined
      throw new ApiError(response.status, m.error_generic(), code)
    }
    return response.blob()
  },
  sendCode: (token) => api<{ email: string; ticket: string }>(`${base}/code`, 'POST', { token }),
  accept: async (token, input) => {
    await api(`${base}/accept`, 'POST', { token, ...input, agreed: true })
  },
}
