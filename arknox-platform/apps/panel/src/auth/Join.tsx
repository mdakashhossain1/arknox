import { Unlink04Icon } from '@hugeicons/core-free-icons'
import { useCallback, useEffect, useState } from 'react'
import { Link, useLocation, useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, type Organization, type User } from '../api'
import { isolate } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { useSource } from '../projects/useSource'
import { useSubmit } from '../useSubmit'
import { PasswordField, TextInput } from './fields'
import { forgetInvitation, keepInvitation } from './pendingInvitation'
import { Agreement, AuthLink, FormError, primaryButton, Screen, Status, SubmitButton } from './parts'

type Invitation = {
  organization: string
  /** Only for someone who is in it already. */
  organization_pid?: string
  role: 'admin' | 'member'
  invited_by: string
  /** All but the first letter hidden. */
  email: string
  reader: 'signed_out' | 'invited' | 'member' | 'other'
}

type Props = {
  user: User | null
  onSignedIn: (user: User) => void
  /** Ends the session and stays on this page. */
  onSignOut: () => Promise<void>
}

/** What the link in an invitation opens. */
export function Join(props: Props) {
  // The token sits after '#', which browsers never send to servers or in Referer headers.
  const token = useLocation().hash.slice(1)
  const navigate = useNavigate()
  const [leaving, setLeaving] = useState(false)

  /** The used token leaves the address and the browser's history, and is not read again. */
  async function onJoined({ pid }: Organization, user?: User) {
    setLeaving(true)
    await navigate(`/o/${pid}`, { replace: true })
    if (user) props.onSignedIn(user)
  }

  if (leaving) return <Waiting />
  return token ? <Seen key={`${token} ${props.user?.pid}`} token={token} {...props} onJoined={onJoined} /> : <Ended />
}

type Joined = (organization: Organization, user?: User) => Promise<void>

function Waiting() {
  return (
    <div role="status" aria-label={m.loading()} className="grid place-items-center py-6">
      <Spinner className="size-8 text-muted-foreground" />
    </div>
  )
}

const ended = (cause: unknown) => cause instanceof ApiError && cause.code === 'invitation_ended'

function Ended() {
  return (
    <Status icon={Unlink04Icon} title={m.join_ended_title()} description={m.join_ended_text()}>
      <AuthLink to="/">{m.continue_on()}</AuthLink>
    </Status>
  )
}

const seen = (token: string) => api<Invitation>('/invitations/view', 'POST', { token })

function Seen({ token, user, onSignOut, onJoined }: Props & { token: string; onJoined: Joined }) {
  const { data, cause, failed, reload } = useSource(token, seen)
  const [over, setOver] = useState(false)
  const [creating, setCreating] = useState(false)
  const onEnded = useCallback(() => setOver(true), [])
  const reader = data?.reader

  useEffect(() => {
    if (reader === 'signed_out' && !over) keepInvitation(token)
    else forgetInvitation()
  }, [reader, over, token])

  if (over || (failed && ended(cause))) return <Ended />
  if (!data) {
    return (
      <Screen title={m.join_loading()}>
        {failed ? (
          <>
            <FormError error={errorText(cause)} />
            <Button className={primaryButton} onClick={reload}>
              {m.retry()}
            </Button>
          </>
        ) : (
          <Waiting />
        )}
      </Screen>
    )
  }

  const by = { name: isolate(data.invited_by) }
  return (
    <Screen
      title={m.join_title({ organization: isolate(data.organization) })}
      description={data.role === 'admin' ? m.join_as_admin(by) : m.join_as_member(by)}
    >
      <p className="-mt-4 text-muted-foreground">{m.join_for({ email: isolate(data.email) })}</p>
      {data.reader === 'signed_out' &&
        (creating ? (
          <NewAccount token={token} onJoined={onJoined} onEnded={onEnded} />
        ) : (
          <div className="flex flex-col gap-3">
            <Button className={primaryButton} render={<Link to="/login" state={{ from: `/join#${token}` }} />}>
              {m.auth_login()}
            </Button>
            <Button variant="outline" className={primaryButton} onClick={() => setCreating(true)}>
              {m.auth_register()}
            </Button>
          </div>
        ))}
      {data.reader === 'invited' && <Accept token={token} onJoined={onJoined} onEnded={onEnded} />}
      {data.reader === 'member' && (
        <>
          <p>{m.join_member()}</p>
          <Button className={primaryButton} render={<Link to={`/o/${data.organization_pid}`} />}>
            {m.join_open({ organization: isolate(data.organization) })}
          </Button>
        </>
      )}
      {data.reader === 'other' && <OtherAccount email={user?.email ?? ''} onSignOut={onSignOut} />}
    </Screen>
  )
}

