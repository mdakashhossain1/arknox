import { useState } from 'react'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { BotCheck } from '../platform/BotCheck'
import { withBotCheck } from '../platform/botCheckField'
import { api, type User } from '../api'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { useSubmit } from '../useSubmit'
import { CheckEmail } from './CheckEmail'
import { ProviderButtons, ProviderNotice } from './OAuth'
import { EmailField, PasswordField, TextInput } from './fields'
import { Agreement, AuthLink, FormError, Screen, SubmitButton } from './parts'

export function Register({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const [sentTo, setSentTo] = useState('')
  const [round, setRound] = useState(0)
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const [body, headers] = withBotCheck(fields)
    try {
      // Account mail is written in the language the person signs up in.
      await api('/auth/register', 'POST', { ...body, language: getLocale() }, headers)
    } finally {
      setRound((last) => last + 1)
    }
    setSentTo(fields.email)
  })

  if (sentTo) return <CheckEmail email={sentTo} onChange={() => setSentTo('')} />

  return (
    <Screen title={m.auth_register_title()}>
      <ProviderNotice />
      <ProviderButtons intent="sign_up" onSignedIn={onSignedIn} />
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <Field name="name">
          <FieldLabel>{m.field_name()}</FieldLabel>
          <TextInput required readOnly={busy} minLength={2} maxLength={100} autoComplete="name" />
          <FieldError match="valueMissing">{m.validation_required()}</FieldError>
          <FieldError match="tooShort">{m.validation_name()}</FieldError>
        </Field>
        <EmailField busy={busy} />
        <PasswordField busy={busy} label={m.field_password()} isNew />
        <BotCheck round={round} />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.auth_creating()}>
          {m.auth_register()}
        </SubmitButton>
      </Form>
      <div className="-mt-3 flex flex-col gap-4 text-center">
        <Agreement />
        <p className="text-muted-foreground">
          {m.auth_have_account()} <AuthLink to="/login">{m.auth_login()}</AuthLink>
        </p>
      </div>
    </Screen>
  )
}
