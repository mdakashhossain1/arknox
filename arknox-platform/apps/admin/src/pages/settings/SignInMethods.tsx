import { Badge } from '@/components/ui/badge'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Switch } from '@/components/ui/switch'
import { FormCard } from '../../components/FormCard'
import { SecretField } from '../../components/SecretField'
import { TextField } from '../../components/TextField'
import { useCodeSave } from '../../useCodeSave'
import { api, type Settings } from '../../data'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'

type Props = { settings: Settings; reload: () => void }

export function SignInMethods(props: Props) {
  return (
    <>
      <Google {...props} />
      <BotCheckCard {...props} />
    </>
  )
}

function Google({ settings, reload }: Props) {
  const { clientSecret, configured, redirectUri, ...stored } = settings.google
  const { draft, dirty, set, commit } = useDraft<{ on: boolean; clientId: string; clientSecret?: string }>(stored)

  const [ask, dialog] = useCodeSave()
  const save = () =>
    ask(async (code) => {
      await api.saveGoogle(draft, code)
      commit({ ...draft, clientSecret: undefined }, draft)
      reload()
    })

  return (
    <>
      <FormCard
        title={
          <span className="flex flex-wrap items-center gap-2">
            {m.google_title()}
            <Badge variant={configured ? 'success' : 'secondary'}>{configured ? m.bot_configured() : m.bot_not_configured()}</Badge>
          </span>
        }
        description={m.google_description()}
        dirty={dirty}
        onSave={save}
      >
        <Field name="google">
          <FieldLabel>
            <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
            {m.google_switch()}
          </FieldLabel>
        </Field>
        <TextField
          name="clientId"
          label={m.google_client_id()}
          dir="ltr"
          autoComplete="off"
          required={draft.on}
          pattern="[A-Za-z0-9._\-]*"
          value={draft.clientId}
          onValueChange={(clientId) => set({ clientId })}
        />
        <TextField
          name="redirectUri"
          label={m.google_redirect_uri()}
          hint={m.google_redirect_uri_hint()}
          dir="ltr"
          readOnly
          value={redirectUri}
        />
        <SecretField
          name="clientSecret"
          label={m.google_client_secret()}
          secret={clientSecret}
          value={draft.clientSecret}
          required={draft.on && !clientSecret.set}
          onValueChange={(next) => set({ clientSecret: next })}
        />
      </FormCard>
      {dialog}
    </>
  )
}

function BotCheckCard({ settings, reload }: Props) {
  const { secretKey, configured, ...stored } = settings.botCheck
  const { draft, dirty, set, commit } = useDraft<{ required: boolean; staffRequired: boolean; siteKey: string; secretKey?: string }>(stored)

  const [ask, dialog] = useCodeSave()
  const save = () =>
    ask(async (code) => {
      await api.saveBotCheck(draft, code)
      commit({ ...draft, secretKey: undefined }, draft)
      reload()
    })

  return (
    <>
      <FormCard
        title={
          <span className="flex flex-wrap items-center gap-2">
            {m.bot_title()}
            <Badge variant={configured ? 'success' : 'secondary'}>{configured ? m.bot_configured() : m.bot_not_configured()}</Badge>
          </span>
        }
        description={m.bot_description()}
        dirty={dirty}
        onSave={save}
      >
        <Field name="required">
          <FieldLabel>
            <Switch checked={draft.required} onCheckedChange={(required) => set({ required })} />
            {m.bot_switch()}
          </FieldLabel>
        </Field>
        <Field name="staffRequired">
          <FieldLabel>
            <Switch checked={draft.staffRequired} onCheckedChange={(staffRequired) => set({ staffRequired })} />
            {m.bot_staff_switch()}
          </FieldLabel>
          <FieldDescription>{m.bot_staff_hint()}</FieldDescription>
        </Field>
        <TextField
          name="siteKey"
          label={m.bot_site_key()}
          dir="ltr"
          autoComplete="off"
          required={draft.required || draft.staffRequired}
          pattern="[A-Za-z0-9_\-]*"
          value={draft.siteKey}
          onValueChange={(siteKey) => set({ siteKey })}
        />
        <SecretField
          name="secretKey"
          label={m.bot_secret_key()}
          secret={secretKey}
          value={draft.secretKey}
          required={(draft.required || draft.staffRequired) && !secretKey.set}
          onValueChange={(next) => set({ secretKey: next })}
        />
      </FormCard>
      {dialog}
    </>
  )
}
