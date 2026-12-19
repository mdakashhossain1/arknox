import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import { CountryField } from '../../components/CountryField'
import { Column, FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { StateField } from '../../components/StateField'
import { TextField } from '../../components/TextField'
import { api, type SalesClient, type SalesClientInput } from '../../data'
import { gstinPattern } from '../../data/salesMath'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

type Props = {
  client?: SalesClient
  initial?: Partial<SalesClientInput>
  onClose: () => void
  onSaved: (pid: string) => void
}

export function ClientDialog({ client, initial, onClose, onSaved }: Props) {
  const [input, setInput] = useState<SalesClientInput>(() => ({
    pid: client?.pid,
    legalName: client?.legalName ?? '',
    contactName: client?.contactName ?? initial?.contactName ?? '',
    email: client?.email ?? initial?.email ?? '',
    phone: client?.phone ?? initial?.phone ?? '',
    country: client?.country ?? initial?.country ?? '',
    state: client?.state ?? '',
    taxId: client?.taxId ?? '',
    address: client?.address ?? '',
  }))
  const set = (changes: Partial<SalesClientInput>) => setInput((current) => ({ ...current, ...changes }))
  const email = input.email.trim()
  const found = useLoad(() => (email.includes('@') && !client?.account ? api.findClient(email) : Promise.resolve(null)), email)
  const taken = !found.loading && found.data && found.data.pid !== client?.pid ? found.data : undefined
  const india = input.country === 'IN'
  const badGstin = india && !!input.taxId && !gstinPattern.test(input.taxId)

  return (
    <FormDialog
      wide
      title={client ? m.client_edit() : m.client_add_title()}
      submitLabel={client ? m.save() : m.client_add_title()}
      done={m.saved()}
      blocked={!!taken || badGstin}
      onClose={onClose}
      onSubmit={async () => onSaved(await api.saveSalesClient({ ...input, legalName: input.legalName.trim() }))}
    >
      <Column>
        <TextField name="legalName" label={m.client_legal_name()} dir="auto" required pattern=".*\S.*" value={input.legalName} onValueChange={(legalName) => set({ legalName })} />
        <TextField name="contactName" label={m.client_contact_name()} dir="auto" required value={input.contactName} onValueChange={(contactName) => set({ contactName })} />
        <TextField
          name="email"
          label={m.email()}
          type="email"
          dir="ltr"
          required
          readOnly={client?.account}
          hint={client?.account ? m.client_email_owner() : undefined}
          value={input.email}
          onValueChange={(next) => set({ email: next })}
        />
        {taken && (
          <Alert variant="warning">
            <Icon icon={InformationCircleIcon} />
            <AlertDescription>
              <span>{m.client_email_used({ name: taken.legalName })}</span>
              <Link to={`/clients/${taken.pid}`} className="font-medium text-foreground underline" onClick={onClose}>
                {m.client_open()}
              </Link>
            </AlertDescription>
          </Alert>
        )}
        <TextField name="phone" label={m.phone()} type="tel" dir="ltr" value={input.phone} onValueChange={(phone) => set({ phone })} />
      </Column>
      <Column>
        <CountryField name="country" label={m.country()} value={input.country} onValueChange={(country) => set({ country, state: '' })} />
        <StateField country={input.country} value={input.state} onValueChange={(state) => set({ state })} />
        <Field name="taxId" invalid={badGstin}>
          <FieldLabel>{india ? m.gstin() : m.tax_id()}</FieldLabel>
          <Input dir="ltr" value={input.taxId} onChange={(event) => set({ taxId: event.target.value.toUpperCase().trim() })} />
          {badGstin && <FieldError match>{m.gstin_invalid()}</FieldError>}
        </Field>
        <Field name="address">
          <FieldLabel>{m.address()}</FieldLabel>
          <Textarea dir="auto" rows={3} value={input.address} onChange={(event) => set({ address: event.target.value })} />
        </Field>
      </Column>
    </FormDialog>
  )
}
