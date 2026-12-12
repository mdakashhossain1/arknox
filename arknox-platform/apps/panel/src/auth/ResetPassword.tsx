import { CheckmarkCircle02Icon, Unlink04Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { useLocation } from 'react-router'
import { Form } from '@/components/ui/form'
import { api, ApiError } from '../api'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { PasswordField } from './fields'
import { AuthLink, BackLink, FormError, Screen, Status, SubmitButton } from './parts'

export function ResetPassword() {
  // The token sits after '#', which browsers never send to servers or in Referer headers.
  const token = useLocation().hash.slice(1)
  return <ResetForm key={token} token={token} />
}

function ResetForm({ token }: { token: string }) {
  const [done, setDone] = useState(false)
  const [invalid, setInvalid] = useState(!token)
  const { busy, error, onSubmit } = useSubmit(async ({ password }) => {
    try {
      await api('/auth/reset', 'POST', { token, password })
      setDone(true)
    } catch (cause) {
      if (!(cause instanceof ApiError && cause.code === 'invalid_reset_token')) throw cause
      setInvalid(true)
    }
  })

  if (invalid) {
    return (
      <Status icon={Unlink04Icon} title={m.reset_invalid_title()} description={m.reset_invalid_text()}>
        <AuthLink to="/forgot-password">{m.reset_request_new()}</AuthLink>
      </Status>
    )
  }

  if (done) {
    return (
      <Status icon={CheckmarkCircle02Icon} title={m.reset_done_title()} description={m.reset_done()}>
        <AuthLink to="/login" reload>
          {m.auth_login()}
        </AuthLink>
      </Status>
    )
  }

  return (
    <Screen title={m.reset_heading()}>
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <PasswordField busy={busy} label={m.reset_new_password()} isNew />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.auth_saving()}>
          {m.reset_save()}
        </SubmitButton>
      </Form>
      <BackLink />
    </Screen>
  )
}
