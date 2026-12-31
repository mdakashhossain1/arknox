import { useState } from 'react'
import { Form } from '@/components/ui/form'
import { BotCheck } from '../platform/BotCheck'
import { withBotCheck } from '../platform/botCheckField'
import { api, type User } from '../api'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { ProviderButtons, ProviderNotice } from './OAuth'
import { EmailField, PasswordField } from './fields'
import { AuthLink, FormError, Screen, SubmitButton } from './parts'

export function SignIn({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const [round, setRound] = useState(0)
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const [body, headers] = withBotCheck(fields)
    try {
      onSignedIn(await api<User>('/auth/login', 'POST', body, headers))
    } finally {
      setRound((last) => last + 1)
    }
  })

  return (
    <Screen title={m.auth_login_title()}>
      <ProviderNotice />
      <ProviderButtons intent="sign_in" onSignedIn={onSignedIn} />
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <EmailField busy={busy} />
        <PasswordField
          busy={busy}
          label={m.field_password()}
          aside={<AuthLink to="/forgot-password">{m.auth_forgot_link()}</AuthLink>}
        />
        <BotCheck round={round} />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.auth_signing_in()}>
          {m.auth_login()}
        </SubmitButton>
      </Form>
      <p className="text-center text-muted-foreground">
        {m.auth_new_here()} <AuthLink to="/register">{m.auth_register()}</AuthLink>
      </p>
    </Screen>
  )
}
