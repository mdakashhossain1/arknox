import { Link01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useState, type FormEvent } from 'react'
import { Navigate, useLocation, useNavigate, useParams } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { buttonVariants } from '@/components/ui/button'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, type User } from '../api'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { usePlatform } from '../platform/status'
import { PasswordField } from './fields'
import { isProviderId, providerIds, providerNames, type ProviderId } from './providers'
import { ProviderLogo } from './ProviderLogo'
import { BackLink, FormError, primaryButton, Screen, SubmitButton } from './parts'

/** "Continue with <provider>" for each provider the platform offers. Full page visits, not fetches. */
export function ProviderButtons({ intent }: { intent: 'sign_in' | 'sign_up' }) {
  const status = usePlatform()
  const offered = providerIds.filter((id) => status?.[id])
  if (offered.length === 0) return null

  return (
    <div className="flex flex-col gap-5">
      <ul className="flex flex-col gap-3">
        {offered.map((id) => (
          <li key={id}>
            <a
              href={`/api/v1/auth/${id}/start?intent=${intent}&lang=${encodeURIComponent(getLocale())}`}
              className={buttonVariants({ variant: 'outline', className: primaryButton })}
            >
              <ProviderLogo provider={id} className="size-5" />
              {m.oauth_continue({ provider: providerNames[id] })}
            </a>
          </li>
        ))}
      </ul>
      <p className="flex items-center gap-3 text-sm text-muted-foreground" role="separator">
        <span className="h-px flex-1 bg-border" />
        {m.oauth_or()}
        <span className="h-px flex-1 bg-border" />
      </p>
    </div>
  )
}

const problems: Record<string, (inputs: { provider: string }) => string> = {
  unavailable: m.oauth_error_unavailable,
  cancelled: m.oauth_error_cancelled,
  unverified_email: m.oauth_error_unverified,
  account_unverified: m.oauth_error_account_unverified,
  failed: m.oauth_error_failed,
}

/** What a provider sign-in left in the address after a problem, said in words. */
export function ProviderNotice() {
  const location = useLocation()
  const params = new URLSearchParams(location.search)
  for (const id of providerIds) {
    const provider = providerNames[id]
    const error = params.get(`${id}_error`)
    // Own keys only, so an address such as `?google_error=constructor` cannot reach the object's prototype.
    if (error) return <FormError error={(Object.hasOwn(problems, error) ? problems[error] : m.oauth_error_failed)({ provider })} />
    if (params.get(id) === 'no_account') {
      return (
        <Alert variant="info">
          <AlertDescription>{m.oauth_no_account({ provider })}</AlertDescription>
        </Alert>
      )
    }
  }
  return null
}

/** After a provider: an Arknox account already has this address, so its password links them. */
export function ProviderLink({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const { provider: id } = useParams()
  if (!isProviderId(id)) return <Navigate to="/login" replace />
  return <LinkProvider id={id} onSignedIn={onSignedIn} />
}

function LinkProvider({ id, onSignedIn }: { id: ProviderId; onSignedIn: (user: User) => void }) {
  const provider = providerNames[id]
  const navigate = useNavigate()
  const [email, setEmail] = useState<string | null | undefined>()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [wrong, setWrong] = useState('')

  useEffect(() => {
    let live = true
    api<{ email: string }>(`/auth/${id}/link`).then(
      (pending) => live && setEmail(pending.email),
      () => live && setEmail(null),
    )
    return () => {
      live = false
    }
  }, [id])

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const password = new FormData(event.currentTarget).get('password')
    setBusy(true)
    setError('')
    try {
      const user = await api<User>(`/auth/${id}/link`, 'POST', { password })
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
      <Screen title={m.oauth_link_title({ provider })} description={m.oauth_link_gone({ provider })}>
        <BackLink />
      </Screen>
    )
  }
  return (
    <Screen title={m.oauth_link_title({ provider })} description={m.oauth_link_text({ email, provider })}>
      <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
        <PasswordField
          label={m.field_password()}
          busy={busy}
          error={wrong}
          onEdit={() => wrong && setWrong('')}
        />
        <FormError error={error} />
        <SubmitButton busy={busy} busyLabel={m.oauth_linking()}>
          <HugeiconsIcon icon={Link01Icon} aria-hidden="true" />
          {m.oauth_link_button()}
        </SubmitButton>
      </Form>
      <BackLink />
    </Screen>
  )
}
