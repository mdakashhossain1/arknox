import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { FormCard } from '../../components/FormCard'
import { MethodName } from '../../components/MethodName'
import { api, type BankTransfer } from '../../data'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'

export function BankTransferSettings({ bankTransfer, reload }: { bankTransfer: BankTransfer; reload: () => void }) {
  const { draft, set, dirty } = useDraft(bankTransfer)

  return (
    <div>
      <FormCard
        title={<MethodName method="bank_transfer" />}
        description={m.bank_description()}
        dirty={dirty}
        onSave={async () => {
          await api.saveBankTransfer({ on: draft.on, instructions: draft.instructions.trim() })
          reload()
        }}
      >
        <Label className="flex items-center justify-between gap-4">
          {m.bank_show()}
          <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
        </Label>
        <Field name="instructions">
          <FieldLabel>{m.bank_instructions()}</FieldLabel>
          <Textarea required={draft.on} dir="auto" rows={6} value={draft.instructions} onChange={(event) => set({ instructions: event.target.value })} />
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
          <FieldDescription>{m.bank_instructions_hint()}</FieldDescription>
        </Field>
      </FormCard>
    </div>
  )
}
