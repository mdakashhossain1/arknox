import { Badge } from '@/components/ui/badge'
import type { InstalmentState } from '../data/projectMath'
import type { LeadStatus, OrganizationStatus, ProjectMessage, ProjectStatus, QuotationStatus, Staff } from '../data'
import type { Billing, HostingInvoiceStatus, SiteConnection } from '../data/hosting'
import { formatNumber } from '../format'
import { connectionLabel, leadStatusLabel, projectStatusLabel, quotationStatusLabel } from '../labels'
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

export function LeadStatusBadge({ status }: { status: LeadStatus }) {
  const variant = { new: 'info', talking: 'warning', quoted: 'secondary', won: 'success', lost: 'error' } as const
  return (
    <Badge variant={variant[status]}>
      {dot}
      {leadStatusLabel[status]()}
    </Badge>
  )
}

export function QuotationStatusBadge({ status }: { status: QuotationStatus }) {
  const variant = { draft: 'secondary', sent: 'info', viewed: 'warning', accepted: 'success', expired: 'error', withdrawn: 'error' } as const
  return (
    <Badge variant={variant[status]}>
      {dot}
      {quotationStatusLabel[status]()}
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

const delivery = {
  delivered: { variant: 'success', label: m.delivery_delivered },
  failed: { variant: 'error', label: m.delivery_failed },
  sending: { variant: 'warning', label: m.delivery_sending },
  not_sent: { variant: 'secondary', label: m.delivery_not_sent },
} as const

export function DeliveryBadge({ status }: { status: ProjectMessage['status'] }) {
  const { variant, label } = delivery[status]
  return (
    <Badge variant={variant}>
      {dot}
      {label()}
    </Badge>
  )
}

export function ConnectionBadge({ state }: { state: SiteConnection }) {
  const variant = { healthy: 'success', unhealthy: 'warning', unreachable: 'error' } as const
  return (
    <Badge variant={variant[state]}>
      {dot}
      {connectionLabel[state]()}
    </Badge>
  )
}

export function HostingInvoiceBadge({ status }: { status: HostingInvoiceStatus }) {
  const variant = { accumulating: 'info', pending: 'warning', unpaid: 'warning', paid: 'success', other: 'secondary' } as const
  const label = { accumulating: m.invoice_accumulating, pending: m.invoice_unpaid, unpaid: m.invoice_unpaid, paid: m.invoice_paid, other: m.hosting_state_unknown }
  return (
    <Badge variant={variant[status]}>
      {dot}
      {label[status]()}
    </Badge>
  )
}

export function BillingBadge({ billing }: { billing: Billing }) {
  if (billing.state === 'clear') return <Badge variant="secondary">{m.billing_state_clear()}</Badge>
  return billing.state === 'stopped' ? (
    <Badge variant="error">
      {dot}
      {m.billing_state_stopped()}
    </Badge>
  ) : (
    <Badge variant="warning">
      {dot}
      {billing.daysLeft ? m.billing_state_grace({ count: formatNumber(billing.daysLeft) }) : m.billing_state_last_day()}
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
