import { ViewIcon, ViewOffSlashIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Input, type InputProps } from '@/components/ui/input'
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group'
import { m } from '../paraglide/messages'
import { passwordStrength, type Strength } from './strength'
import { StrengthBar } from './StrengthBar'

const control = 'bg-window has-[input:read-only]:bg-card dark:bg-window'

export function TextInput(props: InputProps) {
  return <Input className={`${control} **:[input]:h-11.5 **:[input]:leading-11.5 **:[input]:px-3.5 sm:text-base`} {...props} />
}

export function EmailField({ busy }: { busy: boolean }) {
  return (
    <Field name="email">
      <FieldLabel>{m.field_email()}</FieldLabel>
      <TextInput
        type="email"
        dir="ltr"
        required
        readOnly={busy}
        autoComplete="email"
        placeholder={m.email_placeholder()}
      />
      <FieldError match="valueMissing">{m.validation_required()}</FieldError>
      <FieldError match="typeMismatch">{m.validation_email()}</FieldError>
    </Field>
  )
}

type PasswordFieldProps = {
  label: string
  busy: boolean
  isNew?: boolean
  name?: string
  error?: string
  onEdit?: () => void
  aside?: ReactNode
  /** The person's name and address, where the form itself does not ask for them. */
  known?: string[]
}

/** The name and address typed in the same form, which make a password easy to guess. */
function namesIn(form: HTMLFormElement | null) {
  const typed = form ? new FormData(form) : undefined
  return ['name', 'email'].map((field) => String(typed?.get(field) ?? ''))
}

export function PasswordField({ label, busy, isNew, aside, name = 'password', error, onEdit, known }: PasswordFieldProps) {
  const [shown, setShown] = useState(false)
  const [strength, setStrength] = useState<Strength>({ filled: 0, weak: false })

  return (
    <Field name={name} invalid={error ? true : undefined} className="grid grid-cols-[1fr_auto] items-center">
      <FieldLabel className="col-start-1 row-start-1">{label}</FieldLabel>
      <InputGroup className={`${control} col-span-2 sm:text-base`}>
        <InputGroupInput
          className="**:[input]:h-11.5 **:[input]:leading-11.5 **:[input]:ps-3.5"
          type={shown ? 'text' : 'password'}
          dir="ltr"
          required
          readOnly={busy}
          minLength={isNew ? 10 : undefined}
          maxLength={128}
          autoComplete={isNew ? 'new-password' : 'current-password'}
          autoCapitalize="none"
          spellCheck={false}
          onChange={(event) => {
            if (isNew) setStrength(passwordStrength(event.target.value, known ?? namesIn(event.target.form)))
            onEdit?.()
          }}
        />
        <InputGroupAddon align="inline-end">
          <Button
            variant="ghost"
            size="icon"
            aria-label={shown ? m.password_hide() : m.password_show()}
            onClick={() => setShown(!shown)}
          >
            <HugeiconsIcon icon={shown ? ViewOffSlashIcon : ViewIcon} aria-hidden="true" />
          </Button>
        </InputGroupAddon>
      </InputGroup>
      {isNew && (
        <>
          <StrengthBar {...strength} />
          <FieldDescription className="col-span-2">{m.password_hint()}</FieldDescription>
        </>
      )}
      <FieldError className="col-span-2" match="valueMissing">
        {m.validation_required()}
      </FieldError>
      <FieldError className="col-span-2" match="tooShort">
        {m.validation_password()}
      </FieldError>
      {error && (
        <FieldError className="col-span-2" match>
          {error}
        </FieldError>
      )}
      {aside && <div className="col-start-2 row-start-1 text-sm">{aside}</div>}
    </Field>
  )
}
