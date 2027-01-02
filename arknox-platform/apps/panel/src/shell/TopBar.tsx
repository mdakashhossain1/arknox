import {
  CloudServerIcon,
  Home01Icon,
  Invoice01Icon,
  KanbanIcon,
  Key01Icon,
  Menu01Icon,
  RepeatIcon,
  Search01Icon,
  SecurityCheckIcon,
  Settings01Icon,
  ShoppingBag02Icon,
  UserGroupIcon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useState } from 'react'
import { Link, useLocation } from 'react-router'
import { Logo } from '@/components/Logo'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Kbd } from '@/components/ui/kbd'
import { Sheet, SheetHeader, SheetPanel, SheetPopup, SheetTitle, SheetTrigger } from '@/components/ui/sheet'
import { cn } from '@/lib/utils'
import { m } from '../paraglide/messages'
import { productGroups } from '../products'
import { AccountMenu } from './AccountMenu'
import { AllToolsMenu } from './AllToolsMenu'
import { Notifications } from './Notifications'
import { OrganizationSwitcher } from './OrganizationSwitcher'
import { canManage, usePanel } from './panel'
import { ThemeToggle } from './ThemeToggle'

const findShortcut = () => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘K' : 'Ctrl K')

type NavLinkItem = { id: string; path: string; label: () => string; icon: IconSvgElement; managerOnly?: boolean }

const pinnedTabs: NavLinkItem[] = [
  { id: 'home', path: '', label: m.menu_home, icon: Home01Icon },
  { id: 'projects', path: 'projects', label: m.menu_projects, icon: KanbanIcon, managerOnly: true },
  { id: 'balance', path: 'balance', label: m.menu_balance, icon: Wallet01Icon, managerOnly: true },
  { id: 'store', path: 'store', label: m.menu_store, icon: ShoppingBag02Icon, managerOnly: true },
]

const drawerLive: NavLinkItem[] = [
  { id: 'home', path: '', label: m.menu_home, icon: Home01Icon },
  { id: 'projects', path: 'projects', label: m.menu_projects, icon: KanbanIcon, managerOnly: true },
  { id: 'services', path: 'services', label: m.menu_services, icon: RepeatIcon, managerOnly: true },
  { id: 'store', path: 'store', label: m.menu_store, icon: ShoppingBag02Icon, managerOnly: true },
  { id: 'hosting', path: 'hosting', label: m.menu_hosting, icon: CloudServerIcon, managerOnly: true },
  { id: 'balance', path: 'balance', label: m.menu_balance, icon: Wallet01Icon, managerOnly: true },
  { id: 'payments', path: 'payments', label: m.menu_payments, icon: Invoice01Icon, managerOnly: true },
  { id: 'keys', path: 'keys', label: m.menu_api_keys, icon: Key01Icon, managerOnly: true },
  { id: 'identity', path: 'identity', label: m.menu_identity, icon: SecurityCheckIcon, managerOnly: true },
  { id: 'members', path: 'members', label: m.members, icon: UserGroupIcon },
  { id: 'settings', path: 'settings', label: m.organization_settings, icon: Settings01Icon },
]

const soonProducts = productGroups.flatMap((g) => g.products).filter((p) => !['keys', 'projects', 'services', 'store', 'hosting', 'balance'].includes(p.id))

