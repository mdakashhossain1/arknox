import { BankIcon, CreditCardIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { m } from '../paraglide/messages'
import { gateways } from '../projects/gateways'
import type { PaymentMethod } from '../projects/types'

export function MethodName({ method }: { method: PaymentMethod }) {
  const transfer = method === 'bankTransfer'
  const gateway = gateways[method]

  return (
    <span className="inline-flex items-center gap-1.5 align-middle">
      {gateway ? (
        <img src={gateway.logo} alt="" className="size-5 shrink-0 rounded-[5px] bg-white p-px" />
      ) : (
        <HugeiconsIcon icon={transfer ? BankIcon : CreditCardIcon} className="size-5 shrink-0" aria-hidden="true" />
      )}
      <bdi>{transfer ? m.method_bank_transfer() : (gateway?.name ?? method)}</bdi>
    </span>
  )
}
