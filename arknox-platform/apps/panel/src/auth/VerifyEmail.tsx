import { CheckmarkCircle02Icon, Unlink04Icon } from '@hugeicons/core-free-icons'
import { useEffect, useRef, useState } from 'react'
import { useLocation } from 'react-router'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText } from '../api'
import { m } from '../paraglide/messages'
import { AuthLink, FormError, primaryButton, Screen, Status } from './parts'

export function VerifyEmail() {
  const token = useLocation().hash.slice(1)
  return <Verification key={token} token={token} />
}

type State = 'checking' | 'verified' | 'invalid' | { failure: string }

function Verification({ token }: { token: string }) {
  const [state, setState] = useState<State>(token ? 'checking' : 'invalid')
  const [attempt, setAttempt] = useState(0)
  const request = useRef<Promise<unknown>>(undefined)

  useEffect(() => {
    if (!token) return
    request.current ??= api(`/auth/verify/${encodeURIComponent(token)}`)
    request.current.then(
      () => setState('verified'),
      (cause) =>
        setState(
          cause instanceof ApiError && cause.code === 'invalid_verification_token'
            ? 'invalid'
            : { failure: errorText(cause) },
        ),
    )
  }, [token, attempt])

  const onward = (
    <AuthLink to="/" reload>
      {m.continue_on()}
    </AuthLink>
  )

  if (state === 'verified') {
    return (
      <Status icon={CheckmarkCircle02Icon} title={m.step_email_done()} description={m.verify_done_text()}>
        {onward}
      </Status>
    )
  }

  if (state === 'invalid') {
    return (
      <Status icon={Unlink04Icon} title={m.reset_invalid_title()} description={m.verify_invalid_text()}>
        {onward}
      </Status>
    )
  }

  return (
    <Screen title={m.step_email()}>
      {state === 'checking' ? (
        <div role="status" aria-label={m.loading()} className="grid place-items-center py-6">
          <Spinner className="size-8 text-muted-foreground" />
        </div>
      ) : (
        <>
          <FormError error={state.failure} />
          <Button
            className={primaryButton}
            onClick={() => {
              request.current = undefined
              setState('checking')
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
