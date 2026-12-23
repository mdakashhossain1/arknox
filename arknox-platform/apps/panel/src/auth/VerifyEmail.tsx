import { CheckmarkCircle02Icon, Unlink04Icon } from '@hugeicons/core-free-icons'
import { useEffect, useRef, useState } from 'react'
import { useLocation, useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText } from '../api'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { PasswordField } from './fields'
import { AuthLink, FormError, primaryButton, Screen, Status, SubmitButton } from './parts'

export function VerifyEmail() {
  const { hash, state } = useLocation()
  const navigate = useNavigate()
  const token = hash.slice(1)

  if ((state as { verified?: boolean } | null)?.verified) {
    return (
      <Status icon={CheckmarkCircle02Icon} title={m.step_email_done()} description={m.verify_done_text()}>
        <Onward />
      </Status>
    )
  }
  return (
    <Verification
      key={token}
      token={token}
      // The used token leaves the address and the browser's history; a refresh still says it worked.
      onVerified={() => void navigate('/verify-email', { replace: true, state: { verified: true } })}
    />
  )
}

const Onward = () => (
  <AuthLink to="/" reload>
    {m.continue_on()}
  </AuthLink>
)

type Problem = 'invalid' | 'sign_in_needed' | { failure: string }

function problemOf(cause: unknown): Problem {
  const code = cause instanceof ApiError ? cause.code : undefined
  if (code === 'invalid_verification_token') return 'invalid'
  return code === 'sign_in_needed' ? code : { failure: errorText(cause) }
}

const verify = (token: string, password?: string) => api('/auth/verify', 'POST', { token, password })

type Props = { token: string; onVerified: () => void }

function Verification({ token, onVerified }: Props) {
  const [problem, setProblem] = useState<Problem | undefined>(token ? undefined : 'invalid')
  const [attempt, setAttempt] = useState(0)
  const request = useRef<Promise<unknown>>(undefined)
  const done = useRef(onVerified)

  useEffect(() => {
    if (!token) return
    let live = true
    request.current ??= verify(token)
    request.current.then(
      () => live && done.current(),
      (cause) => live && setProblem(problemOf(cause)),
    )
    return () => {
      live = false
    }
  }, [token, attempt])

  if (problem === 'invalid') {
    return (
      <Status icon={Unlink04Icon} title={m.reset_invalid_title()} description={m.verify_invalid_text()}>
        <Onward />
      </Status>
    )
  }

  if (problem === 'sign_in_needed') {
    return <ConfirmPassword token={token} onVerified={onVerified} onInvalid={() => setProblem('invalid')} />
  }

  return (
    <Screen title={m.step_email()}>
      {!problem ? (
        <div role="status" aria-label={m.loading()} className="grid place-items-center py-6">
          <Spinner className="size-8 text-muted-foreground" />
        </div>
      ) : (
        <>
          <FormError error={problem.failure} />
          <Button
            className={primaryButton}
            onClick={() => {
              request.current = undefined
              setProblem(undefined)
              setAttempt(attempt + 1)
            }}
          >
            {m.retry()}
          </Button>
        </>
      )}
    </Screen>
  )
}

/** Opened without the account's own session: its password shows the address and the account belong together. */
function ConfirmPassword({ token, onVerified, onInvalid }: Props & { onInvalid: () => void }) {
  const [wrong, setWrong] = useState('')
  const { busy, error, onSubmit } = useSubmit(
    async ({ password }) => {
      try {
        await verify(token, password)
        onVerified()
      } catch (cause) {
        const code = cause instanceof ApiError ? cause.code : undefined
        if (code === 'wrong_password') setWrong(m.verify_wrong_password())
        else if (code === 'invalid_verification_token') onInvalid()
        else throw cause
      }
    },
    { reset: false },
  )

  return (
    <Screen title={m.step_email()} description={m.verify_password_text()}>
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <PasswordField
          busy={busy}
          label={m.field_password()}
          error={wrong}
          onEdit={() => wrong && setWrong('')}
          aside={<AuthLink to="/forgot-password">{m.auth_forgot_link()}</AuthLink>}
        />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.verify_checking()}>
          {m.verify_confirm()}
        </SubmitButton>
      </Form>
    </Screen>
  )
}
