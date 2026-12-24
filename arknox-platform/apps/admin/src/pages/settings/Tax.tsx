import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { DecimalInput } from '../../components/DecimalInput'
import { FormCard } from '../../components/FormCard'
import { api, type Settings } from '../../data'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'

export function Tax({ settings, reload }: { settings: Settings; reload: () => void }) {
  const { draft, set, dirty } = useDraft<{ percent: number | null }>({ percent: settings.taxRate / 100 })

  return (
    <FormCard
      title={m.tax_title()}
      description={m.tax_description()}
      dirty={dirty && draft.percent !== null}
      onSave={async () => {
        await api.saveTaxRate(Math.round(draft.percent! * 100))
        reload()
      }}
    >
      <Field name="rate" className="max-w-40">
        <FieldLabel>{m.tax_rate()}</FieldLabel>
        <DecimalInput
          required
          min={0}
          max={100}
          format={{ maximumFractionDigits: 2 }}
          value={draft.percent}
          onValueChange={(percent) => set({ percent })}
        />
        <FieldError match="valueMissing">{m.field_required()}</FieldError>
        <FieldDescription>{m.tax_rate_hint()}</FieldDescription>
      </Field>
    </FormCard>
  )
}
