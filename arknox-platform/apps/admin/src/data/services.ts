import type { Client } from './types'
import { request } from './staffApi'

// Monthly services, such as the SEO service (docs/specs/seo-service.md).

export const serviceStatuses = ['active', 'paused', 'ended'] as const
export type ServiceStatus = (typeof serviceStatuses)[number]

export type ServiceBill = {
  pid: string
  /** The first day of the month billed. */
  period: string
  billOn: string
  dueOn?: string
  /** Before tax, in minor units. */
  amount: number
  gross: number
  paid: number
  status: 'open' | 'paid' | 'removed'
  instalmentPid: string
}

export type Service = {
  pid: string
  name: string
  client: Client
  currency: string
  monthlyAmount: number
  taxRateBp: number
  billingDay: number
  dueDays: number
  startsOn: string
  nextBillOn?: string
  status: ServiceStatus
  endedOn?: string
  projectPid?: string
  owed: number
  openBills: number
  createdAt: string
  by: string
  bills: ServiceBill[]
}

export type NewService = {
  clientPid: string
  name: string
  currency: string
  monthlyAmount: number
  startsOn: string
  billingDay: number
}

export type ServiceEdit = { name: string; monthlyAmount: number; billingDay: number; applyToOpenBill: boolean }

const enc = encodeURIComponent
const one = (pid: string) => `/services/${enc(pid)}`

export const servicesApi = {
  services: (status?: ServiceStatus, clientPid?: string) => {
    const params = new URLSearchParams()
    if (status) params.set('status', status)
    if (clientPid) params.set('client', clientPid)
    const query = params.size ? `?${params}` : ''
    return request<Service[]>('GET', `/services${query}`)
  },
  service: (pid: string) => request<Service>('GET', one(pid)),
  createService: async (input: NewService, key: string) => (await request<{ pid: string }>('POST', '/services', input, key)).pid,
  saveService: async (pid: string, input: ServiceEdit) => void (await request('PATCH', one(pid), input)),
  setServiceStatus: async (pid: string, status: ServiceStatus) => void (await request('POST', `${one(pid)}/status`, { status })),
  deleteService: async (pid: string) => void (await request('DELETE', one(pid))),
}

/** The billing day a start date gives: its day of the month, at most 28. */
export const billingDayOf = (day: string) => Math.min(28, Number(day.slice(8, 10)) || 1)
