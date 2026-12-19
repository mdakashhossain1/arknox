import { useId, useState, type RefObject } from 'react'
import { Input } from '@/components/ui/input'
import { balanceSource } from '../balance/source'
import type { Wallet } from '../balance/types'
import { currencyDigits, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { usePanel } from '../shell/panel'
import { PayForm, PayShell } from './PayForm'

type Props = {
  open: boolean
  wallet: Wallet
  currency: string
  suggested: number | undefined
  focusAfterSubmit: RefObject<HTMLElement | null>
  onSubmitted: () => void
  onClose: () => void
}

export function AddMoney({ open, focusAfterSubmit, onSubmitted, onClose, ...form }: Props) {
  return (
    <PayShell open={open} focusAfterSubmit={focusAfterSubmit} onSubmitted={onSubmitted} onClose={onClose}>
      {(submitted) => <AddMoneyForm {...form} onSubmitted={submitted} />}
    </PayShell>
  )
}

type FormProps = Pick<Props, 'wallet' | 'currency' | 'suggested' | 'onSubmitted'>

function AddMoneyForm({ wallet, currency, suggested, onSubmitted }: FormProps) {
  const { current } = usePanel()
  const scale = 10 ** currencyDigits(currency)
  const [typed, setTyped] = useState(suggested ? String(Math.ceil(suggested / scale)) : '')
  const id = useId()
  const minor = Math.round(Number(typed) * scale)
  const amount = minor > 0 ? minor : undefined

  return (
    <PayForm
      title={m.balance_add()}
      description={m.balance_rules()}
      amount={amount}
      terms={{ ...wallet, currency, taxBasisPoints: 0 }}
      untaxed
      choice={
        <div className="flex flex-col gap-1.5">
          <label htmlFor={id} className="text-sm font-semibold">
            {m.balance_add_label({ currency })}
          </label>
          <Input
            id={id}
            type="number"
            inputMode="decimal"
            dir="ltr"
            min={0}
            step={1 / scale}
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
            aria-describedby={suggested ? `${id}-hint` : undefined}
          />
          {!!suggested && (
            <p id={`${id}-hint`} className="text-sm text-muted-foreground">
              {m.balance_suggested({ amount: formatMoney(suggested, currency) })}
            </p>
          )}
        </div>
      }
      onTransfer={(value, reference) => balanceSource.submitDeposit(current!.pid, { amount: value, reference })}
      onSubmitted={onSubmitted}
    />
  )
}
