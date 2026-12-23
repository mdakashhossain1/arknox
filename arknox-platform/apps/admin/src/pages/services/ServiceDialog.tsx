import { useState } from 'react'
import { useNavigate } from 'react-router'
import { Checkbox } from '@/components/ui/checkbox'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Label } from '@/components/ui/label'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { CurrencyField } from '../../components/CurrencyField'
import { DateField } from '../../components/DateField'
import { FormDialog } from '../../components/FormDialog'
import { MoneyField } from '../../components/MoneyField'
import { ClientsFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { api, type Client } from '../../data'
import { billingDayOf, servicesApi, type Service } from '../../data/services'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { useLoad } from '../../useLoad'

function DayField({ value, onValueChange }: { value: number | null; onValueChange: (value: number | null) => void }) {
  return (
    <Field name="billingDay">
      <FieldLabel>{m.service_billing_day()}</FieldLabel>
      <NumberField required min={1} max={28} step={1} value={value} onValueChange={onValueChange} locale={getLocale()}>
        <NumberFieldGroup>
          <NumberFieldInput className="text-start tabular-nums" />
        </NumberFieldGroup>
      </NumberField>
      <FieldDescription>{m.service_billing_day_hint()}</FieldDescription>
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
    </Field>
  )
}

/** A new monthly service for a client; the client may be fixed when opened from their page. */
export function NewServiceDialog({ onClose, client: fixed }: { onClose: () => void; client?: Client }) {
  const navigate = useNavigate()
  const { data: clients, error: clientsError, reload: reloadClients } = useLoad(api.clients, 'clients')
  // The service starts today as the server counts it, until another day is chosen.
  const { data: defaults } = useLoad(api.salesDefaults, 'defaults')
  const [client, setClient] = useState<Client | null>(fixed ?? null)
  const [name, setName] = useState<string>(m.service_default_name())
  const [currency, setCurrency] = useState('INR')
  const [amount, setAmount] = useState<number | null>(null)
  const [chosenStart, setStartsOn] = useState<string>()
  const [chosenDay, setDay] = useState<number | null>()
  const startsOn = chosenStart ?? defaults?.today
  const day = chosenDay === undefined ? (startsOn ? billingDayOf(startsOn) : null) : chosenDay
  const [key] = useState(() => crypto.randomUUID())

  return (
    <FormDialog
      title={m.service_new()}
      description={m.service_new_hint()}
      submitLabel={m.service_create()}
      done={m.service_created()}
      blocked={!client || !amount || !startsOn || !day}
      onClose={onClose}
      onSubmit={async () => {
        const pid = await servicesApi.createService(
          { clientPid: client!.pid, name: name.trim(), currency, monthlyAmount: amount!, startsOn: startsOn!, billingDay: day! },
          key,
        )
        void navigate(`/services/${pid}`)
      }}
    >
      {!fixed && (
        <Field name="client">
          <FieldLabel>{m.column_client()}</FieldLabel>
          <Combobox items={clients ?? []} value={client} onValueChange={setClient} itemToStringLabel={(item: Client) => item.name} required>
            <ComboboxInput placeholder={m.client_search()} />
            <ComboboxPopup>
              <ComboboxEmpty>{m.no_match()}</ComboboxEmpty>
              <ComboboxList>
                {(item: Client) => (
                  <ComboboxItem key={item.pid} value={item}>
                    {item.name}
                  </ComboboxItem>
                )}
              </ComboboxList>
            </ComboboxPopup>
          </Combobox>
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
          {clientsError && <ClientsFailure onRetry={reloadClients} />}
        </Field>
      )}
      <TextField name="name" label={m.service_name()} required pattern=".*\S.*" autoComplete="off" value={name} onValueChange={setName} />
      <div className="grid gap-4 sm:grid-cols-2">
        <MoneyField name="amount" label={m.service_monthly_before_tax()} currency={currency} value={amount} onValueChange={setAmount} />
        <CurrencyField name="currency" label={m.currency()} value={currency} onValueChange={setCurrency} />
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <DateField
          label={m.service_starts_on()}
          required
          value={startsOn}
          onValueChange={(value) => {
            setStartsOn(value)
            if (value) setDay(billingDayOf(value))
          }}
        />
        <DayField value={day} onValueChange={setDay} />
      </div>
    </FormDialog>
  )
}

export function EditServiceDialog({ service, onClose, onSaved }: { service: Service; onClose: () => void; onSaved: () => void }) {
  const [name, setName] = useState(service.name)
  const [amount, setAmount] = useState<number | null>(service.monthlyAmount)
  const [day, setDay] = useState<number | null>(service.billingDay)
  const open = service.bills.find((bill) => bill.status === 'open' && bill.paid === 0)
  const [applyToOpen, setApplyToOpen] = useState(false)

  return (
    <FormDialog
      title={m.service_edit()}
      description={m.service_edit_hint()}
      submitLabel={m.save()}
      done={m.service_saved()}
      blocked={!amount || !day}
      onClose={onClose}
      onSubmit={async () => {
        await servicesApi.saveService(service.pid, {
          name: name.trim(),
          monthlyAmount: amount!,
          billingDay: day!,
          applyToOpenBill: !!open && applyToOpen && amount !== service.monthlyAmount,
        })
        onSaved()
      }}
    >
      <TextField name="name" label={m.service_name()} required pattern=".*\S.*" autoComplete="off" value={name} onValueChange={setName} />
      <div className="grid gap-4 sm:grid-cols-2">
        <MoneyField name="amount" label={m.service_monthly_before_tax()} currency={service.currency} value={amount} onValueChange={setAmount} />
        <DayField value={day} onValueChange={setDay} />
      </div>
      {open && amount !== service.monthlyAmount && (
        <Label className="flex items-start gap-2">
          <Checkbox checked={applyToOpen} onCheckedChange={setApplyToOpen} />
          <span className="flex flex-col gap-1">
            {m.service_apply_to_open()}
            <span className="font-normal text-muted-foreground text-sm">{m.service_apply_to_open_hint()}</span>
          </span>
        </Label>
      )}
    </FormDialog>
  )
}
