import { request } from './staffApi'
import type { JobPage, JobsSummary, OpsApi, PaymentSettings } from './types'

// Settings › Payments (Razorpay status, read only) and Operations (background jobs), Owner only, on the real API.
export const opsApi: OpsApi = {
  paymentSettings: () => request<PaymentSettings>('GET', '/settings/payments'),
  jobsSummary: () => request<JobsSummary>('GET', '/jobs/summary'),
  jobs: ({ status, kind, page }) => {
    const params = new URLSearchParams({ page: String(page) })
    if (status) params.set('status', status)
    if (kind) params.set('kind', kind)
    return request<JobPage>('GET', `/jobs?${params}`)
  },
}
