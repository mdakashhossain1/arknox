import { BankIcon, CreditCardIcon, Invoice01Icon, Money01Icon, SmartPhone01Icon, Wallet01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { m } from '../paraglide/messages'
import { gateways } from '../projects/gateways'
import type { PaymentMethod } from '../projects/types'

export function MethodName({ method }: { method: PaymentMethod }) {
  const gateway = gateways[method]
  const own: Record<string, { icon: IconSvgElement; label: () => string }> = {
    bank_transfer: { icon: BankIcon, label: m.method_bank_transfer },
    balance: { icon: Wallet01Icon, label: m.menu_balance },
    upi: { icon: SmartPhone01Icon, label: m.method_upi },
    card: { icon: CreditCardIcon, label: m.method_card },
    cash: { icon: Money01Icon, label: m.method_cash },
    cheque: { icon: Invoice01Icon, label: m.method_cheque },
    other: { icon: CreditCardIcon, label: m.method_other },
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
