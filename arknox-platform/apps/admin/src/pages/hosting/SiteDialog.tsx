import { useState } from 'react'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Switch } from '@/components/ui/switch'
import { CurrencyField } from '../../components/CurrencyField'
import { FormDialog } from '../../components/FormDialog'
import { SecretField } from '../../components/SecretField'
import { TextField } from '../../components/TextField'
import { api, type Client } from '../../data'
import { hostingApi, type HostingSite } from '../../data/hosting'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

type Props = { site?: HostingSite; client?: Client; onClose: () => void; onSaved: (pid: string) => void }

const validUrl = (url: string) => URL.canParse(url) && new URL(url).protocol === 'https:'

export function SiteDialog({ site, client: preset, onClose, onSaved }: Props) {
  const { data: clients } = useLoad(api.clients, 'clients')
  const [client, setClient] = useState<Client | null>(preset ?? null)
  const [name, setName] = useState(site?.name ?? '')
  const [url, setUrl] = useState(site?.url ?? '')
  const [secret, setSecret] = useState<string>()
  const [currency, setCurrency] = useState(site?.currency ?? 'INR')
  const [billed, setBilled] = useState(site ? site.status === 'active' : true)

  const moved = !!site && validUrl(url.trim()) && new URL(url.trim()).origin !== new URL(site.url).origin
  const stored = !!site && !moved
  const hasSecret = secret ? true : stored && secret === undefined

  return (
    <FormDialog
      title={site ? m.hosting_edit_connection() : m.hosting_add_site()}
      description={m.hosting_connection_hint()}
      submitLabel={site ? m.save() : m.hosting_add_site()}
      done={m.saved()}
      blocked={!client || !name.trim() || !validUrl(url.trim()) || !hasSecret}
      onClose={onClose}
      onSubmit={async () => {
        if (site) {
          await hostingApi.saveSite(site.pid, {
            name: name.trim(),
            monitorUrl: url.trim(),
            status: billed ? 'active' : 'paused',
            secret: secret || undefined,
          })
          onSaved(site.pid)
        } else {
          onSaved(await hostingApi.assignSite({ clientPid: client!.pid, name: name.trim(), monitorUrl: url.trim(), secret: secret!, currency }))
        }
      }}
    >
      {!site && !preset && (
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
        </Field>
      )}
      <TextField name="name" label={m.hosting_site_name()} required autoComplete="off" value={name} onValueChange={setName} />
      <TextField
        name="url"
        label={m.hosting_url()}
        type="url"
        dir="ltr"
        required
        pattern="https://.+"
        placeholder="https://"
        autoComplete="off"
        hint={m.hosting_url_hint()}
        value={url}
        onValueChange={setUrl}
      />
      <SecretField
        name="token"
        label={m.hosting_token()}
        secret={{ set: stored }}
        value={secret}
        required={!stored}
        onValueChange={setSecret}
      />
      {moved && <p className="text-sm text-warning-foreground">{m.hosting_token_again()}</p>}
      {!site && <CurrencyField name="currency" label={m.currency()} value={currency} onValueChange={setCurrency} />}
      {site && (
        <label className="flex items-center justify-between gap-3 text-sm">
          {m.hosting_active()}
          <Switch checked={billed} onCheckedChange={setBilled} />
        </label>
      )}
    </FormDialog>
  )
}
