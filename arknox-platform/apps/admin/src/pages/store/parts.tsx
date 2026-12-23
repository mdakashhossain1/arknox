import { Badge } from '@/components/ui/badge'
import type { OrderState, ProductStatus } from '../../data/store'
import { orderStateLabel } from '../../labels'
import { m } from '../../paraglide/messages'

const dot = <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />

export function ProductStatusBadge({ status }: { status: ProductStatus }) {
  return status === 'active' ? (
    <Badge variant="success">
      {dot}
      {m.store_on_sale()}
    </Badge>
  ) : (
    <Badge variant="secondary">
      {dot}
      {m.store_off_sale()}
    </Badge>
  )
}

export function OrderStateBadge({ state }: { state: OrderState }) {
  const variant = { awaiting_payment: 'warning', paid: 'success', cancelled: 'secondary', refunded: 'info' } as const
  return (
    <Badge variant={variant[state]}>
      {dot}
      {orderStateLabel[state]()}
    </Badge>
  )
}
