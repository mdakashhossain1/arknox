import { ArrowDown01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Select, SelectItem, SelectPopup, SelectPrimitive } from '@/components/ui/select'
import { languages } from './languages'
import { m } from './paraglide/messages'
import { getLocale, setLocale, type Locale } from './paraglide/runtime'

export function LanguageSelect() {
  return (
    <Select items={languages} value={getLocale()} onValueChange={(value) => setLocale(value as Locale)}>
      <SelectPrimitive.Trigger
        aria-label={m.language()}
        className="inline-flex min-h-8 cursor-pointer items-center gap-1 rounded-md outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
      >
        <SelectPrimitive.Value />
        <HugeiconsIcon icon={ArrowDown01Icon} className="size-4" aria-hidden="true" />
      </SelectPrimitive.Trigger>
      <SelectPopup alignItemWithTrigger={false} side="top">
        {languages.map(({ value, label }) => (
          <SelectItem key={value} value={value} lang={value}>
            {label}
          </SelectItem>
        ))}
      </SelectPopup>
    </Select>
  )
}
