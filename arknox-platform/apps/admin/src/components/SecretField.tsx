import { SquareLock02Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import type { Secret } from '../data'
import { formatDate } from '../format'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

type Props = {
  name: string
  label: string
  hint?: string
  secret: Secret
  value?: string
  required?: boolean
  onValueChange: (value?: string) => void
}

export function SecretField({ name, label, hint, secret, value, required, onValueChange }: Props) {
  const stored = secret.set && value === undefined

  return (
    <Field name={name}>
      <FieldLabel>{label}</FieldLabel>
      {stored ? (
        <div className="flex w-full items-center gap-2 rounded-lg border bg-muted py-1 ps-3 pe-1">
          <Icon icon={SquareLock02Icon} className="size-4 shrink-0 text-muted-foreground" />
          <span className="min-w-0 flex-1 truncate text-sm">
            {secret.updatedAt ? m.secret_changed({ date: formatDate(secret.updatedAt) }) : m.secret_set()}
          </span>
          <Button variant="outline" size="sm" aria-label={`${m.replace()}: ${label}`} onClick={() => onValueChange('')}>
            {m.replace()}
          </Button>
        </div>
      ) : (
        <div className="flex w-full items-center gap-2">
          <Input
            type="password"
            dir="ltr"
            autoComplete="new-password"
            autoFocus={secret.set}
            required={required || secret.set}
            placeholder={secret.set ? undefined : m.secret_not_set()}
            value={value ?? ''}
            onChange={(event) => onValueChange(event.target.value)}
          />
          {secret.set && (
            <Button variant="ghost" size="sm" onClick={() => onValueChange(undefined)}>
              {m.keep_current()}
            </Button>
          )}
        </div>
      )}
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
      {hint && <FieldDescription>{hint}</FieldDescription>}
      <FieldDescription>{m.secret_hint()}</FieldDescription>
    </Field>
  )
}
