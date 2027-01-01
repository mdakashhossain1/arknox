import { Search01Icon } from '@hugeicons/core-free-icons'
import { Suspense, useEffect, useRef, useState } from 'react'
import { Outlet, useLocation } from 'react-router'
import { Button } from '@/components/ui/button'
import { Kbd } from '@/components/ui/kbd'
import { Separator } from '@/components/ui/separator'
import { SidebarInset, SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar'
import { Spinner } from '@/components/ui/spinner'
import { useMediaQuery } from '@/hooks/use-media-query'
import { cn } from '@/lib/utils'
import { Mark, StaffBadge } from '../components/Brand'
import { Icon } from '../components/Icon'
import { SampleBadge } from '../components/SampleBadge'
import { m } from '../paraglide/messages'
import { SeasonLook } from '../season/SeasonLook'
import { AppSidebar } from './AppSidebar'
import { NavProgress } from './NavProgress'
import { Find } from './Find'
import { showsSampleData } from './sample'
import { SessionGuard } from './SessionGuard'
import { ThemeToggle } from './ThemeToggle'
import { UserMenu } from './UserMenu'

const sidebarKey = 'arknox.admin.sidebar'
const shortcut = navigator.platform.startsWith('Mac') ? '⌘K' : 'Ctrl K'

export function Shell() {
  const [open, setOpen] = useState(() => localStorage.getItem(sidebarKey) !== 'closed')
  const [finding, setFinding] = useState(false)
  const scroller = useRef<HTMLDivElement>(null)
  const { pathname } = useLocation()
  const sample = showsSampleData(pathname)
  const mobile = useMediaQuery('max-md')

  useEffect(() => {
    scroller.current?.scrollTo(0, 0)
  }, [pathname])

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key.toLowerCase() === 'k' && (event.ctrlKey || event.metaKey)) {
        event.preventDefault()
        setFinding((value) => !value)
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  function changeOpen(next: boolean) {
    localStorage.setItem(sidebarKey, next ? 'open' : 'closed')
    setOpen(next)
  }

  return (
    <SidebarProvider open={open} onOpenChange={changeOpen} className="h-svh min-h-0 overflow-hidden">
      <a
        href="#content"
        className="sr-only z-50 rounded-md bg-primary px-3 py-2 text-primary-foreground text-sm focus:not-sr-only focus:absolute focus:start-3 focus:top-3"
      >
        {m.skip_to_content()}
      </a>
      <AppSidebar />
      <SidebarInset className="isolate min-h-0 min-w-0 overflow-hidden bg-stage">
        <SeasonLook />
        <header className="flex h-14 shrink-0 items-center gap-2 border-b bg-background px-3 max-md:border-sidebar-border max-md:bg-sidebar max-md:text-sidebar-foreground md:px-4">
          <div className={cn('contents', mobile && 'dark')}>
            <SidebarTrigger />
            <Separator orientation="vertical" className="me-1 h-5 max-md:hidden" />
            <span className="flex items-center gap-2 md:hidden">
              <Mark className="size-7" />
              <StaffBadge className="border-sidebar-ring/50 bg-sidebar-ring/10 text-sidebar-ring dark:bg-sidebar-ring/10" />
            </span>
            <Button
              variant="outline"
              className="w-full max-w-md justify-start gap-2 font-normal text-muted-foreground max-md:hidden"
              onClick={() => setFinding(true)}
            >
              <Icon icon={Search01Icon} />
              <span className="flex-1 truncate text-start">{m.find_placeholder()}</span>
              <Kbd dir="ltr">
                {shortcut}
              </Kbd>
            </Button>
            <div className="ms-auto flex items-center gap-2">
              <Button variant="ghost" size="icon" className="md:hidden" aria-label={m.find()} onClick={() => setFinding(true)}>
                <Icon icon={Search01Icon} />
              </Button>
              {sample && <SampleBadge />}
              <ThemeToggle />
              <UserMenu />
            </div>
          </div>
        </header>
        <div ref={scroller} id="content" tabIndex={-1} className="min-h-0 flex-1 overflow-y-auto outline-none [scrollbar-color:var(--border)_transparent] [scrollbar-width:thin]">
          <div className="flex w-full flex-col gap-6 p-4 md:p-8 2xl:px-12">
            <NavProgress />
            <Suspense fallback={<Spinner className="mx-auto my-16 size-6" />}>
              <Outlet />
            </Suspense>
          </div>
        </div>
      </SidebarInset>
      <Find open={finding} onOpenChange={setFinding} />
      <SessionGuard />
    </SidebarProvider>
  )
}
