import { api, apiForm } from '../api'
import { billReason, billTitle, projectTitle } from '../format'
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

/** Names store orders and the months of monthly service bills in the reader's language. */
function inWords(project: Project): Project {
  return {
    ...project,
    name: projectTitle(project.name, project.storeOrder),
    changes: project.changes.map((change) => ({ ...change, reason: billReason(change.reason, change.billPeriod) })),
    instalments: project.instalments.map((item) => ({ ...item, title: billTitle(item.title, item.period) })),
    transfers: project.transfers.map((transfer) => ({
      ...transfer,
      parts: transfer.parts.map((part) => ({ ...part, title: billTitle(part.title, part.period) })),
    })),
  }
}

export const projectsSource: ProjectsSource = {
  // `{ on: false }`, with no numbers, until staff show the account to clients.
  bankAccount: (orgPid) => api<BankAccount>(`${base(orgPid)}/bank-account`),
  projects: async (orgPid) => (await api<Project[]>(`${base(orgPid)}/projects`)).map(inWords),
  notifications: async (orgPid) =>
    (await api<ProjectNotification[]>(`${base(orgPid)}/notifications`)).map((item) => ({
      ...item,
      projectName: projectTitle(item.projectName, item.storeOrder),
    })),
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
