import { useEffect, useRef, type RefObject } from 'react'
import { useBlocker } from 'react-router'
import { AlertDialog, AlertDialogClose, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogPopup, AlertDialogTitle } from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'

export function UnsavedGuard({ dirty, bypass }: { dirty: boolean; bypass?: RefObject<boolean> }) {
  const latest = useRef(dirty)
  useEffect(() => {
    latest.current = dirty
  }, [dirty])
  const blocker = useBlocker(
    ({ currentLocation, nextLocation }) => latest.current && !bypass?.current && currentLocation.pathname !== nextLocation.pathname,
  )

  useEffect(() => {
    if (!dirty) return
    const warn = (event: BeforeUnloadEvent) => event.preventDefault()
    window.addEventListener('beforeunload', warn)
    return () => window.removeEventListener('beforeunload', warn)
  }, [dirty])

  return (
    <AlertDialog open={blocker.state === 'blocked'} onOpenChange={(open) => !open && blocker.reset?.()}>
      <AlertDialogPopup>
        <AlertDialogHeader>
          <AlertDialogTitle>{m.unsaved_title()}</AlertDialogTitle>
          <AlertDialogDescription>{m.unsaved_description()}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogClose render={<Button variant="ghost" />}>{m.unsaved_stay()}</AlertDialogClose>
          <Button variant="destructive" onClick={() => blocker.proceed?.()}>
            {m.unsaved_leave()}
          </Button>
        </AlertDialogFooter>
      </AlertDialogPopup>
    </AlertDialog>
  )
}
