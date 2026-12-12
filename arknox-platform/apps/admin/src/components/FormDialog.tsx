import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../auth/AuthLayout'
import { useSubmit } from '../auth/useSubmit'
import { m } from '../paraglide/messages'

type Props = {
  title: string
  description?: string
  submitLabel: string
  done: string
  blocked?: boolean
  destructive?: boolean
  onSubmit: () => Promise<void>
  onClose: () => void
  children?: ReactNode
}

export function FormDialog({ onClose, ...props }: Props) {
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-md">
        <Body {...props} onClose={onClose} />
      </DialogPopup>
    </Dialog>
  )
}

function Body({ title, description, submitLabel, done, blocked, destructive, onSubmit, onClose, children }: Props) {
  const { busy, error, submit } = useSubmit(async () => {
    await onSubmit()
    toastManager.add({ type: 'success', title: done })
    onClose()
  })

  return (
    <Form className="contents" onSubmit={submit}>
      <DialogHeader>
        <DialogTitle>{title}</DialogTitle>
        {description && <DialogDescription>{description}</DialogDescription>}
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-5">
        <AuthError error={error} />
        {children}
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
        <Button type="submit" variant={destructive ? 'destructive' : 'default'} loading={busy} disabled={blocked}>
          {submitLabel}
        </Button>
      </DialogFooter>
    </Form>
  )
}
