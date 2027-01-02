import {
  ArrowRight02Icon,
  BrowserIcon,
  Calendar03Icon,
  CloudServerIcon,
  KanbanIcon,
  Key01Icon,
  Mail01Icon,
  Pdf01Icon,
  Settings01Icon,
  SmartPhone01Icon,
  UserCircleIcon,
  UserGroupIcon,
  Wallet01Icon,
  WhatsappIcon,
  WorkflowSquare03Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useState } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Card } from '@/components/ui/card'
import { cn } from '@/lib/utils'
import { balanceSource } from '../balance/source'
import { formatDay, formatMoney, formatNumber } from '../format'
import { hostingSource } from '../hosting/source'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import { owedByCurrency } from '../projects/totals'
import { useSource } from '../projects/useSource'
import { servicesSource } from '../services/source'
import { canManage, managedPid, usePanel } from '../shell/panel'

type DiscoverCategory = 'communicate' | 'build' | 'run'
type UpcomingTool = { id: string; icon: IconSvgElement; label: () => string; description: () => string }

const discoverTabs: { id: DiscoverCategory; label: () => string; items: UpcomingTool[] }[] = [
  {
    id: 'communicate',
    label: m.group_communicate,
    items: [
      { id: 'email', icon: Mail01Icon, label: m.menu_email, description: m.home_desc_email },
      { id: 'whatsapp', icon: WhatsappIcon, label: m.menu_whatsapp, description: m.home_desc_whatsapp },
      { id: 'sms', icon: SmartPhone01Icon, label: m.menu_sms, description: m.home_desc_sms },
    ],
  },
  {
    id: 'build',
    label: m.group_build,
    items: [
      { id: 'automation', icon: WorkflowSquare03Icon, label: m.menu_automation, description: m.home_desc_automation },
      { id: 'pdf', icon: Pdf01Icon, label: m.menu_pdf, description: m.home_desc_pdf },
      { id: 'website', icon: BrowserIcon, label: m.menu_website, description: m.home_desc_website },
    ],
  },
  {
    id: 'run',
    label: m.group_run,
    items: [
      { id: 'booking', icon: Calendar03Icon, label: m.menu_booking, description: m.home_desc_booking },
    ],
  },
]

