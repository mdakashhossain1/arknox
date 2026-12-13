import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { minorUnits } from '../data/projectMath'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'

type Props = {
  name: string
  label: string
  currency: string
  value: number | null
  onValueChange: (value: number | null) => void
  hint?: string
  error?: string
  className?: string
}

export function MoneyField({ name, label, currency, value, onValueChange, hint, error, className }: Props) {
  const unit = minorUnits(currency)
  return (
    <Field name={name} invalid={!!error} className={className}>
      <FieldLabel>{label}</FieldLabel>
      <NumberField
        required
        min={0}
        step="any"
        locale={getLocale()}
        format={{ style: 'currency', currency }}
        value={value === null ? null : value / unit}
        onValueChange={(next) => onValueChange(next === null ? null : Math.round(next * unit))}
      >
        <NumberFieldGroup>
          <NumberFieldInput className="text-start tabular-nums" />
        </NumberFieldGroup>
      </NumberField>
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
      {error && <FieldError match>{error}</FieldError>}
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  )
}
