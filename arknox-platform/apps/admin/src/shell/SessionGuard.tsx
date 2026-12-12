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
import { api } from '../data'
import { m } from '../paraglide/messages'
import { useSession } from '../session'
import { useSignOut } from './useSignOut'

const warnBefore = 2 * 60_000

export function SessionGuard() {
  const { session, setSession } = useSession()
  const signOut = useSignOut()
  const expiresAt = session.step === 'ready' ? session.expiresAt : 0
  const [warning, setWarning] = useState(false)
  const lastExtended = useRef(0)
  const leave = useRef(signOut)
  useEffect(() => {
    leave.current = signOut
  })

  useEffect(() => {
    const timer = setInterval(() => {
      const left = expiresAt - Date.now()
      if (left <= 0) void leave.current()
      else if (left <= warnBefore) setWarning(true)
    }, 10_000)
    const active = () => {
      if (warning || Date.now() - lastExtended.current < 60_000) return
      lastExtended.current = Date.now()
      void api.extendSession().then(setSession)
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
    setSession(await api.extendSession())
    setWarning(false)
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
