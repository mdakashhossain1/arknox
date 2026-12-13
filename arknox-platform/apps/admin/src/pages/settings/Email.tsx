import { MailSend01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Field, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../../auth/AuthLayout'
import { useSubmit } from '../../auth/useSubmit'
import { FormCard } from '../../components/FormCard'
import { Icon } from '../../components/Icon'
import { SecretField } from '../../components/SecretField'
import { Section } from '../../components/Section'
import { TextField } from '../../components/TextField'
import { api, type MailInput, type Settings } from '../../data'
import { m } from '../../paraglide/messages'
import { useStaff } from '../../session'
import { useCodeSave } from '../../useCodeSave'
import { useDraft } from '../../useDraft'

const encryptions = [
  { value: 'tls', label: 'STARTTLS' },
  { value: 'ssl', label: 'TLS / SSL' },
]

type Props = { settings: Settings; reload: () => void }

export function Email({ settings, reload }: Props) {
  const { password, ...stored } = settings.mail
  const { draft, dirty, set, commit } = useDraft<MailInput>(stored)

  const [ask, dialog] = useCodeSave()
  const save = () =>
    ask(async (code) => {
      await api.saveMail(draft, code)
      commit({ ...draft, password: undefined })
      reload()
    })

  return (
    <>
      <FormCard title={m.mail_title()} description={m.mail_description()} dirty={dirty} onSave={save}>
        <div className="grid items-start gap-5 sm:grid-cols-2">
          <TextField name="host" label={m.mail_host()} dir="ltr" required value={draft.host} onValueChange={(host) => set({ host })} />
          <div className="grid grid-cols-[6rem_1fr] items-start gap-3">
            <TextField
              name="port"
              label={m.mail_port()}
              type="number"
              min={1}
              max={65535}
              dir="ltr"
              required
              value={draft.port ? String(draft.port) : ''}
              onValueChange={(port) => set({ port: Number(port) })}
            />
            <Field name="encryption">
              <FieldLabel>{m.mail_encryption()}</FieldLabel>
              <Select items={encryptions} value={draft.encryption} onValueChange={(next) => set({ encryption: next as MailInput['encryption'] })}>
                <SelectTrigger className="min-w-0">
                  <SelectValue />
                </SelectTrigger>
                <SelectPopup alignItemWithTrigger={false}>
                  {encryptions.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                      {item.label}
                    </SelectItem>
                  ))}
                </SelectPopup>
              </Select>
            </Field>
          </div>
          <TextField
            name="username"
            label={m.mail_username()}
            dir="ltr"
            autoComplete="off"
            required
            value={draft.username}
            onValueChange={(username) => set({ username })}
          />
          <SecretField
            name="password"
            label={m.mail_password()}
            secret={password}
            value={draft.password}
            required={!password.set}
            onValueChange={(next) => set({ password: next })}
          />
          <TextField
            name="fromName"
            label={m.mail_from_name()}
            dir="auto"
            required
            value={draft.fromName}
            onValueChange={(fromName) => set({ fromName })}
          />
          <TextField
            name="fromAddress"
            label={m.mail_from_address()}
            type="email"
            dir="ltr"
            required
            value={draft.fromAddress}
            onValueChange={(fromAddress) => set({ fromAddress })}
          />
        </div>
      </FormCard>
      <TestEmail unsaved={dirty} />
      {dialog}
    </>
  )
}

function TestEmail({ unsaved }: { unsaved: boolean }) {
  const staff = useStaff()
  const [to, setTo] = useState(staff.email)
  const { busy, error, submit } = useSubmit(async () => {
    await api.sendTestEmail(to)
    toastManager.add({ type: 'success', title: m.mail_test_sent({ email: to }) })
  })

  return (
    <Section title={m.mail_test_title()} description={unsaved ? m.mail_test_unsaved() : m.mail_test_description()}>
      <CardPanel>
        <Form className="flex flex-col gap-4" onSubmit={submit}>
          <AuthError error={error} />
          <div className="flex flex-col items-start gap-3 sm:flex-row sm:items-end">
            <TextField
              name="to"
              label={m.mail_test_to()}
              type="email"
              dir="ltr"
              required
              className="w-full flex-1"
              value={to}
              onValueChange={setTo}
            />
            <Button type="submit" variant="outline" className="max-sm:w-full" loading={busy} disabled={unsaved}>
              <Icon icon={MailSend01Icon} />
              {m.mail_test_send()}
            </Button>
          </div>
        </Form>
      </CardPanel>
    </Section>
  )
}