export function TopBar({ allToolsOpen, setAllToolsOpen }: { allToolsOpen: boolean; setAllToolsOpen: (open: boolean) => void }) {
  const { current, openFind } = usePanel()
  const { pathname } = useLocation()
  const [mobileOpen, setMobileOpen] = useState(false)
  const manages = !!current && canManage(current)
  const base = current ? `/o/${current.pid}` : '/'

  const isActive = (path: string) => {
    const target = path ? `${base}/${path}` : base
    return path ? pathname === target || pathname.startsWith(`${target}/`) : pathname === target
  }

  return (
    <header className="sticky top-0 z-40 shrink-0 border-b bg-background/95 backdrop-blur-sm">
      <div className="mx-auto flex h-14 w-full max-w-[1440px] items-center gap-2 px-3 sm:px-6 lg:grid lg:grid-cols-[1fr_auto_1fr] lg:gap-4 lg:px-8">
        <div className="flex min-w-0 items-center gap-2 sm:gap-3 lg:justify-self-start">
          {current && (
            <Sheet open={mobileOpen} onOpenChange={setMobileOpen}>
              <SheetTrigger render={<Button variant="ghost" size="icon" className="lg:hidden" aria-label={m.open_menu()} />}>
                <HugeiconsIcon icon={Menu01Icon} className="size-5" aria-hidden="true" />
              </SheetTrigger>
              <SheetPopup side="left" className="w-[min(20rem,calc(100vw-2rem))] p-0">
                <SheetHeader className="border-b px-4 py-3.5">
                  <SheetTitle className="flex items-center gap-2 text-base font-bold" dir="ltr">
                    <Logo className="size-6" />
                    Arknox
                  </SheetTitle>
                </SheetHeader>
                <SheetPanel className="flex flex-col gap-5 p-4">
                  <ul className="flex flex-col gap-0.5">
                    {drawerLive
                      .filter((item) => !item.managerOnly || manages)
                      .map((item) => {
                        const active = isActive(item.path)
                        return (
                          <li key={item.id}>
                            <Link
                              to={item.path ? `${base}/${item.path}` : base}
                              onClick={() => setMobileOpen(false)}
                              className={cn(
                                'flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm font-medium transition-colors',
                                active ? 'bg-accent font-semibold text-primary' : 'text-foreground hover:bg-muted',
                              )}
                            >
                              <HugeiconsIcon icon={item.icon} className="size-4.5 shrink-0" aria-hidden="true" />
                              {item.label()}
                            </Link>
                          </li>
                        )
                      })}
                  </ul>
                  <div className="border-t pt-4">
                    <p className="mb-2 px-2.5 text-[0.6875rem] font-semibold tracking-wider text-muted-foreground uppercase">
                      {m.coming_soon()}
                    </p>
                    <ul className="flex flex-col gap-0.5">
                      {soonProducts.map((product) => (
                        <li key={product.id} className="flex items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 text-sm text-muted-foreground">
                          <span className="flex items-center gap-2.5 truncate">
                            <HugeiconsIcon icon={product.icon} className="size-4 shrink-0 opacity-75" aria-hidden="true" />
                            <span className="truncate">{product.label()}</span>
                          </span>
                          <Badge variant="secondary" size="sm">
                            {m.coming_soon_badge()}
                          </Badge>
                        </li>
                      ))}
                    </ul>
                  </div>
                </SheetPanel>
              </SheetPopup>
            </Sheet>
          )}
          <Link
            to={current ? base : '/'}
            aria-label={m.home_link()}
            className="flex shrink-0 items-center gap-2 rounded-md text-lg font-bold tracking-tight"
            dir="ltr"
          >
            <Logo className="size-6.5" />
            <span className="max-sm:hidden">Arknox</span>
          </Link>
          <span aria-hidden="true" className="h-5 w-px shrink-0 bg-border max-sm:hidden" />
          <OrganizationSwitcher />
        </div>

        {current && (
          <nav aria-label={m.all_tools()} className="hidden h-full items-center justify-center gap-1 lg:flex lg:justify-self-center">
            {pinnedTabs
              .filter((tab) => !tab.managerOnly || manages)
              .map((tab) => {
                const active = isActive(tab.path)
                return (
                  <Link
                    key={tab.id}
                    to={tab.path ? `${base}/${tab.path}` : base}
                    aria-current={active ? 'page' : undefined}
                    className={cn(
                      'relative inline-flex h-full items-center gap-1.5 whitespace-nowrap px-3 text-sm font-medium outline-none transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset',
                      active ? 'font-semibold text-primary' : 'text-muted-foreground',
                    )}
                  >
                    <HugeiconsIcon
                      icon={tab.icon}
                      className={cn('size-4 shrink-0', active ? 'text-primary' : 'opacity-75')}
                      aria-hidden="true"
                    />
                    {tab.label()}
                    {active && <span aria-hidden="true" className="absolute inset-x-2 bottom-0 h-0.5 rounded-t-full bg-primary" />}
                  </Link>
                )
              })}
            <div className="ms-2 flex items-center">
              <AllToolsMenu open={allToolsOpen} onOpenChange={setAllToolsOpen} />
            </div>
          </nav>
        )}

        <div className="ms-auto flex shrink-0 items-center gap-1 sm:gap-1.5 lg:ms-0 lg:justify-self-end">
          <button
            type="button"
            onClick={openFind}
            aria-keyshortcuts="Control+K Meta+K"
            className="hidden h-8.5 w-44 cursor-pointer items-center justify-between gap-2 rounded-lg border bg-background ps-2.5 pe-2 text-sm text-muted-foreground outline-none transition-colors hover:border-foreground/25 hover:bg-muted/40 focus-visible:ring-2 focus-visible:ring-ring md:flex xl:w-56"
          >
            <span className="flex min-w-0 items-center gap-2">
              <HugeiconsIcon icon={Search01Icon} className="size-4 shrink-0" aria-hidden="true" />
              <span className="truncate">{m.find()}…</span>
            </span>
            <Kbd dir="ltr">{findShortcut()}</Kbd>
          </button>
          <Button variant="ghost" size="icon" className="md:hidden" aria-label={m.find()} onClick={openFind}>
            <HugeiconsIcon icon={Search01Icon} className="size-4.5" aria-hidden="true" />
          </Button>
          <Notifications />
          <div className="max-sm:hidden">
            <ThemeToggle />
          </div>
          <AccountMenu />
        </div>
      </div>
    </header>
  )
}
