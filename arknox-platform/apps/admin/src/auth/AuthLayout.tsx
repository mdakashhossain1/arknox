import { ArrowDown01Icon, SecurityCheckIcon } from '@hugeicons/core-free-icons'
import type { ReactNode } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Card, CardDescription, CardFrame, CardFrameFooter, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Select, SelectItem, SelectPopup, SelectPrimitive } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { Mark, StaffBadge } from '../components/Brand'
import { Icon } from '../components/Icon'
import { SamplePreview } from './SamplePreview'
import { usePageTitle } from '../usePageTitle'
import type { ErrorCode } from '../data'
import { errorText } from '../labels'
import { languages } from '../languages'
import { m } from '../paraglide/messages'
import { getLocale, setLocale, type Locale } from '../paraglide/runtime'
import { SeasonLook } from '../season/SeasonLook'
import { SeasonSwitch } from '../season/SeasonSwitch'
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
    <div className="isolate grid min-h-svh bg-background lg:grid-cols-[minmax(28rem,2fr)_3fr]">
      <SeasonLook />
      <div className="flex min-w-0 flex-col gap-6 px-4 py-8 sm:px-10">
        <header className="flex items-center gap-2.5">
          <Mark className="size-9" />
          <span className="font-bold text-xl tracking-tight" translate="no">
            Arknox
          </span>
          <StaffBadge />
        </header>
        <main className="flex flex-1 flex-col items-center justify-start sm:justify-center">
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
        </main>
        <footer className="flex items-center gap-4 text-muted-foreground text-sm">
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
          <SeasonSwitch />
        </footer>
      </div>
      <aside className="hidden min-w-0 flex-col gap-8 overflow-hidden border-s bg-stage px-10 py-16 lg:flex xl:px-16 xl:py-20">
        <p className="max-w-lg text-balance font-extrabold text-4xl leading-[1.1] tracking-tight xl:text-[3.25rem]">
          {m.authside_headline()}
        </p>
        <SamplePreview />
      </aside>
    </div>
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
