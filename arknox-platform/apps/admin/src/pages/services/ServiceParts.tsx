import { Badge } from '@/components/ui/badge'
import type { ServiceBill, ServiceStatus } from '../../data/services'
import { serviceStatusLabel } from '../../labels'
import { m } from '../../paraglide/messages'

const dot = <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />

export function ServiceStatusBadge({ status }: { status: ServiceStatus }) {
  const variant = { active: 'success', paused: 'warning', ended: 'secondary' } as const
  return (
    <Badge variant={variant[status]}>
      {dot}
      {serviceStatusLabel[status]()}
    </Badge>
  )
}

export function BillStatusBadge({ status }: { status: ServiceBill['status'] }) {
  const variant = { open: 'warning', paid: 'success', removed: 'secondary' } as const
  const label = { open: m.service_bill_open, paid: m.service_bill_paid, removed: m.service_bill_removed }
  return (
    <Badge size="sm" variant={variant[status]}>
      {label[status]()}
    </Badge>
  )
}
