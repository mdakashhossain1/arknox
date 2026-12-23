import { Calendar03Icon } from '@hugeicons/core-free-icons'
import { useId, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Calendar } from '@/components/ui/calendar'
import { Popover, PopoverPopup, PopoverTrigger } from '@/components/ui/popover'
import { formatDueDate } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { calendarLocales } from './calendarLocales'
import { Icon } from './Icon'

type Props = {
  label: string
  value?: string
  onValueChange: (value: string | undefined) => void
  /** Choosing the selected day again keeps it, where it would empty an optional date. */
  required?: boolean
  max?: string
  error?: string
  className?: string
}

const toDate = (value: string) => {
  const [year, month, day] = value.split('-').map(Number)
  return new Date(year!, month! - 1, day)
}

const toValue = (date: Date) =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`

export function DateField({ label, value, onValueChange, required, max, error, className }: Props) {
  const id = useId()
  const [open, setOpen] = useState(false)
  const selected = value ? toDate(value) : undefined

  return (
    <div className={className}>
      <p id={id} className="mb-2 font-medium text-sm">
        {label}
      </p>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger
          render={<Button variant="outline" className="w-full justify-start font-normal" aria-describedby={error ? `${id} ${id}-error` : id} aria-invalid={error ? true : undefined} />}
        >
          <Icon icon={Calendar03Icon} />
          {value ? formatDueDate(value) : <span className="text-muted-foreground">{m.pick_date()}</span>}
        </PopoverTrigger>
        <PopoverPopup align="start">
          <Calendar
            mode="single"
            locale={calendarLocales[getLocale()]}
            selected={selected}
            defaultMonth={selected}
            disabled={max ? { after: toDate(max) } : undefined}
            onSelect={(date) => {
              if (date || !required) onValueChange(date && toValue(date))
              setOpen(false)
            }}
          />
        </PopoverPopup>
      </Popover>
      {error && (
        <p id={`${id}-error`} className="mt-2 text-destructive-foreground text-xs">
          {error}
        </p>
      )}
    </div>
  )
}
