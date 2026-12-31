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
      {providers.map((provider) => (
        <ProviderCard key={provider.id} {...props} {...provider} />
      ))}
      <BotCheckCard {...props} />
    </>
  )
}

const providers = [
  { id: 'google', name: 'Google', secretNeeded: true, description: m.oauth_description_google },
  { id: 'github', name: 'GitHub', secretNeeded: true, description: m.oauth_description_github },
  { id: 'claude', name: 'Claude', secretNeeded: false, description: m.oauth_description_claude },
  { id: 'chatgpt', name: 'ChatGPT', secretNeeded: false, description: m.oauth_description_chatgpt },
] as const

function ProviderCard({ id, name, secretNeeded, description, settings, reload }: Props & (typeof providers)[number]) {
  const { clientSecret, configured, redirectUri, ...stored } = settings[id]
  const { draft, dirty, set, commit } = useDraft<{ on: boolean; clientId: string; clientSecret?: string }>(stored)

  const [ask, dialog] = useCodeSave()
  const save = () =>
    ask(async (code) => {
      await api.saveSignIn(id, draft, code)
      commit({ ...draft, clientSecret: undefined }, draft)
      reload()
    })

  return (
    <>
      <FormCard
        title={
          <span className="flex flex-wrap items-center gap-2">
            {m.oauth_title({ provider: name })}
            <Badge variant={configured ? 'success' : 'secondary'}>{configured ? m.bot_configured() : m.bot_not_configured()}</Badge>
          </span>
        }
        description={description()}
        dirty={dirty}
        onSave={save}
      >
        <Field name={id}>
          <FieldLabel>
            <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
            {m.oauth_switch({ provider: name })}
          </FieldLabel>
        </Field>
        <TextField
          name="clientId"
          label={m.oauth_client_id()}
          dir="ltr"
          autoComplete="off"
          required={draft.on}
          pattern="[A-Za-z0-9._\-]*"
          value={draft.clientId}
          onValueChange={(clientId) => set({ clientId })}
        />
        <TextField
          name="redirectUri"
          label={m.oauth_redirect_uri()}
          hint={m.oauth_redirect_uri_hint({ provider: name })}
          dir="ltr"
          readOnly
          value={redirectUri}
        />
        <SecretField
          name="clientSecret"
          label={m.oauth_client_secret()}
          hint={secretNeeded ? undefined : m.oauth_client_secret_optional()}
          secret={clientSecret}
          value={draft.clientSecret}
          required={secretNeeded && draft.on && !clientSecret.set}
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
