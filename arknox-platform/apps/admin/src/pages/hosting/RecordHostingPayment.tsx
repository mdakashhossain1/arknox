import { useState } from 'react'
import { CurrencyField } from '../../components/CurrencyField'
import { DateField } from '../../components/DateField'
import { Column, FormDialog } from '../../components/FormDialog'
import { MethodName } from '../../components/MethodName'
import { MoneyField } from '../../components/MoneyField'
import { SelectField } from '../../components/SelectField'
import { TextField } from '../../components/TextField'
import { api, recordableMethods, type PaymentMethod } from '../../data'
import { allocate, balanceOf, charge, type HostingInvoice, type HostingSiteView } from '../../data/hosting'
import { today } from '../../data/projectMath'
import { formatExchange, formatMoney, formatMonth, formatRate } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

type Props = { site: HostingSiteView; invoice: HostingInvoice; onClose: () => void; onDone: () => void }

export function RecordHostingPayment({ site, invoice, onClose, onDone }: Props) {
  const [date, setDate] = useState<string | undefined>(today())
  const [method, setMethod] = useState<PaymentMethod>('bank_transfer')
  const [reference, setReference] = useState('')
  const [currency, setCurrency] = useState(site.clientCurrency)
  const [entered, setEntered] = useState<number | null>()
  const { data: rate, error, loading } = useLoad(() => api.exchangeRate(currency), currency)
  const owed = balanceOf(site, invoice)
  const computed = loading || error || !rate ? undefined : charge(owed, currency, rate, site.taxRate)
  const received = entered === undefined ? (computed?.total ?? null) : entered
  const outcome =
    computed && received ? allocate([{ year: invoice.year, month: invoice.month, amount: owed }], received, currency, rate!, site.taxRate) : undefined
  const needsReference = method !== 'cash'
  const local = (amount?: number) => (amount === undefined ? '—' : formatMoney(amount, currency))

  return (
    <FormDialog
      wide
      title={m.payment_record()}
      description={`${new URL(site.url).host} · ${formatMonth(invoice.year, invoice.month)} · ${formatMoney(owed, site.currency)}`}
      submitLabel={m.payment_record()}
      done={m.saved()}
      blocked={!date || !computed || !received || (needsReference && !reference.trim())}
      onClose={onClose}
      onSubmit={async () => {
        await api.recordHostingPayment(site.pid, {
          year: invoice.year,
          month: invoice.month,
          method,
          date: date!,
          reference: reference.trim(),
          currency,
          received: received!,
        })
        onDone()
      }}
    >
      <Column>
        <div className="grid gap-4 sm:grid-cols-2">
          <DateField label={m.column_date()} required value={date} onValueChange={setDate} max={today()} />
          <SelectField
            name="method"
            label={m.payment_method()}
            value={method}
            onValueChange={setMethod}
            items={recordableMethods.map((value) => ({ value, label: <MethodName method={value} /> }))}
          />
        </div>
        <CurrencyField
          name="charged_currency"
          label={m.payment_charged_currency()}
          value={currency}
          onValueChange={(next) => {
            setCurrency(next)
            setEntered(undefined)
          }}
        />
        <div className="flex flex-col gap-1 rounded-lg bg-muted px-3 py-2 text-sm" aria-live="polite">
          {[
            [m.amount_before_tax(), local(computed?.local)],
            [`${m.tax()} ${formatRate(site.taxRate)}`, local(computed?.tax)],
            [m.payment_charged(), local(computed?.total)],
          ].map(([label, value]) => (
            <p key={label} className="flex justify-between gap-4 last:font-semibold">
              <span>{label}</span>
              <span className="tabular-nums">{value}</span>
            </p>
          ))}
          {computed && <p className="text-muted-foreground text-xs">{formatExchange(rate!, site.currency, currency)}</p>}
          {error && <p className="text-destructive-foreground text-xs">{errorText[error]()}</p>}
          <p className="text-muted-foreground text-xs">{m.hosting_rate_note()}</p>
        </div>
      </Column>
      <Column>
        <MoneyField name="received" label={m.hosting_amount_received()} currency={currency} value={received} onValueChange={setEntered} />
        {!!outcome?.short && <p className="text-sm text-warning-foreground">{m.hosting_short_hint({ amount: formatMoney(outcome.short, currency) })}</p>}
        {!!outcome?.extra && <p className="text-muted-foreground text-sm">{m.balance_extra_hint({ amount: formatMoney(outcome.extra, currency) })}</p>}
        <TextField
          name="reference"
          label={needsReference ? m.hosting_reference_or_reason() : m.payment_reference()}
          dir="auto"
          autoComplete="off"
          required={needsReference}
          value={reference}
          onValueChange={setReference}
        />
      </Column>
    </FormDialog>
  )
}
