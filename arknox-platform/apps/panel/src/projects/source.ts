import { api, ApiError } from '../api'
import type { Project, ProjectNotification, ProjectsSource } from './types'

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}`

/** Bank transfer and gateways are not offered yet, so neither is ever shown as available. */
const unavailable = () => Promise.reject(new ApiError(404, '', 'not_found'))

export const projectsSource: ProjectsSource = {
  bankAccount: async () => ({ on: false }),
  projects: (orgPid) => api<Project[]>(`${base(orgPid)}/projects`),
  notifications: (orgPid) => api<ProjectNotification[]>(`${base(orgPid)}/notifications`),
  markRead: async (orgPid, pids) => {
    await api(`${base(orgPid)}/notifications/read`, 'POST', { pids })
  },
  submitTransfer: unavailable,
}
