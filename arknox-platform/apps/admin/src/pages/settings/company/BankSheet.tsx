import { useState, type FormEvent } from 'react'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { Sheet, SheetClose, SheetFooter, SheetHeader, SheetPanel, SheetPopup, SheetTitle } from '@/components/ui/sheet'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { ActionDialog, type Action } from '../../../components/ActionDialog'
import { LoadFailure } from '../../../components/states'
import { api, bankAccountFields, type BankAccountField, type BankTransfer } from '../../../data'
import { m } from '../../../paraglide/messages'
import { useCodeSave } from '../../../useCodeSave'
import { useLoad } from '../../../useLoad'

type Props = { open: boolean; onOpenChange: (open: boolean) => void; onSaved: () => void }

// The order the owner approved, which differs from the old billing form.
const order: BankAccountField[] = ['holder', 'bankName', 'accountNumber', 'ifsc', 'swift', 'upiId']

type Rule = { label: () => string; required?: boolean; maxLength: number; pattern?: string; dir: 'auto' | 'ltr' }

// The same limits the server checks (company.rs clean_bank), so a mistake shows on its field
// before the authenticator code is asked for. Spaces inside the codes are removed by the server.
const rules: Record<BankAccountField, Rule> = {
  holder: { label: m.company_bank_holder, required: true, maxLength: 100, pattern: '.*\\S.*', dir: 'auto' },
  bankName: { label: m.bank_name, maxLength: 100, dir: 'auto' },
  accountNumber: { label: m.bank_account_number, required: true, maxLength: 42, pattern: '\\s*[A-Za-z0-9][A-Za-z0-9 ]*\\s*', dir: 'ltr' },
  ifsc: { label: m.company_bank_ifsc, maxLength: 15, pattern: '\\s*[A-Za-z]{4}0[A-Za-z0-9]{6}\\s*', dir: 'ltr' },
  swift: { label: m.bank_swift, maxLength: 15, pattern: '\\s*([A-Za-z0-9]{8}|[A-Za-z0-9]{11})\\s*', dir: 'ltr' },
  upiId: { label: m.company_bank_upi, maxLength: 100, dir: 'ltr' },
}

const empty = (on: boolean): BankTransfer => ({ on, holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '', instructions: '' })

const hasAccount = (bank: BankTransfer) => bankAccountFields.some((field) => bank[field].trim() !== '') || bank.instructions.trim() !== ''

export function BankSheet({ open, onOpenChange, onSaved }: Props) {
  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetPopup>
        {/* The popup unmounts once closed, so each opening loads the account afresh. */}
        <BankForm onClose={() => onOpenChange(false)} onSaved={onSaved} />
      </SheetPopup>
    </Sheet>
  )
}

function BankForm({ onClose, onSaved }: { onClose: () => void; onSaved: () => void }) {
  const { data, error, reload } = useLoad(api.bankTransfer, 'bank-transfer')

  return (
    <>
      <SheetHeader>
        <SheetTitle>{m.company_bank()}</SheetTitle>
      </SheetHeader>
      {error ? (
        <SheetPanel>
          <LoadFailure error={error} onRetry={reload} />
        </SheetPanel>
      ) : data ? (
        <Fields loaded={data} onClose={onClose} onSaved={onSaved} />
      ) : (
        <SheetPanel className="flex flex-col gap-5" aria-busy="true">
          {order.map((field) => (
            <Skeleton key={field} className="h-14 rounded-lg" />
          ))}
        </SheetPanel>
      )}
    </>
  )
}

function Fields({ loaded, onClose, onSaved }: { loaded: BankTransfer; onClose: () => void; onSaved: () => void }) {
  const [draft, setDraft] = useState(loaded)
  const [ask, codeDialog] = useCodeSave()
  const [action, setAction] = useState<Action>()
  const set = (changes: Partial<BankTransfer>) => setDraft((current) => ({ ...current, ...changes }))

  // `on` (clients may pay by bank transfer) has no server side yet, so it goes back as loaded.
  async function save(next: BankTransfer, code: string) {
    await api.saveBankTransfer({ ...next, on: loaded.on }, code)
    onSaved()
    onClose()
  }

  function submit(event: FormEvent) {
    event.preventDefault()
    const next = { ...draft, instructions: draft.instructions.trim() }
    for (const field of bankAccountFields) next[field] = draft[field].trim()
    void ask((code) => save(next, code))
  }

  function remove() {
    setAction({
      title: m.company_bank_remove_title(),
      description: m.company_bank_remove_description(),
      submitLabel: m.remove(),
      destructive: true,
      reason: false,
      code: true,
      done: m.company_bank_removed(),
      run: ({ code }) => save(empty(loaded.on), code),
    })
  }

  return (
    <>
      <Form className="contents" onSubmit={submit}>
        <SheetPanel className="flex flex-col gap-5">
          {order.map((field) => {
            const rule = rules[field]
            return (
              <Field key={field} name={field}>
                <FieldLabel>
                  {rule.label()}
                  {rule.required && (
                    <span aria-hidden="true" className="text-destructive-foreground">
                      *
                    </span>
                  )}
                </FieldLabel>
                <Input
                  value={draft[field]}
                  onChange={(event) => set({ [field]: event.target.value })}
                  required={rule.required}
                  pattern={rule.pattern}
                  maxLength={rule.maxLength}
                  dir={rule.dir}
                  autoComplete="off"
                  spellCheck={false}
                />
                <FieldError match="valueMissing">{m.field_required()}</FieldError>
                <FieldError match="patternMismatch">{m.invalid_value()}</FieldError>
              </Field>
            )
          })}
          <Field name="instructions">
            <FieldLabel>{m.company_bank_note()}</FieldLabel>
            <Textarea dir="auto" rows={3} maxLength={1000} value={draft.instructions} onChange={(event) => set({ instructions: event.target.value })} />
            <FieldDescription>{m.company_bank_note_hint()}</FieldDescription>
          </Field>
        </SheetPanel>
        <SheetFooter className="sm:items-center">
          {hasAccount(loaded) && (
            <Button type="button" variant="destructive-outline" className="sm:me-auto" onClick={remove}>
              {m.company_bank_remove()}
            </Button>
          )}
          <SheetClose render={<Button type="button" variant="ghost" />}>{m.cancel()}</SheetClose>
          <Button type="submit">{m.company_bank_save()}</Button>
        </SheetFooter>
      </Form>
      {/* Inside the sheet, so each dialog opens as a child of it and does not close it; outside
          the form, so the dialog's own submit does not reach this form. */}
      {codeDialog}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
