import { ViewIcon, ViewOffSlashIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group'
import { Icon } from '../components/Icon'
import { m } from '../paraglide/messages'

type Props = {
  label: string
  name?: string
  hint?: string
  isNew?: boolean
  autoComplete?: string
  value?: string
  onValueChange?: (value: string) => void
  validate?: (value: unknown) => string | null
}

export function PasswordField({ label, name = 'password', hint, isNew, autoComplete, value, onValueChange, validate }: Props) {
  const [visible, setVisible] = useState(false)
  return (
    <Field name={name} validate={validate}>
      <FieldLabel>{label}</FieldLabel>
      <InputGroup>
        <InputGroupInput
          type={visible ? 'text' : 'password'}
          required
          minLength={isNew ? 12 : undefined}
          maxLength={isNew ? 128 : undefined}
          autoComplete={autoComplete ?? (isNew ? 'new-password' : 'current-password')}
          value={value}
          onChange={(event) => onValueChange?.(event.target.value)}
          dir="ltr"
        />
        <InputGroupAddon align="inline-end">
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={visible ? m.password_hide() : m.password_show()}
            aria-pressed={visible}
            onClick={() => setVisible(!visible)}
          >
            <Icon icon={visible ? ViewOffSlashIcon : ViewIcon} />
          </Button>
        </InputGroupAddon>
      </InputGroup>
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
      <FieldError match="tooShort">{m.password_too_short()}</FieldError>
      {validate && <FieldError match="customError" />}
      {hint && <FieldDescription>{hint}</FieldDescription>}
    </Field>
  )
}
