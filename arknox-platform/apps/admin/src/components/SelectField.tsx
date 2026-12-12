import type { ReactNode } from 'react'
import { Field, FieldLabel } from '@/components/ui/field'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'

type Props<T extends string> = {
  name: string
  label: string
  value: T
  items: { value: T; label: ReactNode }[]
  onValueChange: (value: T) => void
  className?: string
}

export function SelectField<T extends string>({ name, label, value, items, onValueChange, className }: Props<T>) {
  return (
    <Field name={name} className={className}>
      <FieldLabel>{label}</FieldLabel>
      <Select items={items} value={value} onValueChange={(next) => onValueChange(next as T)}>
        <SelectTrigger>
          <SelectValue />
        </SelectTrigger>
        <SelectPopup alignItemWithTrigger={false}>
          {items.map((item) => (
            <SelectItem key={item.value} value={item.value}>
              {item.label}
            </SelectItem>
          ))}
        </SelectPopup>
      </Select>
    </Field>
  )
}
