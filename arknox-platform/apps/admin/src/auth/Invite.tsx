import { useState } from 'react'
import { Link, Navigate, useLocation } from 'react-router'
import { Button } from '@/components/ui/button'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { LoadFailure } from '../components/states'
import { api } from '../data'
import { errorText } from '../labels'
import { m } from '../paraglide/messages'
import { useSession } from '../session'
import { useLoad } from '../useLoad'
import { AuthError, AuthLayout } from './AuthLayout'
import { PasswordField } from './PasswordField'
import { useSubmit } from './useSubmit'

export function Invite() {
  const token = useLocation().hash.slice(1)
  const { session, setSession } = useSession()
  const invite = useLoad(() => api.invite(token), token)
  const [name, setName] = useState('')
  const [password, setPassword] = useState('')
  const [accepted, setAccepted] = useState(false)
  const { busy, error, submit } = useSubmit(async () => {
    setSession(await api.acceptInvite(token, name, password))
    setAccepted(true)
  })

  if (session.step === 'setup' && (accepted || invite.error === 'invite_expired')) return <Navigate to="/two-factor/setup" replace />

  return (
    <AuthLayout title={m.invite_title()} description={invite.data && m.invite_description()}>
      {invite.error === 'invite_expired' ? (
        <>
          <p className="text-sm">{errorText.invite_expired()}</p>
          <Button variant="outline" render={<Link to="/sign-in" />}>
            {m.back_to_sign_in()}
          </Button>
        </>
      ) : invite.error ? (
        <LoadFailure error={invite.error} onRetry={invite.reload} className="p-0 md:p-0" />
      ) : !invite.data ? (
        <div className="flex flex-col gap-4">
          {[0, 1, 2].map((row) => (
            <Skeleton key={row} className="h-9" />
          ))}
        </div>
      ) : (
        <>
          <AuthError error={error} />
          <Form className="flex flex-col gap-4" onSubmit={submit}>
            <Field name="email">
              <FieldLabel>{m.email()}</FieldLabel>
              <Input readOnly dir="ltr" value={invite.data.email} className="bg-muted" />
            </Field>
            <Field name="name">
              <FieldLabel>{m.name()}</FieldLabel>
              <Input required autoComplete="name" autoFocus maxLength={100} value={name} onChange={(event) => setName(event.target.value)} />
              <FieldError match="valueMissing">{m.field_required()}</FieldError>
            </Field>
            <PasswordField label={m.new_password()} hint={m.password_hint()} isNew value={password} onValueChange={setPassword} />
            <Button type="submit" size="lg" className="w-full" loading={busy}>
              {m.continue_label()}
            </Button>
          </Form>
        </>
      )}
    </AuthLayout>
  )
}
