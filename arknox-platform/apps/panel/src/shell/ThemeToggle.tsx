import { Moon02Icon, Sun03Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'
import { setTheme, useTheme } from '../theme'

export function ThemeToggle() {
  const theme = useTheme()
  const dark = theme === 'dark' || (theme === 'system' && !!window.matchMedia?.('(prefers-color-scheme: dark)').matches)
  const label = `${m.theme()}: ${dark ? m.theme_light() : m.theme_dark()}`

  return (
    <Button variant="ghost" size="icon" aria-label={label} title={label} onClick={() => setTheme(dark ? 'light' : 'dark')}>
      <HugeiconsIcon icon={dark ? Sun03Icon : Moon02Icon} className="size-4.5" aria-hidden="true" />
    </Button>
  )
}
