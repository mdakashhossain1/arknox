import { AlertCircleIcon, ArrowRight01Icon, CloudServerIcon, RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, type ReactNode } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDay, formatMoney, formatMonth, formatNumber } from '../format'
import type { Bill } from '../balance/forecast'
import { useForecast } from '../balance/useForecast'
import { months, periodKey } from '../hosting/months'
import { hostingSource } from '../hosting/source'
import type { Site } from '../hosting/types'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { AskActions } from '../shell/EmptyActions'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { BalanceWill } from './BalanceWill'
import { Health, PartPaid, Standing } from './hostingParts'

export function Hosting() {
  const { current } = usePanel()
  const { data, failed, reload } = useSource(current?.pid, hostingSource.sites)
  const { bills } = useForecast()

  return (
    <Page
      title={m.menu_hosting()}
      description={m.hosting_description({ organization: current!.name })}
      action={
        <Badge variant="outline" size="lg" className="text-muted-foreground">
          {m.hosting_rate_note()}
        </Badge>
      }
    >
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="flex flex-col gap-5">
          <Skeleton className="h-26 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-52 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-52 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <Card>
          <EmptyState icon={CloudServerIcon} title={m.hosting_none()} description={m.hosting_none_text()}>
            <AskActions label={m.hosting_none_action()} />
          </EmptyState>
        </Card>
      )}
      {!!data?.length && (
        <div className="flex flex-col gap-6">
          <OverviewBar sites={data} />
          <ul className="grid gap-5">
            {data.map((site) => (
              <li key={site.pid}>
                <SiteCard
                  site={site}
                  bill={bills?.find((bill) => bill.key === site.pid)}
                  orgPid={current!.pid}
                  onRetry={reload}
                />
              </li>
            ))}
          </ul>
        </div>
      )}
    </Page>
  )
}

function OverviewBar({ sites }: { sites: Site[] }) {
  const totals = new Map<string, number>()
  let totalRequests = 0
  let pingSum = 0
  let pingCount = 0
  let healthyCount = 0

  for (const site of sites) {
    if (site.monitor) {
      totals.set(site.currency, (totals.get(site.currency) ?? 0) + months(site).pending)
      totalRequests += site.monitor.usage.request_count
      if (site.monitor.health.status === 'healthy' && !months(site).stopped) healthyCount += 1
      if (site.monitor.health.ping_ms !== null) {
        pingSum += site.monitor.health.ping_ms
        pingCount += 1
      }
    }
  }

  const pendingEntries = [...totals]
  const partial = sites.some((site) => !site.monitor)
  const avgPing = pingCount ? Math.round(pingSum / pingCount) : null

  return (
    <Card className="overflow-hidden">
      <dl className="grid grid-cols-2 gap-px bg-border lg:grid-cols-4">
        <Kpi
          label={m.menu_hosting()}
          value={m.home_kpi_sites_count({ count: formatNumber(sites.length) })}
          note={m.home_hosting_healthy({ count: formatNumber(healthyCount) })}
        />
        <Kpi
          label={m.hosting_total_pending()}
          value={pendingEntries.length ? formatMoney(pendingEntries[0]![1], pendingEntries[0]![0]) : '—'}
          note={partial ? m.hosting_total_partial() : m.hosting_incl_tax()}
          warn={partial}
        />
        <Kpi
          label={m.hosting_requests_month()}
          value={formatNumber(totalRequests)}
          note={m.hosting_running_note()}
        />
        <Kpi
          label={m.hosting_avg_response()}
          value={avgPing !== null ? m.hosting_ms({ value: formatNumber(avgPing) }) : '—'}
          note={healthyCount === sites.length ? m.hosting_healthy() : m.hosting_unhealthy()}
        />
      </dl>
    </Card>
  )
}

function Kpi({ label, value, note, warn }: { label: string; value: string; note: string; warn?: boolean }) {
  return (
    <div className="flex flex-col gap-1 bg-card p-4 sm:p-5">
      <dt className="text-xs font-medium text-muted-foreground sm:text-sm">{label}</dt>
      <dd className="text-xl font-bold tracking-tight text-foreground tabular-nums sm:text-2xl">
        <bdi>{value}</bdi>
      </dd>
      <dd className={`text-xs ${warn ? 'font-medium text-warning-foreground' : 'text-muted-foreground'}`}>{note}</dd>
    </div>
  )
}

export function Unreachable({ onRetry }: { onRetry: () => void }) {
  return (
    <div role="alert" className="flex flex-wrap items-center gap-3 rounded-lg border border-destructive/25 bg-destructive/5 px-4 py-3">
      <HugeiconsIcon icon={AlertCircleIcon} className="size-5 shrink-0 text-destructive-foreground" aria-hidden="true" />
      <p className="min-w-48 flex-1 text-sm">{m.hosting_unreachable_text()}</p>
      <Button variant="outline" size="sm" onClick={onRetry}>
        <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
        {m.retry()}
      </Button>
    </div>
  )
}

type SiteCardProps = { site: Site; bill: Bill | undefined; orgPid: string; onRetry: () => void }

