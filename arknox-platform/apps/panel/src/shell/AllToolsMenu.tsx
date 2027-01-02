import {
  ArrowDown01Icon,
  BrowserIcon,
  Calendar03Icon,
  CloudServerIcon,
  GridViewIcon,
  Invoice01Icon,
  KanbanIcon,
  Key01Icon,
  Mail01Icon,
  Pdf01Icon,
  RepeatIcon,
  Search01Icon,
  SecurityCheckIcon,
  Settings01Icon,
  ShoppingBag02Icon,
  SmartPhone01Icon,
  UserGroupIcon,
  Wallet01Icon,
  WhatsappIcon,
  WorkflowSquare03Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useMemo, useState } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Input } from '@/components/ui/input'
import { Kbd } from '@/components/ui/kbd'
import { Popover as PopoverPrimitive } from '@base-ui/react/popover'
import { cn } from '@/lib/utils'
import { balanceSource } from '../balance/source'
import { formatMoney, formatNumber } from '../format'
import { hostingSource } from '../hosting/source'
import { identitySource } from '../identity/source'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import { useSource } from '../projects/useSource'
import { servicesSource } from '../services/source'
import { canManage, managedPid, usePanel } from './panel'

type ToolItem = {
  id: string
  label: () => string
  description?: () => string
  icon: IconSvgElement
  path?: string
  managerOnly?: boolean
  soon?: boolean
}

type ToolColumn = {
  id: string
  label: () => string
  items: ToolItem[]
  extra?: { label: () => string; items: ToolItem[] }
}

const columns: ToolColumn[] = [
  {
    id: 'run',
    label: m.group_run,
    items: [
      { id: 'projects', label: m.menu_projects, description: m.home_desc_projects, icon: KanbanIcon, path: 'projects', managerOnly: true },
      { id: 'services', label: m.menu_services, description: m.home_desc_services, icon: RepeatIcon, path: 'services', managerOnly: true },
      { id: 'store', label: m.menu_store, description: m.home_desc_store, icon: ShoppingBag02Icon, path: 'store', managerOnly: true },
      { id: 'hosting', label: m.menu_hosting, description: m.home_desc_hosting, icon: CloudServerIcon, path: 'hosting', managerOnly: true },
      { id: 'booking', label: m.menu_booking, description: m.home_desc_booking, icon: Calendar03Icon, soon: true },
    ],
  },
  {
    id: 'finance',
    label: m.group_finance,
    items: [
      { id: 'balance', label: m.menu_balance, description: m.home_desc_balance, icon: Wallet01Icon, path: 'balance', managerOnly: true },
      { id: 'payments', label: m.menu_payments, description: m.home_desc_payments, icon: Invoice01Icon, path: 'payments', managerOnly: true },
    ],
  },
  {
    id: 'build',
    label: m.group_build,
    items: [
      { id: 'keys', label: m.menu_api_keys, description: m.home_desc_keys, icon: Key01Icon, path: 'keys', managerOnly: true },
      { id: 'automation', label: m.menu_automation, description: m.home_desc_automation, icon: WorkflowSquare03Icon, soon: true },
      { id: 'pdf', label: m.menu_pdf, description: m.home_desc_pdf, icon: Pdf01Icon, soon: true },
      { id: 'website', label: m.menu_website, description: m.home_desc_website, icon: BrowserIcon, soon: true },
    ],
  },
  {
    id: 'org',
    label: m.group_org,
    items: [
      { id: 'identity', label: m.menu_identity, description: m.home_desc_identity, icon: SecurityCheckIcon, path: 'identity', managerOnly: true },
      { id: 'members', label: m.members, description: m.home_desc_members, icon: UserGroupIcon, path: 'members' },
      { id: 'settings', label: m.organization_settings, description: m.home_desc_settings, icon: Settings01Icon, path: 'settings' },
    ],
    extra: {
      label: m.group_communicate,
      items: [
        { id: 'email', label: m.menu_email, description: m.home_desc_email, icon: Mail01Icon, soon: true },
        { id: 'whatsapp', label: m.menu_whatsapp, description: m.home_desc_whatsapp, icon: WhatsappIcon, soon: true },
        { id: 'sms', label: m.menu_sms, description: m.home_desc_sms, icon: SmartPhone01Icon, soon: true },
      ],
    },
  },
]

const findShortcut = () => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘K' : 'Ctrl K')

