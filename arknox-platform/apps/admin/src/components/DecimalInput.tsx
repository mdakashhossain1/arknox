import type { ComponentProps } from 'react'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { commaDecimal } from '../digits'
import { getLocale } from '../paraglide/runtime'

type Props = Omit<ComponentProps<typeof NumberField>, 'onValueChange' | 'locale'> & { onValueChange: (value: number | null) => void }

/** The field's text after a change; a paste has not reached the field yet. */
function textAfter(event: Event) {
  const { value, selectionStart, selectionEnd } = event.target as HTMLInputElement
  if (event.type !== 'paste') return value
  return value.slice(0, selectionStart ?? 0) + ((event as ClipboardEvent).clipboardData?.getData('text/plain') ?? '') + value.slice(selectionEnd ?? 0)
}

/**
 * A number field that also reads a decimal comma. The field alone takes every comma for a thousands
 * separator, so `12,50` would become 1,250.
 */
export function DecimalInput({ onValueChange, ...props }: Props) {
  // A currency without decimals, like the yen, has no decimal comma either.
  const decimals = new Intl.NumberFormat('en', props.format).resolvedOptions().maximumFractionDigits !== 0
  const read = (text: string) => (decimals ? commaDecimal(text) : undefined)

  return (
    <NumberField
      step="any"
      locale={getLocale()}
      {...props}
      onValueChange={(next, details) => {
        const typed = details.reason.startsWith('input-') ? read(textAfter(details.event)) : undefined
        if (typed === undefined) return onValueChange(next)
        // Leaving the field would write its own reading; without it the value given here is shown.
        if (details.reason === 'input-blur') return details.cancel()
        onValueChange(Number.isNaN(typed) ? null : Math.min(typed, props.max ?? Infinity))
      }}
    >
      <NumberFieldGroup>
        <NumberFieldInput
          className="text-start tabular-nums"
          onKeyDown={(event) => {
            // A step would start from the field's own reading.
            if (['ArrowUp', 'ArrowDown'].includes(event.key) && read(event.currentTarget.value) !== undefined) event.preventDefault()
          }}
        />
      </NumberFieldGroup>
    </NumberField>
  )
}
