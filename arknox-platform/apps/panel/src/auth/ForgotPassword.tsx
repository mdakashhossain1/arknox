import { MailOpen01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Form } from '@/components/ui/form'
import { api } from '../api'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { EmailField } from './fields'
import { BackLink, FormError, Screen, Status, SubmitButton } from './parts'

export function ForgotPassword() {
  const [sent, setSent] = useState(false)
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    await api('/auth/forgot', 'POST', fields)
    setSent(true)
  })

  if (sent) {
    return (
      <Status icon={MailOpen01Icon} title={m.check_email_title()} description={m.auth_reset_sent()}>
        <BackLink />
      </Status>
    )
  }

  return (
    <Screen title={m.auth_forgot_title()} description={m.auth_forgot_help()}>
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <EmailField busy={busy} />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.auth_sending()}>
          {m.auth_send_link()}
        </SubmitButton>
      </Form>
      <BackLink />
    </Screen>
  )
}
