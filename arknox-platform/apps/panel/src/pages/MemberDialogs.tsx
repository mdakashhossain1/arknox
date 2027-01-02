import { Mail01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useState, type FormEvent, type ReactNode } from 'react'
import { Link } from 'react-router'
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPopup,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { Spinner } from '@/components/ui/spinner'
import { CodeInput } from '../account/CodeInput'
import { api, ApiError, errorText, type Organization } from '../api'
import { EmailField } from '../auth/fields'
import { FormError } from '../auth/parts'
import { isolate } from '../format'
import { m } from '../paraglide/messages'
import { roleLabel, usePanel } from '../shell/panel'
import { invitationsPath, mayDecideAbout, membersPath, type Person, type Role } from './memberApi'
import { useRoleLost } from './useRoleLost'

/** Focus goes back to the page's button: the menu or row that opened the dialog may be gone. */
const inviteButton = () => document.querySelector<HTMLElement>('[data-invite]') ?? true

const roleText = { admin: m.members_role_admin_text, member: m.members_role_member_text }

type InviteProps = { organization: Organization; open: boolean; onOpenChange: (open: boolean) => void; onDone: () => void }

export function InviteDialog({ organization, open, onOpenChange, onDone }: InviteProps) {
  const { user, setUser, notify } = usePanel()
  const roleLost = useRoleLost()
  const roles = (['member', 'admin'] as const).filter((role) => mayDecideAbout(organization.role, role))
  const [role, setRole] = useState<Role>('member')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const roleId = useId()

  async function send(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const email = String(new FormData(event.currentTarget).get('email')).trim()
    setBusy(true)
    setError('')
    try {
      await api(invitationsPath(organization.pid), 'POST', { email, role })
      notify(m.invite_sent({ email: isolate(email) }), 'success')
      onOpenChange(false)
      onDone()
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'email_not_verified') {
        setUser({ ...user, email_verified: false })
        onOpenChange(false)
      } else if (roleLost(cause)) onOpenChange(false)
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => (next || !busy) && onOpenChange(next)}
      onOpenChangeComplete={(shown) => {
        if (shown) return
        setRole('member')
        setError('')
      }}
    >
      <DialogPopup className="max-w-md" showCloseButton={!busy} finalFocus={inviteButton}>
        <Form className="contents" onSubmit={send}>
          <DialogHeader>
            <DialogTitle>{m.invite_title()}</DialogTitle>
            <DialogDescription>{m.invite_text()}</DialogDescription>
          </DialogHeader>
          <DialogPanel className="flex flex-col gap-5">
            <FormError error={error} />
            <EmailField busy={busy} />
            <div className="flex flex-col gap-2">
              <span id={roleId} className="text-sm font-medium">
                {m.invite_role()}
              </span>
              <RadioGroup value={role} onValueChange={(value) => setRole(value as Role)} aria-labelledby={roleId} disabled={busy}>
                {roles.map((name) => (
                  <label
                    key={name}
                    className="flex cursor-pointer items-start gap-3 rounded-lg border px-3.5 py-3 has-data-checked:border-primary/50 has-data-checked:bg-accent"
                  >
                    <Radio value={name} className="mt-0.5" />
                    <span className="flex min-w-0 flex-col">
                      <span className="font-semibold">{roleLabel[name]()}</span>
                      <span className="text-sm text-muted-foreground">{roleText[name]()}</span>
                    </span>
                  </label>
                ))}
              </RadioGroup>
            </div>
          </DialogPanel>
          <DialogFooter>
            <DialogClose render={<Button type="button" variant="ghost" />} disabled={busy}>
              {m.cancel()}
            </DialogClose>
            <Button type="submit" disabled={busy}>
              {busy && <Spinner aria-hidden="true" />}
              {m.invite_send()}
            </Button>
          </DialogFooter>
        </Form>
      </DialogPopup>
    </Dialog>
  )
}

export type Question = {
  title: string
  text: ReactNode
  /** The button that does it. */
  action: string
  /** The button that does not; "Cancel" when left out. */
  keep?: string
  link?: { to: string; label: string }
  run: () => Promise<void>
}

