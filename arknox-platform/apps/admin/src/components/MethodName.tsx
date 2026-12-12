import { BankIcon } from '@hugeicons/core-free-icons'
import type { PaymentMethod } from '../data'
import { gateways } from '../gateways'
import { paymentMethodLabel } from '../labels'
import { Icon } from './Icon'

export function MethodName({ method }: { method: PaymentMethod }) {
  const logo = gateways.find((gateway) => gateway.id === method)?.logo
  return (
    <span className="inline-flex items-center gap-2 align-middle">
      {logo && (
        <span className="inline-flex size-5 shrink-0 items-center justify-center rounded-[5px] bg-white p-0.5 ring-1 ring-border">
          <img src={logo} alt="" className="size-full object-contain" />
        </span>
      )}
      {method === 'bank_transfer' && <Icon icon={BankIcon} className="size-5 shrink-0" />}
      {paymentMethodLabel[method]()}
    </span>
  )
}
