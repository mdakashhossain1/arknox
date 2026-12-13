import { useEffect, useRef, useState } from 'react'
import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPopup,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { toastManager } from '@/components/ui/toast'
import { api } from '../data'
import { errorText } from '../labels'
import { m } from '../paraglide/messages'
import { useSession } from '../session'
import { errorCode } from '../useLoad'
import { useSignOut } from './useSignOut'

const warnBefore = 2 * 60_000

export function SessionGuard() {
  const { session, setSession } = useSession()
  const signOut = useSignOut()
  const expiresAt = session.step === 'ready' ? session.expiresAt : 0
  const [warning, setWarning] = useState(false)
  const lastExtended = useRef(0)

  useEffect(() => {
    // The server decides: another tab may have extended the session, and clocks differ.
    const timer = setInterval(() => {
      if (expiresAt - Date.now() > warnBefore) return
      api.session().then(
        (next) => {
          setSession(next)
          if (next.step === 'ready') setWarning(next.expiresAt - Date.now() <= warnBefore)
        },
        () => {},
      )
    }, 10_000)
    const active = () => {
      if (warning || Date.now() - lastExtended.current < 60_000) return
      lastExtended.current = Date.now()
      api.extendSession().then(setSession, () => {})
    }
    window.addEventListener('pointerdown', active)
    window.addEventListener('keydown', active)
    return () => {
      clearInterval(timer)
      window.removeEventListener('pointerdown', active)
      window.removeEventListener('keydown', active)
    }
  }, [expiresAt, warning, setSession])

  async function stay() {
    try {
      setSession(await api.extendSession())
      setWarning(false)
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  return (
    <AlertDialog open={warning}>
      <AlertDialogPopup className="max-w-sm">
        <AlertDialogHeader>
          <AlertDialogTitle>{m.session_ending_title()}</AlertDialogTitle>
          <AlertDialogDescription>{m.session_ending_body()}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button variant="ghost" onClick={() => void signOut()}>
            {m.sign_out()}
          </Button>
          <Button onClick={() => void stay()}>{m.stay_signed_in()}</Button>
        </AlertDialogFooter>
      </AlertDialogPopup>
    </AlertDialog>
  )
}