export function ProductMap() {
  const { current, keys, openAllTools } = usePanel()
  const [discoverTab, setDiscoverTab] = useState<DiscoverCategory>('communicate')

  const manages = !!current && canManage(current)
  const orgPid = managedPid(current)

  const projects = useSource(orgPid, projectsSource.projects)
  const services = useSource(orgPid, servicesSource.services)
  const hosting = useSource(orgPid, hostingSource.sites)
  const wallet = useSource(orgPid, balanceSource.wallet)

  if (!current) return null
  const base = `/o/${current.pid}`

  const ongoingProjects = projects.data?.filter((p) => p.status === 'ongoing').length
  const overdueSummary = projects.data ? owedByCurrency(projects.data).find((o) => o.overdue > 0) : undefined
  const activeServices = services.data?.filter((s) => s.status === 'active').length
  const siteCount = hosting.data?.length
  const primaryBalance = wallet.data?.balances.find((b) => b.amount > 0) ?? wallet.data?.balances[0]
  const autoPayOn = wallet.data ? (wallet.data.autoPay?.hosting || wallet.data.autoPay?.projects) : false
  const keyCount = keys?.data?.length
  const lastUsedKey = keys?.data
    ?.filter((k) => k.last_used_at)
    .sort((a, b) => (b.last_used_at ?? '').localeCompare(a.last_used_at ?? ''))[0]

  const activeCategory = discoverTabs.find((t) => t.id === discoverTab) ?? discoverTabs[0]!

  return (
    <div className="flex flex-col gap-6">
      {manages && (
        <Card className="overflow-hidden">
          <dl className="grid grid-cols-2 gap-px bg-border lg:grid-cols-4">
            <KpiCell
              label={m.menu_balance()}
              value={primaryBalance ? formatMoney(primaryBalance.amount, primaryBalance.currency) : wallet.failed ? m.load_failed() : '—'}
              note={
                <span className="inline-flex flex-wrap items-center gap-1.5">
                  <span>{autoPayOn ? m.home_kpi_autopay_on() : m.home_kpi_autopay_off()}</span>
                  <span aria-hidden="true">·</span>
                  <Link to={`${base}/balance`} className="font-medium text-primary hover:underline">
                    {m.home_kpi_top_up()} →
                  </Link>
                </span>
              }
            />
            <KpiCell
              label={m.menu_projects()}
              value={ongoingProjects !== undefined ? formatNumber(ongoingProjects) : projects.failed ? m.load_failed() : '—'}
              note={
                overdueSummary ? (
                  <span className="font-medium text-destructive-foreground">
                    {m.projects_owed_overdue({ amount: formatMoney(overdueSummary.overdue, overdueSummary.currency) })}
                  </span>
                ) : (
                  m.projects_ongoing({ count: formatNumber(ongoingProjects ?? 0) })
                )
              }
            />
            <KpiCell
              label={m.home_kpi_hosting_services()}
              value={siteCount !== undefined ? m.home_kpi_sites_count({ count: formatNumber(siteCount) }) : hosting.failed ? m.load_failed() : '—'}
              note={m.home_kpi_services_note({ count: formatNumber(activeServices ?? 0) })}
            />
            <KpiCell
              label={m.menu_api_keys()}
              value={keyCount !== undefined ? m.keys_active({ count: formatNumber(keyCount) }) : keys?.error ? m.load_failed() : '—'}
              note={
                lastUsedKey?.last_used_at
                  ? m.home_kpi_last_used({ date: formatDay(lastUsedKey.last_used_at) })
                  : m.home_kpi_never_used()
              }
            />
          </dl>
        </Card>
      )}

      <div className="grid gap-6 lg:grid-cols-[minmax(0,1.65fr)_minmax(0,1fr)]">
        <Card className="flex flex-col p-5 sm:p-6">
          <div className="mb-4 flex items-center justify-between gap-3">
            <h2 className="text-base font-semibold">{m.home_active_tools()}</h2>
          </div>

          {manages ? (
            <div className="grid gap-3 sm:grid-cols-2">
              <ToolTile
                to={`${base}/projects`}
                icon={KanbanIcon}
                title={m.menu_projects()}
                badge={ongoingProjects !== undefined ? m.projects_ongoing({ count: formatNumber(ongoingProjects) }) : undefined}
                badgeTone={overdueSummary ? 'warning' : 'success'}
                description={m.home_desc_projects()}
                tour="projects"
              />
              <ToolTile
                to={`${base}/balance`}
                icon={Wallet01Icon}
                title={`${m.menu_balance()} & ${m.menu_payments()}`}
                badge={
                  primaryBalance && primaryBalance.amount > 0
                    ? m.home_balance_ready({ amount: formatMoney(primaryBalance.amount, primaryBalance.currency) })
                    : undefined
                }
                badgeTone="info"
                description={m.home_desc_balance()}
                tour="balance"
              />
              <ToolTile
                to={`${base}/hosting`}
                icon={CloudServerIcon}
                title={m.menu_hosting()}
                badge={siteCount !== undefined ? m.home_hosting_healthy({ count: formatNumber(siteCount) }) : undefined}
                badgeTone="success"
                description={m.home_desc_hosting()}
                tour="hosting"
              />
              <ToolTile
                to={`${base}/keys`}
                icon={Key01Icon}
                title={m.menu_api_keys()}
                badge={keyCount !== undefined ? m.keys_active({ count: formatNumber(keyCount) }) : undefined}
                badgeTone="secondary"
                description={m.home_desc_keys()}
                tour="keys"
              />
            </div>
          ) : (
            <div className="grid gap-3 sm:grid-cols-2">
              <ToolTile
                to={`${base}/members`}
                icon={UserGroupIcon}
                title={m.members()}
                description={m.home_desc_members()}
              />
              <ToolTile
                to={`${base}/settings`}
                icon={Settings01Icon}
                title={m.organization_settings()}
                description={m.home_desc_settings()}
              />
              <ToolTile
                to="/account"
                icon={UserCircleIcon}
                title={m.account()}
                description={m.organization_read_only()}
              />
            </div>
          )}

          <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t pt-4 text-xs text-muted-foreground">
            {manages ? (
              <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1">
                <Link to={`${base}/store`} className="hover:text-foreground hover:underline">
                  {m.menu_store()}
                </Link>
                <span aria-hidden="true">·</span>
                <Link to={`${base}/services`} className="hover:text-foreground hover:underline">
                  {m.menu_services()}
                </Link>
                <span aria-hidden="true">·</span>
                <Link to={`${base}/members`} className="hover:text-foreground hover:underline">
                  {m.members()}
                </Link>
                <span aria-hidden="true">·</span>
                <Link to={`${base}/settings`} className="hover:text-foreground hover:underline">
                  {m.organization_settings()}
                </Link>
              </div>
            ) : (
              <span />
            )}
            <button
              type="button"
              onClick={openAllTools}
              className="inline-flex cursor-pointer items-center gap-1 font-semibold text-foreground transition-colors hover:text-primary"
            >
              {m.home_more_tools_hint()}
              <HugeiconsIcon icon={ArrowRight02Icon} className="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
            </button>
          </div>
        </Card>

        <Card className="flex flex-col p-5 sm:p-6">
          <div className="mb-3 flex items-center justify-between gap-2">
            <h2 className="text-base font-semibold">{m.home_discover_title()}</h2>
          </div>

          <div role="tablist" aria-label={m.home_discover_title()} className="mb-3 grid grid-cols-3 gap-1 rounded-lg bg-muted p-1">
            {discoverTabs.map((tab) => {
              const selected = tab.id === discoverTab
              return (
                <button
                  key={tab.id}
                  type="button"
                  role="tab"
                  aria-selected={selected}
                  onClick={() => setDiscoverTab(tab.id)}
                  className={cn(
                    'cursor-pointer rounded-md px-2 py-1.5 text-xs font-medium transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring',
                    selected ? 'bg-background font-semibold text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground',
                  )}
                >
                  {tab.label()}
                </button>
              )
            })}
          </div>

          <ul className="flex flex-1 flex-col gap-1">
            {activeCategory.items.map((item) => (
              <li key={item.id} className="flex items-center gap-3 rounded-lg px-2 py-2.5">
                <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-muted text-muted-foreground">
                  <HugeiconsIcon icon={item.icon} className="size-4" aria-hidden="true" />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="truncate text-sm font-medium text-foreground">{item.label()}</p>
                  <p className="truncate text-xs text-muted-foreground">{item.description()}</p>
                </div>
                <Badge variant="secondary" size="sm">
                  {m.coming_soon_badge()}
                </Badge>
              </li>
            ))}
          </ul>

          <div className="mt-3 border-t pt-3.5">
            <button
              type="button"
              onClick={openAllTools}
              className="inline-flex cursor-pointer items-center gap-1 text-xs font-semibold text-muted-foreground transition-colors hover:text-primary"
            >
              {m.home_discover_browse({ count: formatNumber(13) })}
              <HugeiconsIcon icon={ArrowRight02Icon} className="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
            </button>
          </div>
        </Card>
      </div>
    </div>
  )
}

