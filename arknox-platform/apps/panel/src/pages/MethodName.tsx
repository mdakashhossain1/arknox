import { BankIcon, CreditCardIcon, Wallet01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { m } from '../paraglide/messages'
import { gateways } from '../projects/gateways'
import type { PaymentMethod } from '../projects/types'

export function MethodName({ method }: { method: PaymentMethod }) {
  const gateway = gateways[method]
  const own: Record<string, { icon: IconSvgElement; label: () => string }> = {
    bankTransfer: { icon: BankIcon, label: m.method_bank_transfer },
    balance: { icon: Wallet01Icon, label: m.menu_balance },
  }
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
