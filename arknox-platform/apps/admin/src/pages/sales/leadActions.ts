import type { Action } from '../../components/ActionDialog'
import { api } from '../../data'
import { m } from '../../paraglide/messages'

export const lostAction = (lead: { pid: string; title: string }): Action => ({
  title: m.lead_lost_title({ name: lead.title }),
  description: m.lead_lost_description(),
  submitLabel: m.lead_mark_lost(),
  destructive: true,
  done: m.saved(),
  run: ({ reason }) => api.setLeadStatus(lead.pid, 'lost', reason),
})
