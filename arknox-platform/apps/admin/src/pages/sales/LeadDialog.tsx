import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { CountryField } from '../../components/CountryField'
import { CurrencyField } from '../../components/CurrencyField'
import { Column, FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { MoneyField } from '../../components/MoneyField'
import { SelectField } from '../../components/SelectField'
import { TextField } from '../../components/TextField'
import { api, leadSources, type Lead, type LeadInput, type SalesClient } from '../../data'
import { leadSourceLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

type Props = { lead?: Lead; onClose: () => void; onSaved: (pid: string) => void }

export function LeadDialog({ lead, onClose, onSaved }: Props) {
  const [input, setInput] = useState<LeadInput>(() => ({
    pid: lead?.pid,
    title: lead?.title ?? '',
    source: lead?.source ?? 'website',
    tenderNumber: lead?.tenderNumber ?? '',
    contactName: lead?.contactName ?? '',
    email: lead?.email ?? '',
    phone: lead?.phone ?? '',
    country: lead?.country ?? '',
    value: lead?.value ?? 0,
    currency: lead?.currency || 'INR',
    clientPid: lead?.client?.pid,
  }))
  const set = (changes: Partial<LeadInput>) => setInput((current) => ({ ...current, ...changes }))
  const { data: defaults } = useLoad(api.salesDefaults, 'defaults')
  // A lead with quotations stays with their client.
  const bound = !!lead?.client && lead.quotations.length > 0
  const email = input.email.trim()
  const found = useLoad(() => (email.includes('@') ? api.findClient(email) : Promise.resolve(null)), email)
  const match = !bound && !found.loading && found.data && found.data.pid !== input.clientPid ? found.data : undefined
  const country = input.country || (defaults?.seller.country ?? '')
  const tendered = input.source === 'tender' || input.source === 'gem'

  const use = (client: SalesClient) =>
    set({
      clientPid: client.pid,
      contactName: client.contactName,
      phone: client.phone || input.phone,
      country: client.country,
    })

  return (
    <FormDialog
      wide
      title={lead ? m.lead_edit() : m.lead_add()}
      submitLabel={lead ? m.save() : m.lead_add()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => onSaved(await api.saveLead({ ...input, country, tenderNumber: tendered ? input.tenderNumber : '', title: input.title.trim() }))}
    >
      <Column>
        <TextField name="title" label={m.lead_title()} dir="auto" required pattern=".*\S.*" value={input.title} onValueChange={(title) => set({ title })} />
        <SelectField
          name="source"
          label={m.lead_source()}
          value={input.source}
          onValueChange={(source) => set({ source })}
          items={leadSources.map((value) => ({ value, label: leadSourceLabel[value]() }))}
        />
        {tendered && (
          <TextField name="tenderNumber" label={m.lead_tender_number()} dir="ltr" value={input.tenderNumber} onValueChange={(tenderNumber) => set({ tenderNumber })} />
        )}
        <div className="grid gap-4 sm:grid-cols-2">
          <MoneyField name="value" label={m.lead_value()} currency={input.currency} value={input.value} onValueChange={(value) => set({ value: value ?? 0 })} />
          <CurrencyField name="currency" label={m.currency()} value={input.currency} onValueChange={(currency) => set({ currency })} />
        </div>
      </Column>
      <Column>
        <TextField name="contactName" label={m.client_contact_name()} dir="auto" required value={input.contactName} onValueChange={(contactName) => set({ contactName })} />
        <TextField name="email" label={m.email()} type="email" dir="ltr" required value={input.email} onValueChange={(next) => set(bound ? { email: next } : { email: next, clientPid: undefined })} />
        {match && (
          <Alert variant="info">
            <Icon icon={InformationCircleIcon} />
            <AlertDescription className="flex flex-wrap items-center justify-between gap-2">
              <span>{m.lead_existing_client({ name: match.legalName })}</span>
              <Button size="sm" variant="outline" onClick={() => use(match)}>
                {m.lead_use_client()}
              </Button>
            </AlertDescription>
          </Alert>
        )}
        {input.clientPid && <p className="text-muted-foreground text-sm">{m.lead_linked_client()}</p>}
        <TextField name="phone" label={m.phone()} type="tel" dir="ltr" value={input.phone} onValueChange={(phone) => set({ phone })} />
        <CountryField name="country" label={m.country()} value={country} onValueChange={(next) => set({ country: next })} />
      </Column>
    </FormDialog>
  )
}
