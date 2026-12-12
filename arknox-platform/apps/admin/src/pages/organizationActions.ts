import type { Action } from '../components/ActionDialog'
import { api, type OrganizationSummary } from '../data'
import { m } from '../paraglide/messages'

export const suspendAction = ({ pid, name }: OrganizationSummary): Action => ({
  title: m.suspend_title({ name }),
  description: m.suspend_description(),
  submitLabel: m.suspend(),
  destructive: true,
  typeToConfirm: name,
  done: m.suspend_done({ name }),
  run: ({ reason }) => api.suspend(pid, reason),
})

export const unsuspendAction = ({ pid, name }: OrganizationSummary): Action => ({
  title: m.unsuspend_title({ name }),
  description: m.unsuspend_description(),
  submitLabel: m.unsuspend(),
  done: m.unsuspend_done({ name }),
  run: ({ reason }) => api.unsuspend(pid, reason),
})
