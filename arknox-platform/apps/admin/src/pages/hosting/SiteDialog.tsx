import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { FormDialog } from '../../components/FormDialog'
import { SecretField } from '../../components/SecretField'
import { TextField } from '../../components/TextField'
import { api, type Client } from '../../data'
import type { HostingSite, SiteConnection } from '../../data/hosting'
import { formatNumber } from '../../format'
import { connectionLabel, errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode, useLoad } from '../../useLoad'

type Props = { site?: HostingSite; onClose: () => void; onSaved: (pid: string) => void }
type Result = { ok: boolean; text: string }

const validUrl = (url: string) => URL.canParse(url) && new URL(url).protocol === 'https:'

export function SiteDialog({ site, onClose, onSaved }: Props) {
  const { data: clients } = useLoad(api.clients, 'clients')
  const [client, setClient] = useState<Client | null>(null)
  const [url, setUrl] = useState(site?.url ?? '')
  const [token, setToken] = useState<string>()
  const [testing, setTesting] = useState(false)
  const [result, setResult] = useState<Result>()

  const clientPid = site?.client.pid ?? client?.pid
  const moved = !!site && validUrl(url.trim()) && new URL(url.trim()).origin !== new URL(site.url).origin
  const secret = moved || !site ? { set: false } : site.token
  const hasToken = token ? true : secret.set && token === undefined

  async function test() {
    setTesting(true)
    setResult(undefined)
    try {
      const health = await api.testConnection({ pid: site?.pid, url: url.trim(), token })
      const status: SiteConnection = health.status
      setResult({ ok: status === 'healthy', text: m.hosting_test_result({ status: connectionLabel[status](), ms: formatNumber(health.pingMs) }) })
    } catch (error) {
      setResult({ ok: false, text: errorText[errorCode(error)]() })
    }
    setTesting(false)
  }

  return (
    <FormDialog
      title={site ? m.hosting_edit_connection() : m.hosting_add_site()}
      description={m.hosting_connection_hint()}
      submitLabel={site ? m.save() : m.hosting_add_site()}
      done={m.saved()}
      blocked={!clientPid || !validUrl(url.trim()) || !hasToken}
      onClose={onClose}
      onSubmit={async () => {
        onSaved(await api.saveSite({ pid: site?.pid, clientPid: clientPid!, url: url.trim(), token: token || undefined }))
      }}
    >
      {!site && (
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
        onValueChange={(next) => {
          setUrl(next)
          setResult(undefined)
        }}
      />
      <SecretField
        name="token"
        label={m.hosting_token()}
        secret={secret}
        value={token}
        required={!secret.set}
        onValueChange={(next) => {
          setToken(next)
          setResult(undefined)
        }}
      />
      {moved && <p className="text-sm text-warning-foreground">{m.hosting_token_again()}</p>}
      <div className="flex flex-wrap items-center gap-3">
        <Button variant="outline" loading={testing} disabled={!validUrl(url.trim()) || !hasToken} onClick={() => void test()}>
          {m.hosting_test()}
        </Button>
        <p role="status" className={result?.ok ? 'text-sm text-success-foreground' : 'text-destructive-foreground text-sm'}>
          {result?.text}
        </p>
      </div>
    </FormDialog>
  )
}
