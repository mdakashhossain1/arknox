import { ArrowDown01Icon, SecurityCheckIcon } from '@hugeicons/core-free-icons'
import type { ReactNode } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Card, CardDescription, CardFrame, CardFrameFooter, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Select, SelectItem, SelectPopup, SelectPrimitive } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { Mark, StaffBadge } from '../components/Brand'
import { Icon } from '../components/Icon'
import { usePageTitle } from '../usePageTitle'
import type { ErrorCode } from '../data'
import { errorText } from '../labels'
import { languages } from '../languages'
import { m } from '../paraglide/messages'
import { getLocale, setLocale, type Locale } from '../paraglide/runtime'
import { setTheme, themeLabel, themes, useTheme, type Theme } from '../theme'

type Props = { title: string; description?: ReactNode; wide?: boolean; children: ReactNode }

function ThemeSelect() {
  const theme = useTheme()
  const items = themes.map((value) => ({ value, label: themeLabel[value]() }))
  return (
    <Select items={items} value={theme} onValueChange={(value) => setTheme(value as Theme)}>
      <SelectPrimitive.Trigger
        aria-label={m.theme()}
        className="inline-flex min-h-8 cursor-pointer items-center gap-1 rounded-md px-1 outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
      >
        <SelectPrimitive.Value />
        <Icon icon={ArrowDown01Icon} className="size-4" />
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

export function AuthLayout({ title, description, wide, children }: Props) {
  usePageTitle(title)
  return (
    <main className="flex min-h-svh flex-col items-center justify-center gap-6 px-4 py-10">
      <div className="flex items-center gap-2.5">
        <Mark className="size-9" />
        <span className="font-bold text-xl tracking-tight" translate="no">
          Arknox
        </span>
        <StaffBadge />
      </div>
      <CardFrame className={cn('w-full', wide ? 'max-w-xl' : 'max-w-sm')}>
        <Card>
          <CardHeader>
            <CardTitle className="text-xl" render={<h1 />}>
              {title}
            </CardTitle>
            {description && <CardDescription>{description}</CardDescription>}
          </CardHeader>
          <CardPanel className="flex flex-col gap-5">{children}</CardPanel>
        </Card>
        <CardFrameFooter className="flex items-center justify-center gap-2 px-4 py-3 text-muted-foreground text-xs">
          <Icon icon={SecurityCheckIcon} className="size-4 shrink-0" />
          {m.staff_only_note()}
        </CardFrameFooter>
      </CardFrame>
      <div className="flex items-center gap-4 text-muted-foreground text-sm">
        <Select items={languages} value={getLocale()} onValueChange={(value) => setLocale(value as Locale)}>
          <SelectPrimitive.Trigger
            aria-label={m.language()}
            className="inline-flex min-h-8 cursor-pointer items-center gap-1 rounded-md px-1 outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
          >
            <SelectPrimitive.Value />
            <Icon icon={ArrowDown01Icon} className="size-4" />
          </SelectPrimitive.Trigger>
          <SelectPopup alignItemWithTrigger={false} side="top">
            {languages.map(({ value, label }) => (
              <SelectItem key={value} value={value} lang={value}>
                {label}
              </SelectItem>
            ))}
          </SelectPopup>
        </Select>
        <ThemeSelect />
      </div>
    </main>
  )
}

/** `message` says more than the code's own text, such as what a quotation still needs. */
export function AuthError({ error, message }: { error?: ErrorCode; message?: string }) {
  if (!error) return null
  return (
    <Alert variant="error">
      <Icon icon={SecurityCheckIcon} />
      <AlertDescription>{message ?? errorText[error]()}</AlertDescription>
    </Alert>
  )
}
