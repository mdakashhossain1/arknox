import { AlertCircleIcon, ArrowRight01Icon, CloudServerIcon, RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, type ReactNode } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDay, formatMoney, formatMonth, formatNumber } from '../format'
import type { Bill } from '../balance/forecast'
import { useForecast } from '../balance/useForecast'
import { months, periodKey } from '../hosting/months'
import { hostingSource } from '../hosting/sample'
import type { Site } from '../hosting/types'
import { m } from '../paraglide/messages'
import { SampleNotice } from '../projects/SampleMarker'
import { useSource } from '../projects/useSource'
import { AskActions } from '../shell/EmptyActions'
import { LoadFailure, Message, Page, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { BalanceWill } from './BalanceWill'
import { Health, PartPaid, Standing } from './hostingParts'

export function Hosting() {
  const { current } = usePanel()
  const { data, failed, reload } = useSource(current?.pid, hostingSource.sites)
  const { bills } = useForecast({ hosting: true })

  return (
    <Page title={m.menu_hosting()} description={m.hosting_description({ organization: current!.name })}>
      <SampleNotice text={m.hosting_sample_text()} />
      <p className="-mt-4 text-sm text-muted-foreground">{m.hosting_rate_note()}</p>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="flex flex-col gap-4">
          <Skeleton className="h-28 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-48 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <div className={surface}>
          <Message icon={CloudServerIcon} title={m.hosting_none()}>
            <p className="px-6 text-muted-foreground">{m.hosting_none_text()}</p>
            <AskActions label={m.hosting_none_action()} />
          </Message>
        </div>
      )}
      {!!data?.length && (
        <div className="grid items-start gap-7 xl:grid-cols-[20rem_minmax(0,1fr)]">
          <PendingTotal sites={data} />
          <ul className="flex min-w-0 flex-col gap-5">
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

function PendingTotal({ sites }: { sites: Site[] }) {
  const totals = new Map<string, number>()
  for (const site of sites) {
    if (site.monitor) totals.set(site.currency, (totals.get(site.currency) ?? 0) + months(site).pending)
  }

  return (
    <section className={`${surface} flex flex-col gap-3 p-5 sm:p-7`}>
      <h2 className="font-semibold text-muted-foreground">{m.hosting_total_pending()}</h2>
      {[...totals].map(([currency, pending]) => (
        <bdi key={currency} className="self-start text-3xl font-bold tabular-nums">
          {formatMoney(pending, currency)}
        </bdi>
      ))}
      <p className="text-sm text-muted-foreground">{m.hosting_incl_tax()}</p>
      {sites.some((site) => !site.monitor) && (
        <p className="text-sm text-warning-foreground">{m.hosting_total_partial()}</p>
      )}
    </section>
  )
}

export function Unreachable({ onRetry }: { onRetry: () => void }) {
  return (
    <div role="alert" className="flex flex-wrap items-center gap-3 rounded-lg bg-stage px-4 py-3">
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

  return (
    <section aria-labelledby={id} className={`${surface} flex flex-col gap-5 p-5 sm:p-7`}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 id={id} className="min-w-0 text-lg font-bold wrap-anywhere">
          <Link to={`/o/${orgPid}/hosting/${site.pid}`} className="inline-flex items-center gap-1.5 rounded-md hover:underline">
            <bdi>{site.address}</bdi>
            <HugeiconsIcon icon={ArrowRight01Icon} className="size-4.5 shrink-0 rtl:-scale-x-100" aria-hidden="true" />
          </Link>
        </h2>
        <Health site={site} />
      </div>
      {!site.monitor && <Unreachable onRetry={onRetry} />}
      <Standing site={site} />
      <div className={`grid gap-5 ${site.monitor ? 'md:grid-cols-3' : ''}`}>
        {site.monitor && (
          <>
            <Column title={m.hosting_this_month()}>
              {current && (
                <>
                  <bdi className="self-start text-xl font-bold tabular-nums">{money(amount(current))}</bdi>
                  <p className="text-sm text-muted-foreground">
                    {m.hosting_requests_value({ count: formatNumber(current.request_count) })}
                  </p>
                  <BalanceWill bill={bill} />
                  <p className="text-sm text-muted-foreground">{m.hosting_running_note()}</p>
                </>
              )}
            </Column>
            <Column title={m.hosting_unpaid_months()}>
              {owed.length ? (
                <>
                  <ul className="flex flex-col gap-1 text-sm tabular-nums">
                    {owed.map((item) => (
                      <li key={periodKey(item.period)} className="flex justify-between gap-4">
                        <span>
                          {formatMonth(item.period)}
                          <PartPaid site={site} invoice={item} line={line(item.period)} payable={payable} />
                          {waiting(item.period) && (
                            <span className="block text-warning-foreground">{m.hosting_waiting()}</span>
                          )}
                        </span>
                        <bdi className="shrink-0">{money(payable(item))}</bdi>
                      </li>
                    ))}
                  </ul>
                  <p className="flex justify-between gap-4 border-t pt-1 font-bold tabular-nums">
                    <span>{m.hosting_pending()}</span>
                    <bdi>{money(pending)}</bdi>
                  </p>
                  <p className="text-sm text-muted-foreground">{m.hosting_incl_tax()}</p>
                </>
              ) : (
                <p className="text-sm text-muted-foreground">{m.hosting_no_unpaid()}</p>
              )}
            </Column>
          </>
        )}
        <Column title={m.hosting_received()}>
          {received.length ? (
            <ul className="flex flex-col gap-1 text-sm tabular-nums">
              {received.slice(0, 3).map((item) => (
                <li key={`${periodKey(item.period)} ${item.payment?.at}`} className="flex justify-between gap-4">
                  <span>
                    {formatMonth(item.period)}
                    <span className="block text-muted-foreground">
                      {item.payment ? m.payment_paid_on({ date: formatDay(item.payment.at) }) : m.hosting_no_record()}
                    </span>
                    {confirming(item.period) && <span className="block text-muted-foreground">{m.hosting_confirming()}</span>}
                  </span>
                  <bdi className="shrink-0">{formatMoney(item.amount, item.currency)}</bdi>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-sm text-muted-foreground">{m.hosting_no_received()}</p>
          )}
        </Column>
      </div>
    </section>
  )
}

function Column({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex min-w-0 flex-col gap-2">
      <h3 className="text-sm font-semibold text-muted-foreground">{title}</h3>
      {children}
    </div>
  )
}
