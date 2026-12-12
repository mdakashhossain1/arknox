import { Form } from '@/components/ui/form'
import { api, type User } from '../api'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { EmailField, PasswordField } from './fields'
import { AuthLink, FormError, Screen, SubmitButton } from './parts'

export function SignIn({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    onSignedIn(await api<User>('/auth/login', 'POST', fields))
  })

  return (
    <Screen title={m.auth_login_title()}>
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <EmailField busy={busy} />
        <PasswordField
          busy={busy}
          label={m.field_password()}
          aside={<AuthLink to="/forgot-password">{m.auth_forgot_link()}</AuthLink>}
        />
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
