import { CreditCardIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { gateways } from '../projects/gateways'
import type { PaymentMethod } from '../projects/types'
import { own } from './methodLabels'

export function MethodName({ method }: { method: PaymentMethod }) {
  const gateway = gateways[method]
  const ours = own[method]

  return (
    <span className="inline-flex items-center gap-1.5 align-middle">
      {gateway ? (
        <img src={gateway.logo} alt="" className="size-5 shrink-0 rounded-[5px] bg-white p-px" />
      ) : (
        <HugeiconsIcon icon={ours?.icon ?? CreditCardIcon} className="size-5 shrink-0" aria-hidden="true" />
      )}
      <bdi>{ours?.label() ?? gateway?.name ?? method}</bdi>
    </span>
  )
}
