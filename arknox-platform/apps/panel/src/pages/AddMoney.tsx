import { useId, useRef, useState, type RefObject } from 'react'
import { Input } from '@/components/ui/input'
import { addThroughGateway } from '../balance/razorpay'
import { balanceSource } from '../balance/source'
import type { Wallet } from '../balance/types'
import { amountText, amountValue } from '../digits'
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
  /** The balance may have changed: a gateway payment is under way or ended, or was refused. */
  onPaid: () => void
  onClose: () => void
}

export function AddMoney({ open, focusAfterSubmit, onSubmitted, onClose, ...form }: Props) {
  return (
    <PayShell open={open} focusAfterSubmit={focusAfterSubmit} onSubmitted={onSubmitted} onClose={onClose}>
      {(submitted) => <AddMoneyForm {...form} onSubmitted={submitted} />}
    </PayShell>
  )
}

type FormProps = Pick<Props, 'wallet' | 'currency' | 'suggested' | 'onSubmitted' | 'onPaid'>

function AddMoneyForm({ wallet, currency, suggested, onSubmitted, onPaid }: FormProps) {
  const { current } = usePanel()
  const scale = 10 ** currencyDigits(currency)
  const [typed, setTyped] = useState(suggested ? String(Math.ceil(suggested / scale)) : '')
  const id = useId()
  const minor = Math.round(amountValue(typed) * scale)
  const amount = minor > 0 ? minor : undefined
  // One request key per amount in this opened form, so trying again reopens the same order.
  const request = useRef<{ amount: number; key: string } | undefined>(undefined)
  // The same for a reported transfer: sending the same report twice writes one.
  const report = useRef<{ what: string; key: string } | undefined>(undefined)

  function reportKey(what: string) {
    if (report.current?.what !== what) report.current = { what, key: crypto.randomUUID() }
    return report.current.key
  }
  // Gateways are offered only in the currencies the server takes through them.
  const gateways = wallet.gatewayOffers
    .filter((offer) => offer.currencies.includes(currency))
    .map((offer) => offer.gateway)

  function keyFor(value: number) {
    if (request.current?.amount !== value) request.current = { amount: value, key: crypto.randomUUID() }
    return request.current.key
  }

  return (
    <PayForm
      title={m.balance_add()}
      description={m.balance_rules()}
      amount={amount}
      terms={{ ...wallet, gateways, currency, taxBasisPoints: 0 }}
      untaxed
      choice={
        <div className="flex flex-col gap-1.5">
          <label htmlFor={id} className="text-sm font-semibold">
            {m.balance_add_label({ currency })}
          </label>
          <Input
            id={id}
            inputMode="decimal"
            dir="ltr"
            autoComplete="off"
            value={typed}
            onChange={(event) => setTyped(amountText(event.target.value))}
            aria-describedby={suggested ? `${id}-hint` : undefined}
          />
          {!!suggested && (
            <p id={`${id}-hint`} className="text-sm text-muted-foreground">
              {m.balance_suggested({ amount: formatMoney(suggested, currency) })}
            </p>
          )}
        </div>
      }
      onSubmitted={onSubmitted}
      transferNote={m.pay_transfer_note()}
      onTransfer={(value, reference, file) =>
        balanceSource.reportTransfer(
          current!.pid,
          { amount: value, currency, reference, file },
          reportKey(`${value}:${currency}:${reference}:${file?.name ?? ''}:${file?.size ?? ''}`),
        )
      }
      onGateway={(gateway, value, confirming, signal) =>
        addThroughGateway(current!.pid, { gateway, amount: value, currency }, keyFor(value), m.panel_title(), {
          confirming,
          signal,
        })
      }
      onGatewayDone={onPaid}
    />
  )
}
