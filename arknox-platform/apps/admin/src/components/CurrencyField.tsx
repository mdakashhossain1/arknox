import { useMemo } from 'react'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'

type Props = { name: string; label: string; value: string; onValueChange: (value: string) => void; codes?: string[] }

export function CurrencyField({ name, label, value, onValueChange, codes }: Props) {
  const locale = getLocale()
  const options = useMemo(() => {
    const names = new Intl.DisplayNames(locale, { type: 'currency' })
    return (codes ?? Intl.supportedValuesOf('currency')).map((code) => ({ code, label: `${code} · ${names.of(code)}` }))
  }, [locale, codes])

  return (
    <Field name={name} className="min-w-0">
      <FieldLabel>{label}</FieldLabel>
      <Combobox
        items={options}
        value={options.find((option) => option.code === value) ?? null}
        onValueChange={(option) => option && onValueChange(option.code)}
        itemToStringLabel={(option: (typeof options)[number]) => option.label}
        required
      >
        <ComboboxInput />
        <ComboboxPopup>
          <ComboboxEmpty>{m.no_match()}</ComboboxEmpty>
          <ComboboxList>
            {(option: (typeof options)[number]) => (
              <ComboboxItem key={option.code} value={option}>
                {option.label}
              </ComboboxItem>
            )}
          </ComboboxList>
        </ComboboxPopup>
      </Combobox>
      <FieldError match="valueMissing">{m.field_required()}</FieldError>
    </Field>
  )
}
