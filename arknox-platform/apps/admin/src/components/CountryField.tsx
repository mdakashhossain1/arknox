import { useMemo } from 'react'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { countryCodes } from '../data/regions'
import { formatCountry } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'

type Props = { name: string; label: string; value: string; onValueChange: (value: string) => void }
type Option = { code: string; label: string }

export function CountryField({ name, label, value, onValueChange }: Props) {
  const locale = getLocale()
  const options = useMemo(() => {
    const collator = new Intl.Collator(locale)
    return countryCodes.map((code) => ({ code, label: formatCountry(code) })).sort((a, b) => collator.compare(a.label, b.label))
  }, [locale])

  return (
    <Field name={name} className="min-w-0">
      <FieldLabel>{label}</FieldLabel>
      <Combobox
        items={options}
        value={options.find((option) => option.code === value) ?? null}
        onValueChange={(option) => option && onValueChange(option.code)}
        itemToStringLabel={(option: Option) => option.label}
        required
      >
        <ComboboxInput />
        <ComboboxPopup>
          <ComboboxEmpty>{m.no_match()}</ComboboxEmpty>
          <ComboboxList>
            {(option: Option) => (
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
