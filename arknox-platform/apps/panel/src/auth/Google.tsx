import { Link01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useState, type FormEvent } from 'react'
import { useLocation, useNavigate } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { buttonVariants } from '@/components/ui/button'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, type User } from '../api'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { usePlatform } from '../platform/status'
import { PasswordField } from './fields'
import { GoogleLogo } from './GoogleLogo'
import { BackLink, FormError, primaryButton, Screen, SubmitButton } from './parts'

/** "Continue with Google", shown while the platform offers it. A full page visit, not a fetch. */
export function GoogleButton({ intent }: { intent: 'sign_in' | 'sign_up' }) {
  const status = usePlatform()
  if (!status?.google) return null
  const href = `/api/v1/auth/google/start?intent=${intent}&lang=${encodeURIComponent(getLocale())}`

  return (
    <div className="flex flex-col gap-5">
      <a href={href} className={buttonVariants({ variant: 'outline', className: primaryButton })}>
        <GoogleLogo className="size-5" />
        {m.google_continue()}
      </a>
      <p className="flex items-center gap-3 text-sm text-muted-foreground" role="separator">
        <span className="h-px flex-1 bg-border" />
        {m.google_or()}
        <span className="h-px flex-1 bg-border" />
      </p>
    </div>
  )
}

const problems: Record<string, () => string> = {
  unavailable: m.google_error_unavailable,
  cancelled: m.google_error_cancelled,
  unverified_email: m.google_error_unverified,
  account_unverified: m.google_error_account_unverified,
  failed: m.google_error_failed,
}

/** What Google sign-in left in the address after a problem, said in words. */
export function GoogleNotice() {
  const location = useLocation()
  const params = new URLSearchParams(location.search)
  const error = params.get('google_error')
  // Own keys only, so an address such as `?google_error=constructor` cannot reach the object's prototype.
  if (error) return <FormError error={(Object.hasOwn(problems, error) ? problems[error] : m.google_error_failed)()} />
  if (params.get('google') === 'no_account') {
    return (
      <Alert variant="info">
        <AlertDescription>{m.google_no_account()}</AlertDescription>
      </Alert>
    )
  }
  return null
}

/** After Google: an Arknox account already has this address, so its password links them. */
export function GoogleLink({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const navigate = useNavigate()
  const [email, setEmail] = useState<string | null | undefined>()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [wrong, setWrong] = useState('')

  useEffect(() => {
    let live = true
    api<{ email: string }>('/auth/google/link').then(
      (pending) => live && setEmail(pending.email),
      () => live && setEmail(null),
    )
    return () => {
      live = false
    }
  }, [])

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const password = new FormData(event.currentTarget).get('password')
    setBusy(true)
    setError('')
    try {
      const user = await api<User>('/auth/google/link', 'POST', { password })
      onSignedIn(user)
      void navigate('/', { replace: true })
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'invalid_current_password') setWrong(m.password_wrong_current())
      else if (cause instanceof ApiError && cause.code === 'link_unavailable') setEmail(null)
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  if (email === undefined) {
    return (
      <div className="grid place-items-center py-16">
        <Spinner className="size-8 text-muted-foreground" />
      </div>
    )
  }
  if (email === null) {
    return (
      <Screen title={m.google_link_title()} description={m.google_link_gone()}>
        <BackLink />
      </Screen>
    )
  }
  return (
    <Screen title={m.google_link_title()} description={m.google_link_text({ email })}>
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <PasswordField
          label={m.field_password()}
          busy={busy}
          error={wrong}
          onEdit={() => wrong && setWrong('')}
        />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.google_linking()}>
          <HugeiconsIcon icon={Link01Icon} aria-hidden="true" />
          {m.google_link_button()}
        </SubmitButton>
      </Form>
      <BackLink />
    </Screen>
  )
}
