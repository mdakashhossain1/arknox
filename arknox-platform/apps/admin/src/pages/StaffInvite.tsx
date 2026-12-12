import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useState, type FormEvent } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { toastManager } from '@/components/ui/toast'
import { CodeInput } from '../components/CodeInput'
import { Icon } from '../components/Icon'
import { api, staffRoles, type ErrorCode, type StaffRole } from '../data'
import { errorText, roleLabel } from '../labels'
import { m } from '../paraglide/messages'
import { errorCode } from '../useLoad'

const roleHint = { owner: m.role_owner_hint, support: m.role_support_hint, finance: m.role_finance_hint }

type Props = { open: boolean; onClose: () => void; onDone: () => void }

export function StaffInvite({ open, onClose, onDone }: Props) {
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogPopup className="max-w-md">
        <InviteForm onClose={onClose} onDone={onDone} />
      </DialogPopup>
    </Dialog>
  )
}

function InviteForm({ onClose, onDone }: Omit<Props, 'open'>) {
  const [email, setEmail] = useState('')
  const [role, setRole] = useState<StaffRole>('support')
  const [code, setCode] = useState('')
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState<ErrorCode>()

  async function submit(event: FormEvent) {
    event.preventDefault()
    setBusy(true)
    setFailure(undefined)
    try {
      await api.inviteStaff(email.trim(), role, code)
      toastManager.add({ type: 'success', title: m.invite_sent({ email }) })
    } catch (error) {
      const failed = errorCode(error)
      if (failed !== 'email_failed') {
        setFailure(failed)
        setBusy(false)
        return
      }
      toastManager.add({ type: 'error', title: errorText.email_failed() })
    }
    onDone()
    onClose()
  }

  return (
    <Form className="contents" onSubmit={submit}>
      <DialogHeader>
        <DialogTitle>{m.invite_staff()}</DialogTitle>
        <DialogDescription>{m.invite_expiry()}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-5">
        {failure && (
          <Alert variant="error">
            <Icon icon={InformationCircleIcon} />
            <AlertDescription>{errorText[failure]()}</AlertDescription>
          </Alert>
        )}
        <Field name="email">
          <FieldLabel>{m.email()}</FieldLabel>
          <Input type="email" required dir="ltr" autoComplete="off" value={email} onChange={(event) => setEmail(event.target.value)} />
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
          <FieldError match="typeMismatch">{m.email_invalid()}</FieldError>
        </Field>
        <div className="flex flex-col gap-2">
          <p className="font-medium text-sm" id="invite-role">
            {m.column_role()}
          </p>
          <RadioGroup aria-labelledby="invite-role" value={role} onValueChange={(value) => setRole(value as StaffRole)} className="gap-2">
            {staffRoles.map((value) => (
              <Label
                key={value}
                className="flex items-start gap-3 rounded-lg border p-3 hover:bg-muted/60 has-data-checked:border-primary has-data-checked:bg-primary/5"
              >
                <Radio value={value} className="mt-0.5" />
                <span className="flex flex-col gap-1">
                  <span>{roleLabel[value]()}</span>
                  <span className="font-normal text-muted-foreground text-xs">{roleHint[value]()}</span>
                </span>
              </Label>
            ))}
          </RadioGroup>
        </div>
        <CodeInput label={m.your_code()} value={code} onChange={setCode} />
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
        <Button type="submit" loading={busy} disabled={code.length < 6}>
          {m.send_invite()}
        </Button>
      </DialogFooter>
    </Form>
  )
}
