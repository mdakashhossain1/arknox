import { ArrowDown01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Select, SelectItem, SelectPopup, SelectPrimitive } from '@/components/ui/select'
import { m } from './paraglide/messages'
import { setTheme, themeLabel, themes, useTheme, type Theme } from './theme'

export function ThemeSelect() {
  const theme = useTheme()
  const items = themes.map((value) => ({ value, label: themeLabel[value]() }))
  return (
    <Select items={items} value={theme} onValueChange={(value) => setTheme(value as Theme)}>
      <SelectPrimitive.Trigger
        aria-label={m.theme()}
        className="inline-flex min-h-8 cursor-pointer items-center gap-1 rounded-md outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
      >
        <SelectPrimitive.Value />
        <HugeiconsIcon icon={ArrowDown01Icon} className="size-4" aria-hidden="true" />
      </SelectPrimitive.Trigger>
      <SelectPopup alignItemWithTrigger={false} side="top">
        {items.map(({ value, label }) => (
          <SelectItem key={value} value={value}>
            {label}
          </SelectItem>
        ))}
      </SelectPopup>
    </Select>
  )
}
