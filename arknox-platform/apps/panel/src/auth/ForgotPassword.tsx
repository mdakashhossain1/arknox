import { MailOpen01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Form } from '@/components/ui/form'
import { BotCheck } from '../platform/BotCheck'
import { withBotCheck } from '../platform/botCheckField'
import { api } from '../api'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { EmailField } from './fields'
import { BackLink, FormError, Screen, Status, SubmitButton } from './parts'

export function ForgotPassword() {
  const [sent, setSent] = useState(false)
  const [round, setRound] = useState(0)
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const [body, headers] = withBotCheck(fields)
    try {
      await api('/auth/forgot', 'POST', body, headers)
    } finally {
      setRound((last) => last + 1)
    }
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
        <BotCheck round={round} />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.auth_sending()}>
          {m.auth_send_link()}
        </SubmitButton>
      </Form>
      <BackLink />
    </Screen>
  )
}