/** Asks before something that is hard to take back, such as removing a person. */
export function ConfirmDialog({ question, onClose, onStale }: { question?: Question; onClose: () => void; onStale: () => void }) {
  const { notify } = usePanel()
  const roleLost = useRoleLost()
  const [shown, setShown] = useState(question)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (question && question !== shown) {
    setShown(question)
    setError('')
  }

  async function run() {
    setBusy(true)
    setError('')
    try {
      await shown!.run()
      onClose()
    } catch (cause) {
      if (cause instanceof ApiError && cause.status === 404) {
        notify(m.members_gone(), 'warning')
        onClose()
        onStale()
      } else if (roleLost(cause)) onClose()
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <AlertDialog open={!!question} onOpenChange={(open) => !open && !busy && onClose()}>
      <AlertDialogPopup finalFocus={inviteButton}>
        <AlertDialogHeader>
          <AlertDialogTitle className="wrap-anywhere">{shown?.title}</AlertDialogTitle>
          <AlertDialogDescription className="wrap-anywhere">{shown?.text}</AlertDialogDescription>
          {shown?.link && (
            <Button variant="link" className="self-start px-0" render={<Link to={shown.link.to} />}>
              {shown.link.label}
            </Button>
          )}
          <FormError error={error} />
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogClose render={<Button variant="ghost" />} disabled={busy}>
            {shown?.keep ?? m.cancel()}
          </AlertDialogClose>
          <Button variant="destructive" disabled={busy} onClick={() => void run()}>
            {busy && <Spinner aria-hidden="true" />}
            {shown?.action}
          </Button>
        </AlertDialogFooter>
      </AlertDialogPopup>
    </AlertDialog>
  )
}

type OwnerProps = { organization: Organization; person?: Person; onClose: () => void; onDone: () => void }

/** Hands an organization on: the owner confirms with a mailed code. */
export function OwnerDialog({ organization, person, onClose, onDone }: OwnerProps) {
  const [busy, setBusy] = useState(false)
  const [shown, setShown] = useState(person)
  if (person && person !== shown) setShown(person)

  return (
    <Dialog open={!!person} onOpenChange={(open) => !open && !busy && onClose()}>
      <DialogPopup className="max-w-md" showCloseButton={!busy} finalFocus={inviteButton}>
        {shown && (
          <OwnerSteps
            key={shown.pid}
            organization={organization}
            person={shown}
            busy={busy}
            setBusy={setBusy}
            onClose={onClose}
            onDone={onDone}
          />
        )}
      </DialogPopup>
    </Dialog>
  )
}

type StepsProps = {
  organization: Organization
  person: Person
  busy: boolean
  setBusy: (busy: boolean) => void
  onClose: () => void
  onDone: () => void
}

function OwnerSteps({ organization, person, busy, setBusy, onClose, onDone }: StepsProps) {
  const { notify } = usePanel()
  const roleLost = useRoleLost()
  const [sentTo, setSentTo] = useState('')
  const [code, setCode] = useState('')
  const [codeError, setCodeError] = useState('')
  const [error, setError] = useState('')
  const sentId = useId()
  const path = `${membersPath(organization.pid)}/${person.pid}/owner`

  async function attempt(action: () => Promise<void>) {
    setBusy(true)
    setError('')
    try {
      await action()
    } catch (cause) {
      const failure = cause instanceof ApiError ? cause : undefined
      if (failure?.code === 'invalid_code') setCodeError(m.delete_code_wrong())
      else if (failure?.status === 404) {
        notify(m.members_gone(), 'warning')
        onClose()
        onDone()
      } else if (roleLost(cause)) onClose()
      else {
        // Someone else did it first: the list behind is old.
        if (failure?.code === 'already_owner') onDone()
        setError(errorText(cause))
      }
    } finally {
      setBusy(false)
    }
  }

  const sendCode = () =>
    attempt(async () => {
      const sent = await api<{ email: string }>(`${path}/code`, 'POST')
      setCode('')
      setCodeError('')
      setSentTo(sent.email)
    })

  function confirm(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (code.length !== 6) {
      setCodeError(m.delete_code_missing())
      return
    }
    void attempt(async () => {
      await api(path, 'POST', { code })
      notify(m.members_role_changed({ name: isolate(person.name), role: roleLabel.owner() }), 'success')
      onClose()
      onDone()
    })
  }

  return (
    <Form className="contents" onSubmit={confirm}>
      <DialogHeader>
        <DialogTitle className="wrap-anywhere">{m.owner_make_title({ name: isolate(person.name) })}</DialogTitle>
        <DialogDescription>{m.owner_make_text()}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-4">
        <FormError error={error} />
        {!sentTo ? (
          <p className="text-sm text-muted-foreground">{m.owner_make_explain()}</p>
        ) : (
          <>
            <p id={sentId} role="status" className="flex items-start gap-2 text-sm text-muted-foreground">
              <HugeiconsIcon icon={Mail01Icon} className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              <span>{m.delete_code_sent({ email: isolate(sentTo) })}</span>
            </p>
            <CodeInput
              label={m.delete_code_label()}
              value={code}
              onChange={(value) => {
                setCode(value)
                setCodeError('')
              }}
              error={codeError}
              disabled={busy}
              describedBy={sentId}
            />
            <Button type="button" variant="link" className="self-start px-0" disabled={busy} onClick={() => void sendCode()}>
              {m.delete_send_again()}
            </Button>
          </>
        )}
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="ghost" />} disabled={busy}>
          {m.cancel()}
        </DialogClose>
        {sentTo ? (
          <Button type="submit" disabled={busy}>
            {busy && <Spinner aria-hidden="true" />}
            {m.owner_make()}
          </Button>
        ) : (
          <Button type="button" disabled={busy} onClick={() => void sendCode()}>
            {busy && <Spinner aria-hidden="true" />}
            {m.delete_send_code()}
          </Button>
        )}
      </DialogFooter>
    </Form>
  )
}
