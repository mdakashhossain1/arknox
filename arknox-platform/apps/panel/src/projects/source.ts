import { api, apiForm } from '../api'
import type { GatewayOrder } from '../balance/types'
import type { BankAccount, NewTransfer, Project, ProjectNotification, ProjectsSource } from './types'

/** The form a reported transfer is sent as. */
export function transferForm({ amount, reference, instalment, file }: NewTransfer, currency?: string) {
  const form = new FormData()
  form.append('amount', String(amount))
  form.append('reference', reference)
  if (currency) form.append('currency', currency)
  if (instalment) form.append('instalment', instalment)
  if (file) form.append('file', file, file.name)
  return form
}

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}`

export const projectsSource: ProjectsSource = {
  // `{ on: false }`, with no numbers, until staff show the account to clients.
  bankAccount: (orgPid) => api<BankAccount>(`${base(orgPid)}/bank-account`),
  projects: (orgPid) => api<Project[]>(`${base(orgPid)}/projects`),
  notifications: (orgPid) => api<ProjectNotification[]>(`${base(orgPid)}/notifications`),
  markRead: async (orgPid, pids) => {
    await api(`${base(orgPid)}/notifications/read`, 'POST', { pids })
  },
  // The server pays the project from it once the gateway confirms; its status is read like any order's.
  openGatewayOrder: (orgPid, projectPid, order, key) =>
    api<GatewayOrder>(`${base(orgPid)}/projects/${encodeURIComponent(projectPid)}/gateway-orders`, 'POST', order, {
      'Idempotency-Key': key,
    }),
  reportTransfer: async (orgPid, projectPid, transfer, key) => {
    await apiForm(`${base(orgPid)}/projects/${encodeURIComponent(projectPid)}/transfers`, transferForm(transfer), {
      'Idempotency-Key': key,
    })
  },
}