function SiteCard({ site, bill, orgPid, onRetry }: SiteCardProps) {
  const { owed, pending, received, amount, payable, waiting, confirming, line } = months(site)
  const current = site.monitor?.current
  const money = (value: number) => formatMoney(value, site.currency)
  const id = useId()
  const siteUrl = `/o/${orgPid}/hosting/${site.pid}`

  return (
    <Card className="overflow-hidden transition-colors hover:border-primary/30">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b bg-muted/20 px-5 py-4 sm:px-6">
        <div className="flex min-w-0 items-center gap-3">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-accent text-primary">
            <HugeiconsIcon icon={CloudServerIcon} className="size-5" aria-hidden="true" />
          </span>
          <div className="flex min-w-0 flex-col gap-0.5">
            <h2 id={id} className="min-w-0 text-base font-bold wrap-anywhere sm:text-lg">
              <Link to={siteUrl} className="inline-flex items-center gap-1.5 rounded-md hover:text-primary">
                <bdi>{site.address}</bdi>
              </Link>
            </h2>
            {site.monitor && (
              <p className="text-xs text-muted-foreground tabular-nums">
                {m.hosting_requests_value({ count: formatNumber(site.monitor.usage.request_count) })}
              </p>
            )}
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-2.5">
          <Health site={site} />
          <Button variant="outline" size="sm" render={<Link to={siteUrl} />}>
            {m.hosting_breakdown()}
            <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" aria-hidden="true" />
          </Button>
        </div>
      </div>

      {(!site.monitor || months(site).stopped || !!months(site).due) && (
        <div className="flex flex-col gap-3 border-b px-5 py-4 sm:px-6">
          {!site.monitor && <Unreachable onRetry={onRetry} />}
          <Standing site={site} />
        </div>
      )}

      <div className={`grid gap-px bg-border ${site.monitor ? 'md:grid-cols-3' : ''}`}>
        {site.monitor && (
          <>
            <Column title={m.hosting_this_month()}>
              {current && (
                <>
                  <bdi className="self-start text-2xl font-bold tracking-tight tabular-nums">{money(amount(current))}</bdi>
                  <p className="text-xs text-muted-foreground">
                    {m.hosting_requests_value({ count: formatNumber(current.request_count) })}
                  </p>
                  <BalanceWill bill={bill} />
                  <p className="mt-auto text-xs text-muted-foreground">{m.hosting_running_note()}</p>
                </>
              )}
            </Column>
            <Column title={m.hosting_unpaid_months()}>
              {owed.length ? (
                <>
                  <ul className="flex flex-col gap-1.5 text-sm tabular-nums">
                    {owed.map((item) => (
                      <li key={periodKey(item.period)} className="flex justify-between gap-4">
                        <span>
                          {formatMonth(item.period)}
                          <PartPaid site={site} invoice={item} line={line(item.period)} payable={payable} />
                          {waiting(item.period) && (
                            <span className="block text-xs text-warning-foreground">{m.hosting_waiting()}</span>
                          )}
                        </span>
                        <bdi className="shrink-0 font-medium">{money(payable(item))}</bdi>
                      </li>
                    ))}
                  </ul>
                  <p className="mt-auto flex justify-between gap-4 border-t pt-2.5 text-sm font-bold tabular-nums">
                    <span>{m.hosting_pending()}</span>
                    <bdi>{money(pending)}</bdi>
                  </p>
                  <p className="text-xs text-muted-foreground">{m.hosting_incl_tax()}</p>
                </>
              ) : (
                <div className="flex flex-1 items-center">
                  <p className="rounded-lg border border-dashed bg-muted/25 px-3 py-2.5 text-xs text-muted-foreground">
                    {m.hosting_no_unpaid()}
                  </p>
                </div>
              )}
            </Column>
          </>
        )}
        <Column title={m.hosting_received()}>
          {received.length ? (
            <ul className="flex flex-col gap-2 text-sm tabular-nums">
              {received.slice(0, 3).map((item) => (
                <li key={`${periodKey(item.period)} ${item.payment?.at}`} className="flex justify-between gap-4">
                  <span>
                    <span className="font-medium">{formatMonth(item.period)}</span>
                    <span className="block text-xs text-muted-foreground">
                      {item.payment ? m.payment_paid_on({ date: formatDay(item.payment.at) }) : m.hosting_no_record()}
                    </span>
                    {confirming(item.period) && <span className="block text-xs text-muted-foreground">{m.hosting_confirming()}</span>}
                  </span>
                  <bdi className="shrink-0 font-semibold">{formatMoney(item.amount, item.currency)}</bdi>
                </li>
              ))}
            </ul>
          ) : (
            <div className="flex flex-1 items-center">
              <p className="rounded-lg border border-dashed bg-muted/25 px-3 py-2.5 text-xs text-muted-foreground">
                {m.hosting_no_received()}
              </p>
            </div>
          )}
        </Column>
      </div>
    </Card>
  )
}

function Column({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex min-w-0 flex-col gap-2.5 bg-card p-5 sm:p-6">
      <h3 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">{title}</h3>
      {children}
    </div>
  )
}
