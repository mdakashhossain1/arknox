import { RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useState } from 'react'
import { useBlocker } from 'react-router'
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
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, type IssuedKey } from '../api'
import { FormError } from '../auth/parts'
import { formatDateTime } from '../format'
import { m } from '../paraglide/messages'
import { NameField } from '../shell/NameField'
import { usePanel } from '../shell/panel'
import { useSubmit } from '../useSubmit'
import { CopyButton } from './CopyButton'
import { TestCommand } from './TestCommand'
import { createButton } from './createButton'
import { useRoleLost } from './useRoleLost'

export function CreateKeyDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const { user, setUser, current, keys, reloadKeys, guardFind } = usePanel()
  const roleLost = useRoleLost()
  const [issued, setIssued] = useState<IssuedKey>()
  const [asking, setAsking] = useState(false)

  const { busy, error, onSubmit, clearError } = useSubmit(async (fields) => {
    try {
      setIssued(await api<IssuedKey>(`/organizations/${current!.pid}/api-keys`, 'POST', fields))
      await reloadKeys()
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'email_not_verified') setUser({ ...user, email_verified: false })
      else if (!roleLost(cause)) throw cause
      onOpenChange(false)
    }
  })

  const held = busy || (open && !!issued)
  const blocker = useBlocker(held)
  const blocked = blocker.state === 'blocked'

  useEffect(() => {
    if (blocked && !issued) blocker.reset?.()
  }, [blocked, issued, blocker])

  useEffect(() => {
    if (!held) return
    const warn = (event: BeforeUnloadEvent) => event.preventDefault()
    guardFind(() => {
      if (issued) setAsking(true)
    })
    window.addEventListener('beforeunload', warn)
    return () => {
      guardFind(null)
      window.removeEventListener('beforeunload', warn)
    }
  }, [held, issued, guardFind])

  function stay(next: boolean) {
    setAsking(next)
    if (!next) blocker.reset?.()
  }

  function discard() {
    setAsking(false)
    onOpenChange(false)
    blocker.proceed?.()
  }

  // Closing while the request runs would issue a key nobody ever sees.
  function change(next: boolean) {
    if (next || (!busy && !issued)) onOpenChange(next)
    else if (issued) setAsking(true)
  }

  const lastUsed = keys?.data?.find((key) => key.pid === issued?.details.pid)?.last_used_at

  return (
    <Dialog
      open={open}
      onOpenChange={change}
      disablePointerDismissal={!!issued}
      onOpenChangeComplete={(shown) => {
        if (shown) return
        setIssued(undefined)
        clearError()
      }}
    >
      <DialogPopup showCloseButton={!busy} finalFocus={createButton}>
        {issued ? (
          <>
            <DialogHeader>
              <DialogTitle>{m.keys_issued_title()}</DialogTitle>
              <DialogDescription>{m.keys_copy_now()}</DialogDescription>
            </DialogHeader>
            <DialogPanel className="flex flex-col gap-5">
              <div className="flex flex-wrap items-center gap-2 rounded-lg border border-primary/40 bg-accent p-2 ps-3">
                <code dir="ltr" data-testid="issued-key" className="min-w-0 flex-1 font-mono font-semibold break-all select-all">
                  {issued.key}
                </code>
                <CopyButton value={issued.key} label={m.copy_key()} />
              </div>
              <div className="flex flex-col gap-2">
                <h3 className="font-bold">{m.keys_test_title()}</h3>
                <p className="text-sm text-muted-foreground">{m.keys_test_text()}</p>
                <TestCommand apiKey={issued.key} />
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span role="status" className="text-sm font-medium">
                    {lastUsed ? m.keys_used_at({ time: formatDateTime(lastUsed) }) : m.keys_not_used()}
                  </span>
                  <Button variant="ghost" size="sm" onClick={() => void reloadKeys()}>
                    <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
                    {m.check_again()}
                  </Button>
                </div>
              </div>
            </DialogPanel>
            <DialogFooter>
              <Button onClick={() => setAsking(true)}>{m.done()}</Button>
            </DialogFooter>
          </>
        ) : (
          <Form className="contents" onSubmit={onSubmit}>
            <DialogHeader>
              <DialogTitle>{m.keys_create_title()}</DialogTitle>
              <DialogDescription>{m.keys_name_help()}</DialogDescription>
            </DialogHeader>
            <DialogPanel className="flex flex-col gap-4">
              <FormError error={error} />
              <NameField label={m.keys_name_label()} readOnly={busy} />
            </DialogPanel>
            <DialogFooter>
              <DialogClose render={<Button variant="ghost" />} disabled={busy}>
                {m.cancel()}
              </DialogClose>
              <Button type="submit" disabled={busy}>
                {busy && <Spinner aria-hidden="true" />}
                {m.keys_create()}
              </Button>
            </DialogFooter>
          </Form>
        )}
        <AlertDialog open={asking || (blocked && !!issued)} onOpenChange={stay}>
          <AlertDialogPopup>
            <AlertDialogHeader>
              <AlertDialogTitle>{m.keys_copied_question()}</AlertDialogTitle>
              <AlertDialogDescription>{m.keys_copied_warning()}</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogClose render={<Button variant="ghost" />}>{m.keys_copied_back()}</AlertDialogClose>
              <Button onClick={discard}>
                {m.keys_copied_yes()}
              </Button>
            </AlertDialogFooter>
          </AlertDialogPopup>
        </AlertDialog>
      </DialogPopup>
    </Dialog>
  )
}