function KpiCell({ label, value, note }: { label: string; value: string; note: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5 bg-card p-4 sm:p-5">
      <dt className="text-xs font-medium text-muted-foreground sm:text-sm">{label}</dt>
      <dd className="text-xl font-bold tracking-tight text-foreground tabular-nums sm:text-2xl">
        <bdi>{value}</bdi>
      </dd>
      <dd className="text-xs text-muted-foreground">{note}</dd>
    </div>
  )
}

function ToolTile({
  to,
  icon,
  title,
  badge,
  badgeTone = 'secondary',
  description,
  tour,
}: {
  to: string
  icon: IconSvgElement
  title: string
  badge?: string
  badgeTone?: 'success' | 'warning' | 'info' | 'secondary'
  description: string
  tour?: string
}) {
  return (
    <Link
      to={to}
      data-tour={tour}
      className="group flex items-center gap-3.5 rounded-xl border bg-background p-3.5 outline-none transition-colors hover:border-primary/35 hover:bg-muted/30 focus-visible:ring-2 focus-visible:ring-ring sm:p-4"
    >
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-accent text-primary transition-colors group-hover:bg-primary/15">
        <HugeiconsIcon icon={icon} className="size-5" aria-hidden="true" />
      </span>
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="flex flex-wrap items-center gap-2">
          <span className="text-sm font-semibold text-foreground">{title}</span>
          {badge && (
            <Badge variant={badgeTone} size="sm">
              {badge}
            </Badge>
          )}
        </span>
        <span className="truncate text-xs text-muted-foreground">{description}</span>
      </span>
      <HugeiconsIcon
        icon={ArrowRight02Icon}
        className="size-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-primary rtl:-scale-x-100 rtl:group-hover:-translate-x-0.5"
        aria-hidden="true"
      />
    </Link>
  )
}
