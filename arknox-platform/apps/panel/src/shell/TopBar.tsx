import { Logo } from '@/components/Logo'
import { Search01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Kbd } from '@/components/ui/kbd'
import { m } from '../paraglide/messages'
import { AccountMenu } from './AccountMenu'
import { Notifications } from './Notifications'
import { OrganizationSwitcher } from './OrganizationSwitcher'
import { usePanel } from './panel'

const findShortcut = () => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘ K' : 'Ctrl K')

export function TopBar() {
  const { current, openFind } = usePanel()

  return (
    <header className="shrink-0 border-b bg-window px-4 sm:px-6 lg:px-10">
      <div className="mx-auto flex h-14 w-full max-w-400 items-center gap-2 sm:h-20 md:grid md:grid-cols-[1fr_auto_auto] md:gap-4 lg:grid-cols-[1fr_auto_1fr] lg:gap-6">
        <div className="flex min-w-0 items-center gap-2 sm:gap-4">
          <Link
            to={current ? `/o/${current.pid}` : '/'}
            aria-label={m.home_link()}
            className="flex shrink-0 items-center gap-2 rounded-md text-lg font-bold tracking-tight sm:text-xl"
            dir="ltr"
          >
            <Logo className="size-7" />
            Arknox
          </Link>
          <span aria-hidden="true" className="h-6 w-px shrink-0 bg-border" />
          <OrganizationSwitcher />
        </div>
        <button
          type="button"
          onClick={openFind}
          aria-keyshortcuts="Control+K Meta+K"
          className="hidden h-11 w-48 cursor-pointer items-center justify-between rounded-[10px] border bg-window ps-4 pe-3 text-muted-foreground shadow-xs/5 outline-none transition-[border-color,box-shadow] hover:border-foreground/25 hover:shadow-sm/5 focus-visible:ring-2 focus-visible:ring-ring md:flex lg:w-[min(32.5rem,40vw)]"
        >
          {m.find()}
          <Kbd dir="ltr">{findShortcut()}</Kbd>
        </button>
        <div className="ms-auto flex shrink-0 items-center gap-1.5 md:justify-self-end">
          <Button variant="ghost" size="icon-lg" className="md:hidden" aria-label={m.find()} onClick={openFind}>
            <HugeiconsIcon icon={Search01Icon} aria-hidden="true" />
          </Button>
          <Notifications />
          <AccountMenu />
        </div>
      </div>
    </header>
  )
}