type JoinProps = { token: string; onJoined: Joined; onEnded: () => void }

function Accept({ token, onJoined, onEnded }: JoinProps) {
  const { busy, error, onSubmit } = useSubmit(async () => {
    try {
      const joined = await api<Organization>('/invitations/accept', 'POST', { token })
      // The link proved the address, which counts as checked from now on.
      await onJoined(joined, await api<User>('/auth/current').catch(() => undefined))
    } catch (cause) {
      if (!ended(cause)) throw cause
      onEnded()
    }
  })

  return (
    <Form className="flex flex-col gap-3" onSubmit={onSubmit}>
      <FormError error={error} />
      <SubmitButton busy={busy} busyLabel={m.join_busy()}>
        {m.join()}
      </SubmitButton>
      <Button variant="ghost" className={primaryButton} render={<Link to="/" />}>
        {m.join_later()}
      </Button>
    </Form>
  )
}

function OtherAccount({ email, onSignOut }: { email: string; onSignOut: () => Promise<void> }) {
  const { busy, error, onSubmit } = useSubmit(onSignOut)

  return (
    <Form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <p className="wrap-anywhere">{m.join_other({ email: isolate(email) })}</p>
      <FormError error={error} />
      <Button type="submit" className={`${primaryButton} h-auto min-h-12 whitespace-normal`} disabled={busy}>
        {busy && <Spinner aria-hidden="true" />}
        {m.join_switch()}
      </Button>
      <Button variant="ghost" className={primaryButton} render={<Link to="/" />}>
        {m.join_later()}
      </Button>
    </Form>
  )
}

/** The link was mailed to the invited address, so the new account needs no check mail. */
function NewAccount({ token, onJoined, onEnded }: JoinProps) {
  const { busy, error, onSubmit } = useSubmit(
    async ({ name, password }) => {
      try {
        const joined = await api<{ user: User; organization: Organization }>('/invitations/register', 'POST', {
          token,
          name,
          password,
          language: getLocale(),
        })
        await onJoined(joined.organization, joined.user)
      } catch (cause) {
        if (!ended(cause)) throw cause
        onEnded()
      }
    },
    { reset: false },
  )

  return (
    <Form className="flex flex-col gap-5" onSubmit={onSubmit}>
      <p className="text-muted-foreground">{m.join_account_text()}</p>
      <Field name="name">
        <FieldLabel>{m.field_name()}</FieldLabel>
        <TextInput required readOnly={busy} minLength={2} maxLength={100} autoComplete="name" autoFocus />
        <FieldError match="valueMissing">{m.validation_required()}</FieldError>
        <FieldError match="tooShort">{m.validation_name()}</FieldError>
      </Field>
      <PasswordField busy={busy} label={m.field_password()} isNew />
      <FormError error={error} />
      <SubmitButton busy={busy} busyLabel={m.join_busy()}>
        {m.join()}
      </SubmitButton>
      <div className="flex flex-col gap-4 text-center">
        <Agreement />
        <p className="text-muted-foreground">
          {m.auth_have_account()}{' '}
          <Link
            to="/login"
            state={{ from: `/join#${token}` }}
            className="rounded-sm font-semibold text-primary underline-offset-4 hover:underline"
          >
            {m.auth_login()}
          </Link>
        </p>
      </div>
    </Form>
  )
}
