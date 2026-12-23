import { api } from '../api'

// Monthly services, such as the SEO service. A bill is an instalment of the service's
// project, so it is paid on the project page (docs/specs/seo-service.md).

export type ServiceBill = {
  pid: string
  period: string
  billOn: string
  dueOn?: string
  amount: number
  /** With tax, in minor units. */
  gross: number
  paid: number
  status: 'open' | 'paid' | 'removed'
  instalmentPid: string
}

export type Service = {
  pid: string
  name: string
  currency: string
  monthlyAmount: number
  taxRateBp: number
  billingDay: number
  nextBillOn?: string
  status: 'active' | 'paused' | 'ended'
  projectPid?: string
  owed: number
  openBills: number
  bills: ServiceBill[]
}

export const servicesSource = {
  services: (orgPid: string) => api<Service[]>(`/organizations/${encodeURIComponent(orgPid)}/services`),
}

/** The monthly amount with tax, as a bill would charge it. */
export const monthlyGross = (service: Service) =>
  service.monthlyAmount + Math.round((service.monthlyAmount * service.taxRateBp) / 10_000)
