import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../auth/AuthLayout'
import { useSubmit } from '../auth/useSubmit'
import { m } from '../paraglide/messages'
import { useReturnFocus } from '../useReturnFocus'

type Props = {
  title: string
  description?: string
  submitLabel: string
  done: string
  blocked?: boolean
  destructive?: boolean
  wide?: boolean
  onSubmit: () => Promise<boolean | void>
  extra?: ReactNode
  /** What gets the focus back; by default what had it when the dialog opened. */
  opener?: Element
  onClose: () => void
  children?: ReactNode
}

export function Column({ children }: { children: ReactNode }) {
  return <div className="flex min-w-0 flex-col gap-4">{children}</div>
}

export function FormDialog({ onClose, opener, ...props }: Props) {
  useReturnFocus(opener)
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className={props.wide ? 'max-w-3xl' : 'max-w-md'}>
        <Body {...props} onClose={onClose} />
      </DialogPopup>
    </Dialog>
  )
}

function Body({ title, description, submitLabel, done, blocked, destructive, wide, extra, onSubmit, onClose, children }: Props) {
  const { busy, error, message, submit } = useSubmit(async () => {
    if ((await onSubmit()) === false) return
    toastManager.add({ type: 'success', title: done })
    onClose()
  })

  return (
    <>
      <Form className="contents" onSubmit={submit}>
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          {description && <DialogDescription>{description}</DialogDescription>}
        </DialogHeader>
        <DialogPanel className={wide ? 'grid items-start gap-5 md:grid-cols-2' : 'flex flex-col gap-5'}>
          {error && (
            <div className="col-span-full">
              <AuthError error={error} message={message} />
            </div>
          )}
          {children}
        </DialogPanel>
        <DialogFooter>
          <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
          <Button type="submit" variant={destructive ? 'destructive' : 'default'} loading={busy} disabled={blocked}>
            {submitLabel}
          </Button>
        </DialogFooter>
      </Form>
      {extra}
    </>
  )
}
