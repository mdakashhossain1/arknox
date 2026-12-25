import { useEffect, useState } from 'react'
import { Navigate, useLocation } from 'react-router'
import { Button } from '@/components/ui/button'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { api } from '../data'
import { m } from '../paraglide/messages'
import { useSession } from '../session'
import { AuthError, AuthLayout } from './AuthLayout'
import { BotCheck } from './BotCheck'
import { PasswordField } from './PasswordField'
import { useSubmit } from './useSubmit'

export function SignIn() {
  const { session, setSession } = useSession()
  const { state } = useLocation()
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [siteKey, setSiteKey] = useState<string | null>(null)
  const [token, setToken] = useState('')
  const [round, setRound] = useState(0)
  const { busy, error, submit } = useSubmit(async () => {
    try {
      setSession(await api.signIn(email, password, token || undefined))
    } catch (failed) {
      setRound((current) => current + 1)
      throw failed
    }
  })

  useEffect(() => {
    api.signInBotCheck().then(setSiteKey, () => {})
  }, [])

  if (session.step === 'code') return <Navigate to="/two-factor" state={state} replace />
  if (session.step === 'setup') return <Navigate to="/two-factor/setup" replace />
  if (session.step === 'ready') return <Navigate to={state?.from ?? '/'} replace />

  return (
    <AuthLayout title={m.sign_in_title()} description={m.sign_in_description()}>
      <AuthError error={error} />
      <Form className="flex flex-col gap-4" onSubmit={submit}>
        <Field name="email">
          <FieldLabel>{m.email()}</FieldLabel>
          <Input type="email" required autoComplete="username" autoFocus dir="ltr" value={email} onChange={(event) => setEmail(event.target.value)} />
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
          <FieldError match="typeMismatch">{m.email_invalid()}</FieldError>
        </Field>
        <PasswordField label={m.password()} hint={m.forgot_hint()} value={password} onValueChange={setPassword} />
        <BotCheck siteKey={siteKey} onToken={setToken} round={round} />
        <Button type="submit" size="lg" className="w-full" loading={busy}>
          {m.continue_label()}
        </Button>
      </Form>
    </AuthLayout>
  )
}
