import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import type { InputProps } from '@/components/ui/input'
import { TextInput } from '../auth/fields'
import { m } from '../paraglide/messages'

export function NameField({ label, ...input }: InputProps & { label: string }) {
  return (
    <Field name="name">
      <FieldLabel>{label}</FieldLabel>
      <TextInput required minLength={2} maxLength={100} autoComplete="off" {...input} />
      <FieldError match="valueMissing">{m.validation_required()}</FieldError>
      <FieldError match="tooShort">{m.validation_name()}</FieldError>
      <FieldError match="patternMismatch">{m.validation_brackets()}</FieldError>
    </Field>
  )
}
