import { Alert02Icon, CloudServerIcon, PencilEdit02Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { lazy, Suspense, useMemo, useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Card, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Dialog, DialogClose, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { MethodName } from '../../components/MethodName'
import { EmptyState, LoadFailure } from '../../components/states'
import { ConnectionBadge, HostingInvoiceBadge } from '../../components/status'
import { api } from '../../data'
import { balanceHref } from '../../data/balance'
import { balanceOf, billingOf, coveredUsd, dueBy, hostingTotals, isDue, isPartPaid, pendingTransferFor, unconfirmedMonths, type HostingInvoice, type HostingPayment, type HostingSite, type HostingSiteView, samePeriod } from '../../data/hosting'
import { formatDateTime, formatDueDate, formatExchange, formatList, formatMoney, formatMonth, formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { useReturnFocus } from '../../useReturnFocus'
import { useTabInView } from '../../useTabInView'
import { NotFound } from '../NotFound'
import { Breakdown } from './Breakdown'
import { RecordHostingPayment } from './RecordHostingPayment'
import { SiteDialog } from './SiteDialog'

const UsageChart = lazy(() => import('./UsageChart').then((module) => ({ default: module.UsageChart })))

const tabs = ['invoices', 'usage', 'payments'] as const
const tabLabel = { invoices: m.hosting_tab_invoices, usage: m.hosting_tab_usage, payments: m.hosting_tab_payments }

export function SiteDetail() {
  const staff = useStaff()
  const { pid = '' } = useParams()
  return can(staff.role, 'billing') ? <Page key={pid} pid={pid} canEdit={can(staff.role, 'manage_settings')} /> : <NotFound />
}

function Page({ pid, canEdit }: { pid: string; canEdit: boolean }) {
  const { data: site, error, reload } = useLoad(() => api.hostingSite(pid), pid)
  usePageTitle(site ? new URL(site.url).host : m.nav_hosting())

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

function Site({ site, canEdit, reload }: { site: HostingSiteView; canEdit: boolean; reload: () => void }) {
  const [params, setParams] = useSearchParams()
  const tab = tabs.find((value) => value === params.get('tab')) ?? 'invoices'
  const tabBar = useTabInView(tab)
  const [editing, setEditing] = useState(false)
  const [busy, setBusy] = useState<string>()

  const totals = hostingTotals(site)
  const waiting = unconfirmedMonths(site)
  const current = site.invoices.find((invoice) => invoice.status === 'accumulating')
  const billing = billingOf(site)
  const money = (amount: number) => (site.syncedAt ? formatMoney(amount, site.currency) : '—')
  const synced = site.syncedAt ? formatDateTime(site.syncedAt) : m.hosting_never_synced()

  async function run(key: string, action: () => Promise<void>, done: string) {
    setBusy(key)
    try {
      await action()
      toastManager.add({ type: 'success', title: done })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    reload()
    setBusy(undefined)
  }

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
              <bdi dir="ltr">{new URL(site.url).host}</bdi>
            </BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>

      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-1">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="break-all font-semibold text-2xl">
              <bdi dir="ltr">{new URL(site.url).host}</bdi>
            </h1>
            <ConnectionBadge state={site.connection} />
          </div>
          <p className="text-muted-foreground text-sm">
            {site.client.customer ? (
              <Link to={`/customers/${site.client.pid}`} className="hover:underline">
                {site.client.name}
              </Link>
            ) : (
              site.client.name
            )}
          </p>
          <p className="break-all text-muted-foreground text-xs">
            <bdi dir="ltr">{site.url}</bdi>
          </p>
          <p className="text-muted-foreground text-xs">
            {m.hosting_last_sync()}: {synced}
            {site.pingMs !== undefined && ` · ${m.hosting_ping({ value: formatNumber(site.pingMs) })}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" loading={busy === 'sync'} onClick={() => void run('sync', () => api.syncSite(site.pid), m.hosting_synced())}>
            <Icon icon={RefreshIcon} />
            {m.hosting_sync()}
          </Button>
          {canEdit && (
            <Button variant="outline" onClick={() => setEditing(true)}>
              <Icon icon={PencilEdit02Icon} />
              {m.hosting_edit_connection()}
            </Button>
          )}
        </div>
      </div>

      {site.connection === 'unreachable' && (
        <Alert variant="error">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.hosting_unreachable_title()}</AlertTitle>
          <AlertDescription>{site.syncedAt ? m.hosting_unreachable_hint({ date: synced }) : m.hosting_never_reached()}</AlertDescription>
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
          <AlertDescription>
            <span>
              {m.hosting_due_summary({
                count: formatNumber(billing.months),
                amount: money(billing.amount),
              })}
            </span>
            <span>{m.hosting_reminder_note()}</span>
          </AlertDescription>
        </Alert>
      )}
      {totals.awaiting > 0 && (
        <Alert variant="info">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.hosting_transfer_waiting()}</AlertTitle>
          <AlertDescription>
            <Button variant="outline" size="sm" className="self-start" render={<Link to="/billing?tab=approvals" />}>
              {m.hosting_review_transfer()}
            </Button>
          </AlertDescription>
        </Alert>
      )}
      {site.balance.length > 0 && (
        <Alert variant="info">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.balance_of_client({ amount: formatList(site.balance.map((item) => formatMoney(item.amount, item.currency))) })}</AlertTitle>
          <AlertDescription>
            <Link to={balanceHref(site.client)} className="font-medium underline">
              {m.balance_see()}
            </Link>
          </AlertDescription>
        </Alert>
      )}
      {waiting.map((month) => (
        <Alert key={`${month.year}-${month.month}`} variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.hosting_unconfirmed_title({ period: formatMonth(month.year, month.month) })}</AlertTitle>
          <AlertDescription>
            <span>{m.hosting_unconfirmed_hint()}</span>
            <Button
              variant="outline"
              size="sm"
              className="self-start"
              loading={busy === `${month.year}-${month.month}`}
              onClick={() => void run(`${month.year}-${month.month}`, () => api.retryMarkPaid(site.pid, month), m.hosting_confirmed())}
            >
              <Icon icon={RefreshIcon} />
              {m.hosting_retry()}
            </Button>
          </AlertDescription>
        </Alert>
      ))}

      <Card className="overflow-hidden">
        <dl className="grid grid-cols-2 gap-px bg-border lg:grid-cols-4">
          {[
            { label: m.hosting_running(), value: money(totals.running) },
            { label: m.hosting_unpaid(), value: money(totals.unpaid) },
            { label: m.hosting_received(), value: money(totals.received) },
            { label: m.hosting_requests_month(), value: current ? formatNumber(current.requestCount) : '—' },
          ].map((stat) => (
            <div key={stat.label} className="flex min-w-0 flex-col gap-1 bg-card px-5 py-4">
              <dt className="text-muted-foreground text-sm">{stat.label}</dt>
              <dd className="break-words font-semibold text-xl tabular-nums sm:text-2xl">{stat.value}</dd>
            </div>
          ))}
        </dl>
      </Card>

      <Tabs
        value={tab}
        onValueChange={(value) => setParams(value === 'invoices' ? {} : { tab: value as string }, { replace: true })}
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
          <Invoices site={site} reload={reload} />
        </TabsPanel>
        <TabsPanel value="usage">
          <Usage site={site} current={current} />
        </TabsPanel>
        <TabsPanel value="payments">
          <Payments site={site} />
        </TabsPanel>
      </Tabs>

      {editing && <SiteDialog site={site} onClose={() => setEditing(false)} onSaved={() => reload()} />}
    </>
  )
}

function Invoices({ site, reload }: { site: HostingSiteView; reload: () => void }) {
  const [open, setOpen] = useState<HostingInvoice>()
  const [paying, setPaying] = useState<HostingInvoice>()
  // Stable columns keep the cells mounted, so focus can return to the button that opened a dialog.
  const { money, status, actions, period, due, columns } = useMemo(() => {
    const money = (amount: number) => <span className="tabular-nums">{formatMoney(amount, site.currency)}</span>

    const status = (invoice: HostingInvoice) => {
      const covered = coveredUsd(site, invoice)
      return (
        <span className="flex flex-wrap items-center gap-2">
          <HostingInvoiceBadge status={invoice.status} />
          {isPartPaid(site, invoice) && (
            <Badge size="sm" variant="warning">
              {m.hosting_part_paid({ amount: formatMoney(balanceOf(site, invoice), site.currency) })}
            </Badge>
          )}
          {covered > 0 && invoice.status !== 'paid' && balanceOf(site, invoice) === 0 && (
            <Badge size="sm" variant="warning">
              {m.hosting_unconfirmed_short()}
            </Badge>
          )}
          {covered === 0 && invoice.status === 'paid' && (
          <Badge size="sm" variant="warning">
            {m.hosting_no_record()}
          </Badge>
        )}
        {pendingTransferFor(site, invoice) && (
          <Badge size="sm" variant="info">
            {m.hosting_awaiting_approval()}
          </Badge>
        )}
        </span>
      )
    }
    const actions = (invoice: HostingInvoice) => (
      <span className="flex flex-wrap justify-end gap-2">
        <Button variant="ghost" size="sm" onClick={() => setOpen(invoice)}>
          {m.hosting_breakdown()}
        </Button>
        {isDue(invoice) && balanceOf(site, invoice) > 0 && !pendingTransferFor(site, invoice) && (
          <Button variant="outline" size="sm" onClick={() => setPaying(invoice)}>
            {m.payment_record()}
          </Button>
        )}
      </span>
    )
    const period = (invoice: HostingInvoice) => formatMonth(invoice.year, invoice.month)
    const due = (invoice: HostingInvoice) => (invoice.status === 'paid' ? '—' : formatDueDate(dueBy(invoice, site.graceDays)))

    const columns: ColumnDef<HostingInvoice>[] = [
      { id: 'period', accessorFn: (row) => row.year * 12 + row.month, header: m.hosting_period(), cell: ({ row }) => <span className="font-medium">{period(row.original)}</span> },
      { id: 'status', header: m.column_status(), enableSorting: false, cell: ({ row }) => status(row.original) },
      { id: 'due', header: m.hosting_due_by_column(), enableSorting: false, cell: ({ row }) => due(row.original) },
      { id: 'requests', accessorKey: 'requestCount', header: m.hosting_requests(), cell: ({ row }) => formatNumber(row.original.requestCount) },
      { id: 'total', accessorKey: 'total', header: m.money_total(), cell: ({ row }) => <span className="font-medium">{money(row.original.total)}</span> },
      { id: 'actions', header: () => <span className="sr-only">{m.column_actions()}</span>, enableSorting: false, meta: { className: 'text-end' }, cell: ({ row }) => actions(row.original) },
    ]
    return { money, status, actions, period, due, columns }
  }, [site])

  return (
    <>
      <DataTable
        label={m.hosting_tab_invoices()}
        columns={columns}
        rows={site.invoices}
        rowId={(row) => `${row.year}-${row.month}`}
        empty={<EmptyState icon={CloudServerIcon} title={m.hosting_no_invoices()} description={m.hosting_no_invoices_hint()} />}
        renderCard={(invoice) => (
          <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between gap-3">
              <span className="font-semibold">{period(invoice)}</span>
              <span className="font-semibold">{money(invoice.total)}</span>
            </div>
            {status(invoice)}
            {invoice.status !== 'paid' && <span className="text-muted-foreground text-xs">{m.hosting_due_by({ date: due(invoice) })}</span>}
            {actions(invoice)}
          </div>
        )}
      />
      {open && <InvoiceDialog invoice={open} currency={site.currency} onClose={() => setOpen(undefined)} />}
      {paying && <RecordHostingPayment site={site} invoice={paying} onClose={() => setPaying(undefined)} onDone={reload} />}
    </>
  )
}

function InvoiceDialog({ invoice, currency, onClose }: { invoice: HostingInvoice; currency: string; onClose: () => void }) {
  useReturnFocus()
  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogPopup className="max-w-2xl">
        <DialogHeader>
          <DialogTitle>{formatMonth(invoice.year, invoice.month)}</DialogTitle>
        </DialogHeader>
        <DialogPanel>
          <Breakdown invoice={invoice} currency={currency} />
        </DialogPanel>
        <DialogFooter>
          <DialogClose render={<Button variant="outline" />}>{m.close()}</DialogClose>
        </DialogFooter>
      </DialogPopup>
    </Dialog>
  )
}

function Usage({ site, current }: { site: HostingSite; current?: HostingInvoice }) {
  if (!current && site.daily.length === 0) {
    return <EmptyState icon={CloudServerIcon} title={m.hosting_no_usage()} description={m.hosting_no_invoices_hint()} />
  }
  const money = (amount: number) => formatMoney(amount, site.currency)
  const extras = [
    site.r2 && {
      title: m.hosting_files_title(),
      description: site.r2.withinFreeTier ? m.hosting_within_free() : m.hosting_over_free(),
      rows: [[m.hosting_storage_used(), m.hosting_gigabytes({ value: formatNumber(site.r2.storageGbUsed) })]],
    },
    site.redis && {
      title: m.hosting_cache_title(),
      description: site.redis.enabled ? m.hosting_cache_on() : m.hosting_cache_off(),
      rows: site.redis.enabled
        ? [
            [m.hosting_commands(), formatNumber(site.redis.commandsUsed)],
            [m.hosting_peak_storage(), m.hosting_gigabytes({ value: formatNumber(site.redis.peakGbUsed) })],
            [m.hosting_redis_commands_cost(), money(site.redis.commandCost)],
            [m.hosting_redis_storage_cost(), money(site.redis.storageCost)],
            [m.money_total(), money(site.redis.total)],
          ]
        : [],
    },
  ].filter((item) => !!item)

  return (
    <div className="flex flex-col gap-4">
      {site.daily.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="text-base" render={<h2 />}>
              {m.hosting_daily_title()}
            </CardTitle>
          </CardHeader>
          <CardPanel className="ps-3">
            <Suspense fallback={<Skeleton className="h-64 w-full" />}>
              <UsageChart daily={site.daily} />
            </Suspense>
          </CardPanel>
        </Card>
      )}
      <div className="grid items-start gap-4 xl:grid-cols-3">
        {current && (
          <Card className="xl:col-span-2">
            <CardHeader>
              <CardTitle className="text-base" render={<h2 />}>
                {formatMonth(current.year, current.month)}
              </CardTitle>
              <CardDescription>{m.hosting_accumulating_hint()}</CardDescription>
            </CardHeader>
            <CardPanel>
              <Breakdown invoice={current} currency={site.currency} />
            </CardPanel>
          </Card>
        )}
        <div className="flex flex-col gap-4">
          {extras.map((extra) => (
            <Card key={extra.title}>
              <CardHeader>
                <CardTitle className="text-base" render={<h2 />}>
                  {extra.title}
                </CardTitle>
                <CardDescription>{extra.description}</CardDescription>
              </CardHeader>
              {extra.rows.length > 0 && (
                <CardPanel>
                  <dl className="divide-y rounded-lg border text-sm">
                    {extra.rows.map(([label, value]) => (
                      <div key={label} className="flex justify-between gap-4 px-3 py-2">
                        <dt className="text-muted-foreground">{label}</dt>
                        <dd className="tabular-nums">{value}</dd>
                      </div>
                    ))}
                  </dl>
                </CardPanel>
              )}
            </Card>
          ))}
        </div>
      </div>
    </div>
  )
}

function Payments({ site }: { site: HostingSite }) {
  const money = (amount: number) => <span className="tabular-nums">{formatMoney(amount, site.currency)}</span>
  const charged = (payment: HostingPayment) => <span className="tabular-nums">{formatMoney(payment.charged.amount, payment.charged.currency)}</span>
  const rate = (payment: HostingPayment) => formatExchange(payment.charged.rate, site.currency, payment.charged.currency)
  const tax = (payment: HostingPayment) => formatMoney(payment.localTax, payment.charged.currency)
  const difference = ({ charged }: HostingPayment) =>
    charged.amount === charged.expected ? null : (
      <span className="text-warning-foreground text-xs">{m.hosting_computed({ amount: formatMoney(charged.expected, charged.currency) })}</span>
    )
  const months = (payment: HostingPayment) => formatList(payment.covers.map(({ year, month }) => formatMonth(year, month)))
  const confirmation = (payment: HostingPayment) => {
    const invoices = site.invoices.filter((invoice) => payment.covers.some((cover) => samePeriod(cover, invoice)))
    const balance = invoices.reduce((total, invoice) => total + balanceOf(site, invoice), 0)
    return (
      <span className="flex flex-col items-start gap-1">
        {balance > 0 ? (
          <Badge variant="warning">{m.hosting_part_paid({ amount: formatMoney(balance, site.currency) })}</Badge>
        ) : invoices.every((invoice) => invoice.status === 'paid') ? (
          <Badge variant="success">{m.hosting_confirmed()}</Badge>
        ) : (
          <Badge variant="warning">{m.hosting_unconfirmed_short()}</Badge>
        )}
        {payment.extra > 0 && <Badge variant="info">{m.balance_to({ amount: formatMoney(payment.extra, payment.charged.currency) })}</Badge>}
      </span>
    )
  }

  const columns: ColumnDef<HostingPayment>[] = [
    { id: 'date', accessorKey: 'date', header: m.column_date(), cell: ({ row }) => formatDueDate(row.original.date) },
    { id: 'number', accessorKey: 'number', header: m.column_receipt(), cell: ({ row }) => <bdi dir="ltr">{row.original.number}</bdi> },
    { id: 'period', header: m.hosting_period(), enableSorting: false, cell: ({ row }) => months(row.original) },
    { id: 'method', header: m.payment_method(), enableSorting: false, cell: ({ row }) => <MethodName method={row.original.method} /> },
    { id: 'amount', accessorKey: 'amount', header: m.column_amount(), cell: ({ row }) => money(row.original.amount) },
    { id: 'tax', header: m.tax(), enableSorting: false, cell: ({ row }) => <span className="tabular-nums">{tax(row.original)}</span> },
    { id: 'charged', header: m.payment_charged(), enableSorting: false, cell: ({ row }) => (
        <span className="flex flex-col">
          {charged(row.original)}
          <span className="text-muted-foreground text-xs">{rate(row.original)}</span>
          {difference(row.original)}
        </span>
      ),
    },
    { id: 'site', header: m.column_status(), enableSorting: false, cell: ({ row }) => confirmation(row.original) },
  ]

  return (
    <DataTable
      label={m.hosting_tab_payments()}
      columns={columns}
      rows={site.payments.toSorted((a, b) => b.date.localeCompare(a.date))}
      rowId={(row) => row.pid}
      empty={<EmptyState icon={CloudServerIcon} title={m.payments_empty()} />}
      renderCard={(payment) => (
        <div className="flex flex-col gap-2">
          <div className="flex items-center justify-between gap-3">
            <span className="font-semibold">{months(payment)}</span>
            {confirmation(payment)}
          </div>
          <div className="flex items-center justify-between gap-3 text-sm">
            <MethodName method={payment.method} />
            <span className="font-medium">{charged(payment)}</span>
          </div>
          <span className="text-muted-foreground text-xs">
            {formatMoney(payment.amount, site.currency)} · {m.tax()} {tax(payment)} · {rate(payment)}
          </span>
          {difference(payment)}
          <span className="text-muted-foreground text-xs">
            {formatDueDate(payment.date)} · <bdi dir="ltr">{payment.number}</bdi>
          </span>
        </div>
      )}
    />
  )
}
