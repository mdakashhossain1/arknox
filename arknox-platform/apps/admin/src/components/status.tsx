import { Badge } from '@/components/ui/badge'
import type { InstalmentState } from '../data/projectMath'
import type { OrganizationStatus, ProjectMessage, ProjectStatus, Staff } from '../data'
import { projectStatusLabel } from '../labels'
import { m } from '../paraglide/messages'

const dot = <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />

export function OrganizationStatusBadge({ status }: { status: OrganizationStatus }) {
  return status === 'active' ? (
    <Badge variant="success">
      {dot}
      {m.status_active()}
    </Badge>
  ) : (
    <Badge variant="error">
      {dot}
      {m.status_suspended()}
    </Badge>
  )
}

export function ProjectStatusBadge({ status }: { status: ProjectStatus }) {
  const variant = { ongoing: 'info', on_hold: 'warning', completed: 'success' } as const
  return (
    <Badge variant={variant[status]}>
      {dot}
      {projectStatusLabel[status]()}
    </Badge>
  )
}

export function InstalmentBadge({ state }: { state: InstalmentState }) {
  const variant = { paid: 'success', part_paid: 'info', due: 'secondary', overdue: 'error' } as const
  const label = { paid: m.instalment_paid, part_paid: m.instalment_part_paid, due: m.instalment_due, overdue: m.instalment_overdue }
  return (
    <Badge variant={variant[state]}>
      {dot}
      {label[state]()}
    </Badge>
  )
}

export function DeliveryBadge({ status }: { status: ProjectMessage['status'] }) {
  return (
    <Badge variant={status === 'delivered' ? 'success' : 'error'}>
      {dot}
      {status === 'delivered' ? m.delivery_delivered() : m.delivery_failed()}
    </Badge>
  )
}

export function StaffStatusBadge({ status }: { status: Staff['status'] }) {
  const variant = { active: 'success', invited: 'info', disabled: 'secondary' } as const
  const label = { active: m.status_active, invited: m.status_invited, disabled: m.status_disabled }
  return (
    <Badge variant={variant[status]}>
      {dot}
      {label[status]()}
    </Badge>
  )
}
