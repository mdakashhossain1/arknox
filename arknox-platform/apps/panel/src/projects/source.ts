import { api } from '../api'
import type { GatewayOrder } from '../balance/types'
import type { BankAccount, Project, ProjectNotification, ProjectsSource } from './types'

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
}
