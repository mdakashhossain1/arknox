import { useState } from 'react'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { CodeInput } from '../components/CodeInput'
import { CurrencyField } from '../components/CurrencyField'
import { Column, FormDialog } from '../components/FormDialog'
import { MoneyField } from '../components/MoneyField'
import { SelectField } from '../components/SelectField'
import { api } from '../data'
import type { BalanceChange, Money } from '../data/balance'
import { supportedCurrencies } from '../data/rates'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { reasonGiven, reasonLimit, reasonToSend } from '../reason'

type Props = { clientPid: string; kind: BalanceChange['kind']; balances: Money[]; onClose: () => void; onDone: () => void }

export function BalanceChangeDialog({ clientPid, kind, balances, onClose, onDone }: Props) {
  const refund = kind === 'refund'
  const held = balances.filter((item) => item.amount > 0)
  const [currency, setCurrency] = useState((refund ? held : balances)[0]?.currency ?? 'USD')
  const [direction, setDirection] = useState<'add' | 'deduct'>('add')
  const [amount, setAmount] = useState<number | null>(null)
  const [reason, setReason] = useState('')
  const [code, setCode] = useState('')
  const [key] = useState(() => crypto.randomUUID())
  const [codes] = useState(() => [...new Set([...supportedCurrencies, ...balances.map((item) => item.currency)])])
  const available = balances.find((item) => item.currency === currency)?.amount ?? 0
  const takes = refund || direction === 'deduct'
  const tooMuch = takes && !!amount && amount > available

  return (
    <FormDialog
      wide
      title={refund ? m.balance_refund() : m.balance_adjust()}
      description={refund ? m.balance_refund_hint() : m.balance_adjust_hint()}
      submitLabel={refund ? m.balance_refund() : m.balance_adjust()}
      done={m.balance_changed()}
      destructive={takes}
      blocked={!amount || tooMuch || !reasonGiven(reason) || code.length < 6}
      onClose={onClose}
      onSubmit={async () => {
        await api.changeBalance(clientPid, { kind, currency, amount: takes && !refund ? -amount! : amount!, reason: reasonToSend(reason), code }, key)
        onDone()
      }}
    >
      <Column>
        {refund ? (
          <SelectField
            name="currency"
            label={m.balance_currency()}
            value={currency}
            onValueChange={setCurrency}
            items={held.map((item) => ({ value: item.currency, label: item.currency }))}
          />
        ) : (
          <>
            <SelectField
              name="direction"
              label={m.balance_direction()}
              value={direction}
              onValueChange={setDirection}
              items={[
                { value: 'add', label: m.balance_add() },
                { value: 'deduct', label: m.balance_deduct() },
              ]}
            />
            <CurrencyField name="currency" label={m.balance_currency()} value={currency} onValueChange={setCurrency} codes={codes} />
          </>
        )}
        <MoneyField
          name="amount"
          label={m.column_amount()}
          currency={currency}
          value={amount}
          onValueChange={setAmount}
          hint={`${m.balance_available()}: ${formatMoney(available, currency)}`}
          error={tooMuch ? m.error_insufficient_balance() : undefined}
        />
      </Column>
      <Column>
        <Field name="reason">
          <FieldLabel>{m.reason_label()}</FieldLabel>
          <Textarea required minLength={3} maxLength={reasonLimit} dir="auto" value={reason} onChange={(event) => setReason(event.target.value)} />
          <FieldError match="valueMissing">{m.reason_required()}</FieldError>
          <FieldError match="tooShort">{m.reason_required()}</FieldError>
        </Field>
        <CodeInput label={m.your_code()} value={code} onChange={setCode} />
      </Column>
    </FormDialog>
  )
}
