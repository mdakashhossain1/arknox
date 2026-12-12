import type { ComponentProps } from 'react'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { m } from '../paraglide/messages'

type Props = Omit<ComponentProps<typeof Input>, 'value' | 'onChange'> & {
  name: string
  label: string
  hint?: string
  value: string
  onValueChange?: (value: string) => void
}

export function TextField({ name, label, hint, value, onValueChange, className, ...input }: Props) {
  return (
    <Field name={name} className={className}>
      <FieldLabel>{label}</FieldLabel>
      <Input {...input} value={value} onChange={(event) => onValueChange?.(event.target.value)} />
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
      <FieldError match="typeMismatch">{m.invalid_value()}</FieldError>
      <FieldError match="patternMismatch">{m.invalid_value()}</FieldError>
      <FieldError match="rangeOverflow">{m.invalid_value()}</FieldError>
      <FieldError match="rangeUnderflow">{m.invalid_value()}</FieldError>
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  )
}
