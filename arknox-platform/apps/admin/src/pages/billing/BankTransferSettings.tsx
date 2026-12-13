import { useState } from 'react'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormCard } from '../../components/FormCard'
import { MethodName } from '../../components/MethodName'
import { RichTextEditor } from '../../components/RichTextEditor'
import { TextField } from '../../components/TextField'
import { api, bankAccountFields, type BankAccountField, type BankTransfer } from '../../data'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'

const fieldLabel: Record<BankAccountField, () => string> = {
  holder: m.bank_holder,
  bankName: m.bank_name,
  accountNumber: m.bank_account_number,
  ifsc: m.bank_ifsc,
  upiId: m.bank_upi,
  swift: m.bank_swift,
}

export function BankTransferSettings({ bankTransfer, reload }: { bankTransfer: BankTransfer; reload: () => void }) {
  const { draft, saved, dirty, set, commit } = useDraft(bankTransfer)
  const [action, setAction] = useState<Action>()

  async function save(code: string) {
    const next = { ...draft }
    for (const field of bankAccountFields) next[field] = draft[field].trim()
    await api.saveBankTransfer(next, code)
    commit(next)
    reload()
  }

  async function submit() {
    const changed = [
      ...(draft.on !== saved.on ? [`${m.bank_show()}: ${draft.on ? m.bank_on() : m.bank_off()}`] : []),
      ...bankAccountFields
        .filter((field) => draft[field].trim() !== saved[field])
        .map((field) => `${fieldLabel[field]()}: \u2068${draft[field].trim() || m.bank_removed()}\u2069`),
      ...(draft.instructions !== saved.instructions ? [m.bank_instructions()] : []),
    ]
    setAction({
      title: m.bank_confirm_title(),
      description: changed.join(' · '),
      submitLabel: m.bank_confirm_submit(),
      destructive: true,
      reason: false,
      code: true,
      done: m.saved(),
      run: ({ code }) => save(code),
    })
    return false
  }

  return (
    <>
      <FormCard title={<MethodName method="bank_transfer" />} description={m.bank_description()} dirty={dirty} onSave={submit}>
        <Label className="flex items-center justify-between gap-4">
          {m.bank_show()}
          <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
        </Label>
        <div className="grid items-start gap-5 @xl:grid-cols-2">
          {bankAccountFields.map((field) => (
            <TextField
              key={field}
              name={field}
              label={fieldLabel[field]()}
              dir={field === 'holder' || field === 'bankName' ? 'auto' : 'ltr'}
              autoComplete="off"
              maxLength={120}
              required={draft.on && (field === 'holder' || field === 'accountNumber')}
              pattern={draft.on && (field === 'holder' || field === 'accountNumber') ? '.*\\S.*' : undefined}
              value={draft[field]}
              onValueChange={(value) => set({ [field]: value })}
            />
          ))}
        </div>
        <RichTextEditor
          label={m.bank_instructions()}
          hint={m.bank_instructions_hint()}
          value={draft.instructions}
          onValueChange={(instructions) => set({ instructions })}
        />
      </FormCard>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
