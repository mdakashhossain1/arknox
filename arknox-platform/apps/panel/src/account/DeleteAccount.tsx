import { Alert02Icon, Delete02Icon, Mail01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useId, useState, type FormEvent } from 'react'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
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
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText } from '../api'
import { PasswordField } from '../auth/fields'
import { FormError } from '../auth/parts'
import { m } from '../paraglide/messages'
import { isolate } from '../format'
import { usePanel } from '../shell/panel'
import { CodeInput } from './CodeInput'

type Blocker = { organization: string; name: string; reason: 'members' | 'balance' | 'transfer' }
type Deletion = { blockers: Blocker[]; email: string }

const blockerText: Record<Blocker['reason'], () => string> = {
  members: m.delete_blocker_members,
  balance: m.delete_blocker_balance,
  transfer: m.delete_blocker_transfer,
}

/** The account page's last section: deleting the account for good. */
export function DeleteAccount() {
  const [open, setOpen] = useState(false)
  const [busy, setBusy] = useState(false)
  const [deleted, setDeleted] = useState(false)

  /** Once the account is gone, every way of closing leaves its page. */
  function onOpenChange(next: boolean) {
    if (deleted) window.location.replace('/login')
    else if (!busy) setOpen(next)
  }

  return (
    <div className="flex flex-col gap-4">
      <ul className="flex list-disc flex-col gap-1 ps-5 text-sm text-muted-foreground">
        <li>{m.delete_account_removes()}</li>
        <li>{m.delete_account_keeps()}</li>
        <li>{m.delete_account_organizations()}</li>
      </ul>
      <Button variant="destructive-outline" className="self-start" onClick={() => setOpen(true)}>
        <HugeiconsIcon icon={Delete02Icon} aria-hidden="true" />
        {m.delete_account_open()}
      </Button>
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogPopup className="max-w-md" showCloseButton={!busy}>
          {open && <Steps busy={busy} setBusy={setBusy} onDeleted={() => setDeleted(true)} />}
        </DialogPopup>
      </Dialog>
    </div>
  )
}

type Stage =
  | { kind: 'loading' }
  | { kind: 'failed'; error: string }
  | { kind: 'blocked'; blockers: Blocker[] }
  | { kind: 'ready'; email: string }
  | { kind: 'code'; email: string }
  | { kind: 'done' }

type StepsProps = { busy: boolean; setBusy: (busy: boolean) => void; onDeleted: () => void }

function Steps({ busy, setBusy, onDeleted }: StepsProps) {
  const { user } = usePanel()
  const [stage, setStage] = useState<Stage>({ kind: 'loading' })
  const [round, setRound] = useState(0)
  const [error, setError] = useState('')
  const [code, setCode] = useState('')
  const [codeError, setCodeError] = useState('')
  const [passwordError, setPasswordError] = useState('')
  const sentId = useId()

  useEffect(() => {
    let live = true
    api<Deletion>('/auth/account/deletion').then(
      (state) =>
        live &&
        setStage(state.blockers.length ? { kind: 'blocked', blockers: state.blockers } : { kind: 'ready', email: state.email }),
      (cause) => live && setStage({ kind: 'failed', error: errorText(cause) }),
    )
    return () => {
      live = false
    }
  }, [round])

  /** Something changed on the server since the dialog opened: read it again. */
  function reload() {
    setStage({ kind: 'loading' })
    setRound((last) => last + 1)
  }

  async function sendCode(email: string) {
    setBusy(true)
    setError('')
    try {
      const sent = await api<{ email: string }>('/auth/account/deletion/code', 'POST')
      setCode('')
      setCodeError('')
      setStage({ kind: 'code', email: sent.email || email })
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'account_blocked') {
        reload()
      } else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  async function confirm(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (code.length !== 6) {
      setCodeError(m.delete_code_missing())
      return
    }
    const password = new FormData(event.currentTarget).get('password')
    setBusy(true)
    setError('')
    try {
      await api('/auth/account/deletion/confirm', 'POST', { password, code })
      setStage({ kind: 'done' })
      onDeleted()
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'invalid_current_password') setPasswordError(m.password_wrong_current())
      else if (cause instanceof ApiError && cause.code === 'invalid_code') setCodeError(m.delete_code_wrong())
      else if (cause instanceof ApiError && cause.code === 'account_blocked') {
        reload()
      } else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  if (stage.kind === 'done') {
    return (
      <>
        <DialogHeader>
          <DialogTitle>{m.delete_done_title()}</DialogTitle>
          <DialogDescription>{m.delete_done_text()}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose render={<Button />}>{m.close()}</DialogClose>
        </DialogFooter>
      </>
    )
  }

  return (
    <Form className="contents" onSubmit={confirm}>
      <DialogHeader>
        <DialogTitle>{m.delete_account_title()}</DialogTitle>
        <DialogDescription>{m.delete_account_warning()}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex min-w-0 flex-col gap-4 overflow-x-clip">
        <FormError error={error} />
        {stage.kind === 'loading' && (
          <div className="grid place-items-center py-6">
            <Spinner className="size-6 text-muted-foreground" />
          </div>
        )}
        {stage.kind === 'failed' && <FormError error={stage.error} />}
        {stage.kind === 'blocked' && (
          <Alert variant="warning">
            <HugeiconsIcon icon={Alert02Icon} aria-hidden="true" />
            <AlertTitle>{m.delete_blocked_title()}</AlertTitle>
            <AlertDescription>
              <ul className="flex flex-col gap-2">
                {stage.blockers.map((blocker) => (
                  <li key={blocker.organization}>
                    <span className="font-semibold wrap-anywhere">{blocker.name}</span>
                    {': '}
                    {blockerText[blocker.reason]()}
                  </li>
                ))}
              </ul>
            </AlertDescription>
          </Alert>
        )}
        {stage.kind === 'ready' && (
          <p className="text-sm text-muted-foreground">
            {m.delete_code_explain({ email: isolate(stage.email) })}
          </p>
        )}
        {stage.kind === 'code' && (
          <>
            <input type="text" autoComplete="username" value={user.email} readOnly hidden />
            <p id={sentId} role="status" className="flex items-start gap-2 text-sm text-muted-foreground">
              <HugeiconsIcon icon={Mail01Icon} className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              <span>{m.delete_code_sent({ email: isolate(stage.email) })}</span>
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
            <Button
              type="button"
              variant="link"
              className="self-start px-0"
              disabled={busy}
              onClick={() => void sendCode(stage.email)}
            >
              {m.delete_send_again()}
            </Button>
            <PasswordField
              label={m.password_current()}
              busy={busy}
              error={passwordError}
              onEdit={() => passwordError && setPasswordError('')}
            />
          </>
        )}
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="ghost" />} disabled={busy}>
          {m.cancel()}
        </DialogClose>
        {stage.kind === 'ready' && (
          <Button type="button" disabled={busy} onClick={() => void sendCode(stage.email)}>
            {busy && <Spinner aria-hidden="true" />}
            {m.delete_send_code()}
          </Button>
        )}
        {stage.kind === 'code' && (
          <Button type="submit" variant="destructive" disabled={busy}>
            {busy && <Spinner aria-hidden="true" />}
            {m.delete_confirm()}
          </Button>
        )}
      </DialogFooter>
    </Form>
  )
}
