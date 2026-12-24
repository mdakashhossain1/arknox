import { useState, type FormEvent, type ReactElement, type ReactNode } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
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
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import { toastManager } from '@/components/ui/toast'
import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import type { ErrorCode } from '../data'
import { errorMessage } from '../errorMessage'
import { errorText } from '../labels'
import { m } from '../paraglide/messages'
import { reasonLimit, reasonProblem, reasonToSend } from '../reason'
import { errorCode } from '../useLoad'
import { CodeInput } from './CodeInput'
import { Icon } from './Icon'

export type Action = {
  title: string
  description: string
  submitLabel: string
  destructive?: boolean
  reason?: boolean
  typeToConfirm?: string
  code?: boolean
  done: string
  run: (values: { reason: string; code: string }) => Promise<void>
}

/** Failures that mean the page behind the dialog is out of date, so it is read again. */
const outdated: ErrorCode[] = ['already_revoked', 'already_reversed', 'last_owner', 'not_found']

type Props = { action?: Action; onClose: () => void; onDone: () => void; children?: ReactNode }

export function ActionDialog({ action, onClose, onDone }: Props) {
  const [shown, setShown] = useState(action)
  if (action && action !== shown) setShown(action)

  return (
    <Dialog open={!!action} onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-md">{shown && <ActionForm key={shown.title} action={shown} onClose={onClose} onDone={onDone} />}</DialogPopup>
    </Dialog>
  )
}

function ActionForm({ action, onClose, onDone }: { action: Action; onClose: () => void; onDone: () => void }): ReactElement {
  const [reason, setReason] = useState('')
  const [typed, setTyped] = useState('')
  const [code, setCode] = useState('')
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState<string>()

  const blocked = (!!action.typeToConfirm && typed.trim() !== action.typeToConfirm) || (!!action.code && code.length < 6)

  async function submit(event: FormEvent) {
    event.preventDefault()
    setBusy(true)
    setFailure(undefined)
    try {
      await action.run({ reason: reasonToSend(reason), code })
      toastManager.add({ type: 'success', title: action.done })
      onDone()
      onClose()
    } catch (error) {
      const failed = errorCode(error)
      // The change is saved; only the mail failed, so repeating it would not help.
      if (failed === 'email_failed') {
        toastManager.add({ type: 'error', title: errorText.email_failed() })
        onDone()
        onClose()
        return
      }
      if (outdated.includes(failed)) onDone()
      setFailure(errorMessage(error))
      setBusy(false)
    }
  }

  return (
    <Form className="contents" onSubmit={submit}>
      <DialogHeader>
        <DialogTitle>{action.title}</DialogTitle>
        <DialogDescription>{action.description}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-4">
        {failure && (
          <Alert variant="error">
            <Icon icon={InformationCircleIcon} />
            <AlertDescription>{failure}</AlertDescription>
          </Alert>
        )}
        {action.reason !== false && (
          <Field name="reason" validate={reasonProblem}>
            <FieldLabel>{m.reason_label()}</FieldLabel>
            <Textarea required dir="auto" maxLength={reasonLimit} value={reason} onChange={(event) => setReason(event.target.value)} />
            <FieldError match="valueMissing">{m.reason_required()}</FieldError>
            <FieldError match="customError">{m.reason_required()}</FieldError>
            <FieldDescription>{m.reason_hint()}</FieldDescription>
          </Field>
        )}
        {action.typeToConfirm && (
          <Field name="confirm">
            <FieldLabel>{m.type_to_confirm({ name: action.typeToConfirm })}</FieldLabel>
            <Input value={typed} onChange={(event) => setTyped(event.target.value)} autoComplete="off" />
          </Field>
        )}
        {action.code && <CodeInput label={m.your_code()} value={code} onChange={setCode} />}
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
        <Button type="submit" variant={action.destructive ? 'destructive' : 'default'} loading={busy} disabled={blocked}>
          {action.submitLabel}
        </Button>
      </DialogFooter>
    </Form>
  )
}
