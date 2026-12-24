import { useState } from 'react'
import { useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Label } from '@/components/ui/label'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { CurrencyField } from '../../components/CurrencyField'
import { DateField } from '../../components/DateField'
import { Column, FormDialog } from '../../components/FormDialog'
import { MethodName } from '../../components/MethodName'
import { MoneyField } from '../../components/MoneyField'
import { SelectField } from '../../components/SelectField'
import { ClientsFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { api, recordableMethods, referencedMethods, type Client, type PaymentMethod } from '../../data'
import { formatDueDate, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { useLoad } from '../../useLoad'

function monthsAfter(value: string, months: number) {
  const [year, month, day] = value.split('-').map(Number)
  const last = new Date(Date.UTC(year!, month! + months, 0)).getUTCDate()
  return new Date(Date.UTC(year!, month! - 1 + months, Math.min(day!, last))).toISOString().slice(0, 10)
}

function split(amount: number, count: number, first?: string) {
  const each = Math.floor(amount / count)
  return Array.from({ length: count }, (_, index) => ({
    title: m.instalment_numbered({ number: index + 1 }),
    amount: index === count - 1 ? amount - each * index : each,
    due: first && monthsAfter(first, index),
  }))
}

function matchesClient(client: Client | null, query: string) {
  const needle = query.trim().toLowerCase()
  return !!client && (client.name.toLowerCase().includes(needle) || client.email.toLowerCase().includes(needle))
}

export function NewProject({ onClose }: { onClose: () => void }) {
  const navigate = useNavigate()
  const { data: clients, error: clientsError, reload: reloadClients } = useLoad(api.clients, 'clients')
  const [client, setClient] = useState<Client | null>(null)
  const [adding, setAdding] = useState(false)
  const [added, setAdded] = useState({ name: '', email: '' })
  const [name, setName] = useState('')
  const [currency, setCurrency] = useState('INR')
  const [amount, setAmount] = useState<number | null>(null)
  const [withAdvance, setWithAdvance] = useState(false)
  const [advance, setAdvance] = useState<number | null>(null)
  const [method, setMethod] = useState<PaymentMethod>('bank_transfer')
  const [reference, setReference] = useState('')
  const [key] = useState(() => crypto.randomUUID())
  const [withSplit, setWithSplit] = useState(false)
  const [count, setCount] = useState<number | null>(2)
  const [first, setFirst] = useState<string>()

  const paidNow = withAdvance ? (advance ?? 0) : 0
  const rest = (amount ?? 0) - paidNow
  const tooMuch = !!amount && rest < 0
  const parts = withSplit && count && rest >= count ? split(rest, count, first) : []
  const needsReference = withAdvance && referencedMethods.includes(method)

  return (
    <FormDialog
      wide
      title={m.project_new()}
      description={m.project_new_hint()}
      submitLabel={m.project_create()}
      done={m.project_created()}
      blocked={!amount || tooMuch || (withAdvance && !advance) || (needsReference && !reference.trim()) || (withSplit && parts.length === 0)}
      onClose={onClose}
      onSubmit={async () => {
        const pid = await api.createProject(
          {
            client: adding ? added : { pid: client!.pid },
            name: name.trim(),
            currency,
            amount: amount!,
            advance: withAdvance
              ? { amount: advance!, method, title: m.instalment_advance(), reference: reference.trim() || undefined }
              : undefined,
            instalments: withSplit ? parts : undefined,
          },
          key,
        )
        void navigate(`/projects/${pid}`)
      }}
    >
      <Column>
        {adding ? (
          <div className="flex flex-col gap-4 rounded-xl border p-3">
            <TextField name="client_name" label={m.client_name()} required autoComplete="off" value={added.name} onValueChange={(value) => setAdded({ ...added, name: value })} />
            <TextField name="client_email" label={m.client_email()} type="email" dir="ltr" required autoComplete="off" value={added.email} onValueChange={(email) => setAdded({ ...added, email })} />
            <Button variant="link" className="self-start" onClick={() => setAdding(false)}>
              {m.client_choose_existing()}
            </Button>
          </div>
        ) : (
          <div className="flex flex-col items-start gap-2">
            <Field name="client" className="w-full">
              <FieldLabel>{m.column_client()}</FieldLabel>
              <Combobox items={clients ?? []} value={client} onValueChange={setClient} itemToStringLabel={(item: Client) => item.name} filter={matchesClient} required>
                <ComboboxInput placeholder={m.client_search()} />
                <ComboboxPopup>
                  <ComboboxEmpty>{m.no_match()}</ComboboxEmpty>
                  <ComboboxList>
                    {(item: Client) => (
                      <ComboboxItem key={item.pid} value={item}>
                        <span className="flex min-w-0 flex-col">
                          <span className="truncate">{item.name}</span>
                          <bdi dir="ltr" className="truncate text-muted-foreground text-xs rtl:text-end">
                            {item.email}
                          </bdi>
                        </span>
                      </ComboboxItem>
                    )}
                  </ComboboxList>
                </ComboboxPopup>
              </Combobox>
              <FieldError match="valueMissing">{m.field_required()}</FieldError>
              {clientsError && <ClientsFailure onRetry={reloadClients} />}
            </Field>
            <Button variant="link" onClick={() => setAdding(true)}>
              {m.client_add()}
            </Button>
          </div>
        )}
        <TextField name="name" label={m.project_name()} required pattern=".*\S.*" autoComplete="off" value={name} onValueChange={setName} />
        <div className="grid gap-4 sm:grid-cols-2">
          <MoneyField name="amount" label={m.amount_before_tax()} currency={currency} value={amount} onValueChange={setAmount} />
          <CurrencyField name="currency" label={m.currency()} value={currency} onValueChange={setCurrency} />
        </div>
      </Column>
      <Column>
        <Label className="flex items-center gap-2">
          <Checkbox checked={withAdvance} onCheckedChange={setWithAdvance} />
          {m.project_advance_received()}
        </Label>
        {withAdvance && (
          <div className="grid gap-4 sm:grid-cols-2">
            <MoneyField name="advance" label={m.instalment_advance()} currency={currency} value={advance} onValueChange={setAdvance} error={tooMuch ? m.error_over_pending() : undefined} />
            <SelectField name="method" label={m.payment_method()} value={method} onValueChange={setMethod} items={recordableMethods.map((value) => ({ value, label: <MethodName method={value} /> }))} />
            <div className="sm:col-span-2">
              <TextField
                name="reference"
                label={m.payment_reference()}
                autoComplete="off"
                dir="ltr"
                required={needsReference}
                hint={m.payment_reference_hint()}
                value={reference}
                onValueChange={setReference}
              />
            </div>
          </div>
        )}
        <Label className="flex items-center gap-2">
          <Checkbox checked={withSplit} onCheckedChange={setWithSplit} />
          {m.project_split()}
        </Label>
        {withSplit && (
          <div className="flex flex-col gap-3">
            <div className="grid gap-4 sm:grid-cols-2">
              <Field name="count">
                <FieldLabel>{m.instalment_count()}</FieldLabel>
                <NumberField min={2} max={12} value={count} onValueChange={setCount} locale={getLocale()}>
                  <NumberFieldGroup>
                    <NumberFieldInput className="text-start tabular-nums" />
                  </NumberFieldGroup>
                </NumberField>
              </Field>
              <DateField label={m.instalment_first_due()} value={first} onValueChange={setFirst} />
            </div>
            {parts.length > 0 && (
              <ul className="divide-y rounded-xl border text-sm" aria-live="polite">
                {parts.map((part) => (
                  <li key={part.title} className="flex items-center justify-between gap-3 px-3 py-1">
                    <span>{part.title}</span>
                    <span className="text-muted-foreground text-xs">{part.due && formatDueDate(part.due)}</span>
                    <bdi className="font-medium tabular-nums">{formatMoney(part.amount, currency)}</bdi>
                  </li>
                ))}
              </ul>
            )}
          </div>
        )}
      </Column>
    </FormDialog>
  )
}
