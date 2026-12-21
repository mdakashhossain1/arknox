import { BankIcon, CreditCardIcon, Invoice01Icon, Money01Icon, SmartPhone01Icon, Wallet01Icon } from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import { m } from '../paraglide/messages'
import { gateways } from '../projects/gateways'
import type { PaymentMethod } from '../projects/types'

/** Our own payment methods; gateways bring their own name and logo. */
export const own: Record<string, { icon: IconSvgElement; label: () => string }> = {
  bank_transfer: { icon: BankIcon, label: m.method_bank_transfer },
  balance: { icon: Wallet01Icon, label: m.menu_balance },
  upi: { icon: SmartPhone01Icon, label: m.method_upi },
  card: { icon: CreditCardIcon, label: m.method_card },
  cash: { icon: Money01Icon, label: m.method_cash },
  cheque: { icon: Invoice01Icon, label: m.method_cheque },
  other: { icon: CreditCardIcon, label: m.method_other },
}

/** A payment method's name as plain text, for a download. */
export const methodLabel = (method: PaymentMethod) => own[method]?.label() ?? gateways[method]?.name ?? method