export function AllToolsMenu({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const { current, keys } = usePanel()
  const [query, setQuery] = useState('')
  const manages = !!current && canManage(current)
  const orgPid = managedPid(current)

  const projects = useSource(open ? orgPid : undefined, projectsSource.projects)
  const services = useSource(open ? orgPid : undefined, servicesSource.services)
  const hosting = useSource(open ? orgPid : undefined, hostingSource.sites)
  const wallet = useSource(open ? orgPid : undefined, balanceSource.wallet)
  const identity = useSource(open ? orgPid : undefined, identitySource.status)

  const liveMeta = (id: string): { text?: string; warn?: boolean } => {
    if (id === 'projects' && projects.data) {
      const ongoing = projects.data.filter((p) => p.status === 'ongoing').length
      return { text: m.projects_ongoing({ count: formatNumber(ongoing) }) }
    }
    if (id === 'services' && services.data) {
      const active = services.data.filter((s) => s.status === 'active').length
      return { text: m.services_active({ count: formatNumber(active) }) }
    }
    if (id === 'hosting' && hosting.data) {
      return { text: m.home_kpi_sites_count({ count: formatNumber(hosting.data.length) }) }
    }
    if (id === 'balance' && wallet.data) {
      const positive = wallet.data.balances.find((b) => b.amount > 0)
      return { text: positive ? formatMoney(positive.amount, positive.currency) : m.balance_empty() }
    }
    if (id === 'keys' && keys?.data) {
      return { text: keys.data.length ? m.keys_active({ count: formatNumber(keys.data.length) }) : m.keys_none() }
    }
    if (id === 'identity' && identity.data) {
      if (identity.data.proof?.status === 'verified') return { text: m.identity_status_verified() }
      if (identity.data.available) return { text: m.home_tool_pending(), warn: true }
    }
    return {}
  }

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    const match = (item: ToolItem) => {
      if (item.managerOnly && !manages) return false
      if (!q) return true
      return item.label().toLowerCase().includes(q) || (item.description?.().toLowerCase().includes(q) ?? false)
    }
    return columns
      .map((column) => ({
        ...column,
        items: column.items.filter(match),
        extra: column.extra ? { ...column.extra, items: column.extra.items.filter(match) } : undefined,
      }))
      .filter((column) => column.items.length > 0 || (column.extra?.items.length ?? 0) > 0)
  }, [query, manages])

  return (
    <PopoverPrimitive.Root
      open={open}
      onOpenChange={(next) => {
        onOpenChange(next)
        if (!next) setQuery('')
      }}
    >
      <PopoverPrimitive.Trigger
        aria-expanded={open}
        className={cn(
          'inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring',
          open
            ? 'border-primary/30 bg-accent text-primary'
            : 'border-border bg-background text-foreground hover:bg-muted',
        )}
      >
        <HugeiconsIcon icon={GridViewIcon} className="size-4 shrink-0" aria-hidden="true" />
        <span>{m.all_tools()}</span>
        <HugeiconsIcon
          icon={ArrowDown01Icon}
          className={cn('size-3.5 shrink-0 text-muted-foreground transition-transform', open && 'rotate-180 text-primary')}
          aria-hidden="true"
        />
      </PopoverPrimitive.Trigger>
      <PopoverPrimitive.Portal>
        <PopoverPrimitive.Backdrop className="fixed inset-0 z-40 bg-black/10 backdrop-blur-[1px] transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0" />
        <PopoverPrimitive.Positioner
          anchor={() => document.querySelector('header')}
          align="center"
          side="bottom"
          sideOffset={8}
          collisionPadding={16}
          className="z-50 max-w-[calc(100vw-2rem)] outline-none"
        >
          <PopoverPrimitive.Popup className="flex w-[min(64rem,calc(100vw-2rem))] origin-top flex-col overflow-hidden rounded-xl border bg-popover text-popover-foreground shadow-xl/12 outline-none transition-[scale,opacity] duration-150 data-ending-style:scale-98 data-ending-style:opacity-0 data-starting-style:scale-98 data-starting-style:opacity-0">
            <div className="border-b p-3 sm:px-4">
              <div className="relative">
                <HugeiconsIcon
                  icon={Search01Icon}
                  className="pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                  aria-hidden="true"
                />
                <Input
                  autoFocus
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  placeholder={m.all_tools_search()}
                  aria-label={m.all_tools_search()}
                  className="ps-9"
                />
              </div>
            </div>
            <div className="max-h-[min(70vh,32rem)] overflow-y-auto p-4 sm:p-5">
              {filtered.length === 0 ? (
                <p className="py-8 text-center text-sm text-muted-foreground">{m.all_tools_empty()}</p>
              ) : (
                <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
                  {filtered.map((column) => (
                    <div key={column.id} className="flex flex-col gap-2">
                      <p className="px-2 text-[0.6875rem] font-semibold tracking-wider text-muted-foreground uppercase">
                        {column.label()}
                      </p>
                      <ul className="flex flex-col gap-0.5">
                        {column.items.map((item) => {
                          const meta = !item.soon ? liveMeta(item.id) : {}
                          if (item.soon || !item.path || !current) {
                            return (
                              <li key={item.id}>
                                <div className="flex items-start gap-2.5 rounded-lg px-2 py-2 opacity-75">
                                  <span className="mt-0.5 grid size-7 shrink-0 place-items-center rounded-md bg-muted text-muted-foreground">
                                    <HugeiconsIcon icon={item.icon} className="size-4" aria-hidden="true" />
                                  </span>
                                  <div className="flex min-w-0 flex-1 items-center justify-between gap-3 pt-1">
                                    <span className="truncate text-sm font-medium text-muted-foreground">{item.label()}</span>
                                    <Badge variant="secondary" size="sm" className="shrink-0">
                                      {m.coming_soon_badge()}
                                    </Badge>
                                  </div>
                                </div>
                              </li>
                            )
                          }
                          return (
                            <li key={item.id}>
                              <Link
                                to={`/o/${current.pid}/${item.path}`}
                                onClick={() => onOpenChange(false)}
                                className="group flex items-start gap-2.5 rounded-lg px-2 py-2 outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring"
                              >
                                <span className="mt-0.5 grid size-7 shrink-0 place-items-center rounded-md bg-accent text-primary transition-colors group-hover:bg-primary/15">
                                  <HugeiconsIcon icon={item.icon} className="size-4" aria-hidden="true" />
                                </span>
                                <div className="flex min-w-0 flex-1 flex-col">
                                  <span className="truncate text-sm font-semibold text-foreground">{item.label()}</span>
                                  {meta.text && (
                                    <span
                                      className={cn(
                                        'flex items-center gap-1.5 truncate text-xs text-muted-foreground',
                                        meta.warn && 'text-warning-foreground',
                                      )}
                                    >
                                      {meta.warn && <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-warning" />}
                                      {meta.text}
                                    </span>
                                  )}
                                </div>
                              </Link>
                            </li>
                          )
                        })}
                      </ul>
                      {column.extra && column.extra.items.length > 0 && (
                        <div className="mt-2 border-t pt-3">
                          <p className="mb-2 px-2 text-[0.6875rem] font-semibold tracking-wider text-muted-foreground uppercase">
                            {column.extra.label()}
                          </p>
                          <ul className="flex flex-col gap-0.5">
                            {column.extra.items.map((item) => (
                              <li key={item.id}>
                                <div className="flex items-start gap-2.5 rounded-lg px-2 py-2 opacity-75">
                                  <span className="mt-0.5 grid size-7 shrink-0 place-items-center rounded-md bg-muted text-muted-foreground">
                                    <HugeiconsIcon icon={item.icon} className="size-4" aria-hidden="true" />
                                  </span>
                                  <div className="flex min-w-0 flex-1 items-center justify-between gap-3 pt-1">
                                    <span className="truncate text-sm font-medium text-muted-foreground">{item.label()}</span>
                                    <Badge variant="secondary" size="sm" className="shrink-0">
                                      {m.coming_soon_badge()}
                                    </Badge>
                                  </div>
                                </div>
                              </li>
                            ))}
                          </ul>
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </div>
            <div className="flex flex-wrap items-center justify-between gap-2 border-t bg-muted/40 px-4 py-2.5 text-xs text-muted-foreground">
              <span>{m.all_tools_tip()}</span>
              <Kbd dir="ltr">{findShortcut()}</Kbd>
            </div>
          </PopoverPrimitive.Popup>
        </PopoverPrimitive.Positioner>
      </PopoverPrimitive.Portal>
    </PopoverPrimitive.Root>
  )
}
