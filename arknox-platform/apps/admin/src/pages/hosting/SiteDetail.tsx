import { Alert02Icon, CloudServerIcon, Delete02Icon, PencilEdit02Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { lazy, Suspense, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { DataTable } from '../../components/DataTable'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { EmptyState, LoadFailure } from '../../components/states'
import { ConnectionBadge, HostingInvoiceBadge } from '../../components/status'
import {
  billingOf,
  connectionOf,
  hostingApi,
  isOwed,
  owedOn,
  unconfirmed,
  type DifferenceKind,
  type HostingMonth,
  type HostingSite,
} from '../../data/hosting'
import { formatDateTime, formatDueDate, formatMoney, formatMonth, formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { useTabInView } from '../../useTabInView'
import { NotFound } from '../NotFound'
import { SiteDialog } from './SiteDialog'

const UsageChart = lazy(() => import('./UsageChart').then((module) => ({ default: module.UsageChart })))

const tabs = ['invoices', 'usage'] as const
const tabLabel = { invoices: m.hosting_tab_invoices, usage: m.hosting_tab_usage }

const differenceText: Record<DifferenceKind, () => string> = {
  paid_here_unpaid_there: m.hosting_diff_paid_here_unpaid_there,
  paid_there_unpaid_here: m.hosting_diff_paid_there_unpaid_here,
  paid_there_no_bill: m.hosting_diff_paid_there_no_bill,
}

const stateText = {
  not_billed: m.hosting_state_not_billed,
  unpaid: m.invoice_unpaid,
  partly_paid: m.hosting_part_paid_short,
  paid: m.invoice_paid,
  removed: m.hosting_state_removed,
}

export function SiteDetail() {
  const staff = useStaff()
  const { pid = '' } = useParams()
  return can(staff.role, 'billing') ? <Page key={pid} pid={pid} canEdit={can(staff.role, 'manage_settings')} /> : <NotFound />
}

function Page({ pid, canEdit }: { pid: string; canEdit: boolean }) {
  const { data: site, error, reload } = useLoad(() => hostingApi.hostingSite(pid), pid)
  usePageTitle(site ? site.host : m.nav_hosting())

  if (error === 'not_found') return <NotFound />
  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!site) {
    return (
      <div className="flex flex-col gap-4">
        <Skeleton className="h-16 rounded-2xl" />
        <Skeleton className="h-32 rounded-2xl" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }
  return <Site site={site} canEdit={canEdit} reload={reload} />
}

function Site({ site, canEdit, reload }: { site: HostingSite; canEdit: boolean; reload: () => void }) {
  const navigate = useNavigate()
  const [params, setParams] = useSearchParams()
  const tab = tabs.find((value) => value === params.get('tab')) ?? 'invoices'
  const tabBar = useTabInView(tab)
  const [editing, setEditing] = useState(false)
  const [removing, setRemoving] = useState(false)
  const [busy, setBusy] = useState(false)

  const billing = billingOf(site)
  const waiting = unconfirmed(site)
  const connection = connectionOf(site)
  const local = (amount: number) => formatMoney(amount, site.currency)
  const synced = site.cachedAt ? formatDateTime(site.cachedAt) : m.hosting_never_synced()

  async function refresh() {
    setBusy(true)
    try {
      await hostingApi.refreshSite(site.pid)
      toastManager.add({ type: 'success', title: m.hosting_synced() })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    reload()
    setBusy(false)
  }

  const months: HostingMonth[] = site.current ? [site.current, ...site.history] : site.history

  const columns: ColumnDef<HostingMonth>[] = [
    {
      id: 'period',
      accessorFn: (row) => `${row.year}-${String(row.month).padStart(2, '0')}`,
      header: m.hosting_period(),
      cell: ({ row }) => <span className="font-medium">{formatMonth(row.original.year, row.original.month)}</span>,
    },
    { id: 'status', accessorKey: 'status', header: m.column_status(), cell: ({ row }) => <MonthStatus month={row.original} /> },
    {
      id: 'usage',
      accessorKey: 'totalUsd',
      header: m.hosting_usage_usd(),
      cell: ({ row }) => <bdi className="tabular-nums">{formatMoney(row.original.totalUsd, 'USD')}</bdi>,
    },
    {
      id: 'bill',
      accessorFn: (row) => row.bill?.gross ?? 0,
      header: m.hosting_bill_total(),
      cell: ({ row }) =>
        row.original.bill ? (
          <bdi className="tabular-nums">{local(row.original.bill.gross)}</bdi>
        ) : row.original.status === 'accumulating' ? (
          '—'
        ) : (
          <span className="text-muted-foreground" title={m.hosting_estimate()}>
            <bdi className="tabular-nums">{local(owedOn(site, row.original))}</bdi>
          </span>
        ),
    },
    {
      id: 'paid',
      accessorFn: (row) => row.bill?.paidGross ?? 0,
      header: m.hosting_paid_amount(),
      cell: ({ row }) => (row.original.bill ? <bdi className="tabular-nums">{local(row.original.bill.paidGross)}</bdi> : '—'),
    },
    {
      id: 'due',
      accessorFn: (row) => row.bill?.dueOn ?? '',
      header: m.column_due(),
      cell: ({ row }) => (row.original.bill?.dueOn ? formatDueDate(row.original.bill.dueOn) : '—'),
    },
    {
      id: 'open',
      header: () => null,
      enableSorting: false,
      cell: ({ row }) =>
        site.projectPid && row.original.bill ? (
          <Button variant="ghost" size="sm" render={<Link to={`/projects/${site.projectPid}`} />}>
            {m.hosting_open_project()}
          </Button>
        ) : null,
    },
  ]

  return (
    <>
      <Breadcrumb>
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink render={<Link to="/hosting" />}>{m.nav_hosting()}</BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbSeparator />
          <BreadcrumbItem>
            <BreadcrumbPage>
              <bdi dir="ltr">{site.host}</bdi>
            </BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>

      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-1">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="break-all font-semibold text-2xl">
              <bdi dir="ltr">{site.host}</bdi>
            </h1>
            <ConnectionBadge state={connection} />
            {site.status === 'paused' && <Badge variant="secondary">{m.hosting_paused()}</Badge>}
          </div>
          <p className="text-muted-foreground text-sm">
            {site.client.customer ? (
              <Link to={`/clients/${site.client.pid}`} className="hover:underline">
                {site.client.name}
              </Link>
            ) : (
              site.client.name
            )}
            {site.name && ` · ${site.name}`}
          </p>
          <p className="break-all text-muted-foreground text-xs">
            <bdi dir="ltr">{site.url}</bdi>
          </p>
          <p className="text-muted-foreground text-xs">
            {m.hosting_last_sync()}: {synced}
            {site.health?.pingMs !== undefined && ` · ${m.hosting_ping({ value: formatNumber(Math.round(site.health.pingMs)) })}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" loading={busy} onClick={() => void refresh()}>
            <Icon icon={RefreshIcon} />
            {m.hosting_sync()}
          </Button>
          {canEdit && (
            <>
              <Button variant="outline" onClick={() => setEditing(true)}>
                <Icon icon={PencilEdit02Icon} />
                {m.hosting_edit_connection()}
              </Button>
              <Button variant="outline" onClick={() => setRemoving(true)}>
                <Icon icon={Delete02Icon} />
                {m.hosting_remove()}
              </Button>
            </>
          )}
        </div>
      </div>

      {connection === 'unreachable' && (
        <Alert variant="error">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.hosting_unreachable_title()}</AlertTitle>
          <AlertDescription>{site.cachedAt ? m.hosting_unreachable_hint({ date: synced }) : m.hosting_never_reached()}</AlertDescription>
        </Alert>
      )}
      {billing.state !== 'clear' && (
        <Alert variant={billing.state === 'stopped' ? 'error' : 'warning'}>
          <Icon icon={Alert02Icon} />
          <AlertTitle>
            {billing.state === 'stopped'
              ? m.hosting_stopped_title({ date: formatDueDate(billing.dueBy) })
              : billing.daysLeft
                ? m.hosting_grace_title({ date: formatDueDate(billing.dueBy), count: formatNumber(billing.daysLeft) })
                : m.hosting_last_day_title({ date: formatDueDate(billing.dueBy) })}
          </AlertTitle>
          <AlertDescription>{m.hosting_due_summary({ count: formatNumber(billing.months), amount: local(billing.amount) })}</AlertDescription>
        </Alert>
      )}
      {waiting.length > 0 && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.hosting_unconfirmed_short()}</AlertTitle>
          <AlertDescription>{m.hosting_unconfirmed_hint()}</AlertDescription>
        </Alert>
      )}
      {site.differences.length > 0 && (
        <Alert variant="error">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.hosting_differences_title()}</AlertTitle>
          <AlertDescription>
            <ul className="flex flex-col gap-0.5">
              {site.differences.map((difference) => (
                <li key={`${difference.year}-${difference.month}-${difference.kind}`}>
                  {formatMonth(difference.year, difference.month)}: {differenceText[difference.kind]()}
                </li>
              ))}
            </ul>
          </AlertDescription>
        </Alert>
      )}

      <Tabs
        value={tab}
        onValueChange={(value) =>
          setParams(
            (current) => {
              const next = new URLSearchParams(current)
              next.set('tab', value as string)
              return next
            },
            { replace: true },
          )
        }
        className="gap-4"
      >
        <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {tabs.map((value) => (
              <TabsTab key={value} value={value}>
                {tabLabel[value]()}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        <TabsPanel value="invoices">
          <DataTable
            label={m.hosting_tab_invoices()}
            columns={columns}
            rows={months}
            rowId={(row) => `${row.year}-${row.month}`}
            empty={<EmptyState icon={CloudServerIcon} title={m.hosting_no_invoices()} description={m.hosting_no_invoices_hint()} />}
            renderCard={(row) => (
              <div className="flex flex-col gap-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="font-medium">{formatMonth(row.year, row.month)}</span>
                  <MonthStatus month={row} />
                </div>
                <span className="text-muted-foreground text-xs">
                  {m.hosting_usage_usd()}: <bdi className="tabular-nums">{formatMoney(row.totalUsd, 'USD')}</bdi>
                </span>
                {row.bill && (
                  <span className="text-xs">
                    {m.hosting_bill_total()}: <bdi className="tabular-nums">{local(row.bill.gross)}</bdi>
                  </span>
                )}
              </div>
            )}
          />
          <p className="mt-2 text-muted-foreground text-xs">{m.hosting_rate_note()}</p>
        </TabsPanel>
        <TabsPanel value="usage">
          {site.daily.length ? (
            <Card>
              <CardHeader>
                <CardTitle>{m.hosting_daily_title()}</CardTitle>
                {site.usage && (
                  <CardDescription>
                    {m.hosting_requests_month()}: {formatNumber(site.usage.requestCount)}
                  </CardDescription>
                )}
              </CardHeader>
              <CardPanel>
                <Suspense fallback={<Skeleton className="h-64 rounded-xl" />}>
                  <UsageChart daily={site.daily} />
                </Suspense>
              </CardPanel>
            </Card>
          ) : (
            <Card>
              <EmptyState icon={CloudServerIcon} title={m.hosting_no_usage()} />
            </Card>
          )}
        </TabsPanel>
      </Tabs>

      {editing && (
        <SiteDialog
          site={site}
          client={site.client}
          onClose={() => setEditing(false)}
          onSaved={() => {
            setEditing(false)
            reload()
          }}
        />
      )}
      {removing && (
        <FormDialog
          title={m.hosting_remove()}
          description={m.hosting_remove_hint()}
          submitLabel={m.hosting_remove()}
          destructive
          done={m.hosting_removed()}
          onClose={() => setRemoving(false)}
          onSubmit={async () => {
            await hostingApi.removeSite(site.pid)
            void navigate('/hosting')
          }}
        />
      )}
    </>
  )
}

function MonthStatus({ month }: { month: HostingMonth }) {
  if (month.status === 'accumulating') return <HostingInvoiceBadge status="accumulating" />
  if (month.bill && isOwed(month)) {
    return (
      <Badge variant={month.state === 'partly_paid' ? 'warning' : 'secondary'}>{stateText[month.state]()}</Badge>
    )
  }
  if (month.bill && month.state === 'paid' && !month.bill.remotePaidAt && month.status !== 'paid') {
    return (
      <span className="flex flex-wrap items-center gap-1">
        <HostingInvoiceBadge status="paid" />
        <Badge size="sm" variant="warning">
          {m.hosting_unconfirmed_short()}
        </Badge>
      </span>
    )
  }
  return <HostingInvoiceBadge status={month.status} />
}
