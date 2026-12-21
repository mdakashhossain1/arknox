import { MailValidation01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { BotCheck } from '../platform/BotCheck'
import { withBotCheck } from '../platform/botCheckField'
import { api } from '../api'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { useSubmit } from '../useSubmit'
import { GoogleButton, GoogleNotice } from './Google'
import { EmailField, PasswordField, TextInput } from './fields'
import { AuthLink, FormError, Screen, Status, SubmitButton } from './parts'

export function Register() {
  const [done, setDone] = useState(false)
  const [round, setRound] = useState(0)
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const [body, headers] = withBotCheck(fields)
    try {
      // Account mail is written in the language the person signs up in.
      await api('/auth/register', 'POST', { ...body, language: getLocale() }, headers)
    } finally {
      setRound((last) => last + 1)
    }
    setDone(true)
  })

  if (done) {
    return (
      <Status icon={MailValidation01Icon} title={m.check_email_title()} description={m.auth_registered()}>
        <AuthLink to="/login">{m.auth_login()}</AuthLink>
      </Status>
    )
  }

  return (
    <Screen title={m.auth_register_title()}>
      <GoogleNotice />
      <GoogleButton intent="sign_up" />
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

function Agreement() {
  const links = {
    '[terms]': { href: siteLink('terms'), label: m.legal_terms() },
    '[privacy]': { href: siteLink('privacy'), label: m.legal_privacy() },
  }
  const parts = m.auth_agree({ terms: '[terms]', privacy: '[privacy]' }).split(/(\[terms\]|\[privacy\])/)

  return (
    <p className="text-sm text-muted-foreground">
      {parts.map((part) => {
        const link = links[part as keyof typeof links]
        return link ? (
          <a key={part} href={link.href} target="_blank" rel="noopener" className="underline underline-offset-4">
            {link.label}
          </a>
        ) : (
          part
        )
      })}
    </p>
  )
}
