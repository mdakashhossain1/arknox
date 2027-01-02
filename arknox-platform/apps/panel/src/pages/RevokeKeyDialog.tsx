import { useState } from 'react'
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
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, type ApiKey } from '../api'
import { FormError } from '../auth/parts'
import { m } from '../paraglide/messages'
import { usePanel } from '../shell/panel'
import { createButton } from './createButton'
import { useRoleLost } from './useRoleLost'

export function RevokeKeyDialog({ target, onDone }: { target: ApiKey | undefined; onDone: () => void }) {
  const { current, reloadKeys, notify } = usePanel()
  const roleLost = useRoleLost()
  const [shown, setShown] = useState(target)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (target && target !== shown) {
    setShown(target)
    setError('')
  }

  async function revoke() {
    setBusy(true)
    setError('')
    try {
      await api(`/organizations/${current!.pid}/api-keys/${shown!.pid}`, 'DELETE')
      notify(m.keys_revoke_title({ name: shown?.name ?? '' }), 'success')
      await reloadKeys()
      onDone()
    } catch (cause) {
      if (cause instanceof ApiError && cause.status === 404) {
        notify(m.keys_already_revoked(), 'warning')
        await reloadKeys()
        onDone()
      } else if (roleLost(cause)) onDone()
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <AlertDialog open={!!target} onOpenChange={(open) => !open && !busy && onDone()}>
      <AlertDialogPopup finalFocus={createButton}>
        <AlertDialogHeader>
          <AlertDialogTitle className="break-words">{m.keys_revoke_title({ name: shown?.name ?? '' })}</AlertDialogTitle>
          <AlertDialogDescription>{m.keys_revoke_text()}</AlertDialogDescription>
          <FormError error={error} />
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogClose render={<Button variant="ghost" />} disabled={busy}>
            {m.cancel()}
          </AlertDialogClose>
          <Button variant="destructive" disabled={busy} onClick={revoke}>
            {busy && <Spinner aria-hidden="true" />}
            {m.keys_revoke_action()}
          </Button>
        </AlertDialogFooter>
      </AlertDialogPopup>
    </AlertDialog>
  )
}
