import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { minorUnits } from '../data/projectMath'
import { m } from '../paraglide/messages'
import { DecimalInput } from './DecimalInput'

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
      <DecimalInput
        required
        min={0}
        format={{ style: 'currency', currency }}
        value={value === null ? null : value / unit}
        onValueChange={(next) => onValueChange(next === null ? null : Math.round(next * unit))}
      />
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
      {error && <FieldError match>{error}</FieldError>}
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  )
}
