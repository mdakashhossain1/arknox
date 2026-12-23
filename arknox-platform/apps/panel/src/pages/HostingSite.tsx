import { useCallback, useId, useRef, useState } from 'react'
import { useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDay, formatMoney, formatMonth, formatNumber, formatPercent, formatRate, isolate } from '../format'
import type { Line } from '../hosting/ledger'
import { useForecast } from '../balance/useForecast'
import { months, periodKey, toLocal, toMinor } from '../hosting/months'
import { hostingSource, sampleBankAccount } from '../hosting/sample'
import type { HostingPayment, InvoiceSummary, Monitor, Period, Site } from '../hosting/types'
import { m } from '../paraglide/messages'
import { SampleNotice } from '../projects/SampleMarker'
import { taxOn } from '../projects/totals'
import { useSource } from '../projects/useSource'
import { LoadFailure, NotFound, Page, Section, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { Unreachable } from './Hosting'
import { BalanceWill } from './BalanceWill'
import { Health, PartPaid, Standing } from './hostingParts'
import { MethodName } from './MethodName'
import { PayForm, PayShell } from './PayForm'

const badges = {
  running: { variant: 'info', label: m.hosting_status_running },
  due: { variant: 'warning', label: m.hosting_status_unpaid },
  overdue: { variant: 'error', label: m.hosting_status_overdue },
  paid: { variant: 'success', label: m.hosting_status_paid },
} as const

type Paying = { periods: Period[]; amount: number; total: number; amountUsd: number; name: string }

export function HostingSite() {
  const { current } = usePanel()
  const { site: pid } = useParams()
  const { data, failed, reload } = useSource(current?.pid, hostingSource.sites)
  const site = data?.find((item) => item.pid === pid)
  const back = { to: `/o/${current!.pid}/hosting`, label: m.menu_hosting() }

  if (data && !site) return <NotFound />

  if (!site) {
    return (
      <Page title={m.menu_hosting()} back={back}>
        {failed ? (
          <LoadFailure message={m.error_generic()} onRetry={reload} />
        ) : (
          <div role="status" aria-label={m.loading()} className="flex flex-col gap-4">
            <Skeleton className="h-36 rounded-xl motion-reduce:animate-none" />
            <Skeleton className="h-56 rounded-xl motion-reduce:animate-none" />
          </div>
        )}
      </Page>
    )
  }

  return (
    <Page title={site.address} back={back} action={<Health site={site} />}>
      <SampleNotice text={m.hosting_sample_text()} />
      <Details key={site.pid} orgPid={current!.pid} site={site} reload={reload} />
    </Page>
  )
}

function Details({ orgPid, site, reload }: { orgPid: string; site: Site; reload: () => void }) {
  const { bills } = useForecast({ hosting: true })
  const { past, amount, payable, usd, pending, waiting, confirming, overdue, unsent, received, line } = months(site)
  const current = site.monitor?.current
  const rows = current ? [current, ...past] : past
  const [selected, setSelected] = useState<Period | undefined>(current?.period)
  const [paying, setPaying] = useState<Paying>()
  const [shown, setShown] = useState(paying)
  const [sent, setSent] = useState(false)
  const sentNote = useRef<HTMLParagraphElement>(null)
  if (paying && paying !== shown) setShown(paying)
  const money = (value: number) => formatMoney(value, site.currency)

  function settled(invoice: InvoiceSummary) {
    const taken = line(invoice.period)?.received
    return taken
      ? formatMoney(taken, site.currency)
      : formatMoney(toMinor(invoice.total_usd, 'USD'), 'USD')
  }

  return (
    <>
      {!site.monitor && <Unreachable onRetry={reload} />}
      <Standing site={site} onPayAll={() => setPaying({ ...unsent, name: site.address })} />
      {site.monitor && <Summary monitor={site.monitor} pending={money(pending)} />}
      {site.monitor && (
        <div className="grid items-start gap-7 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
          <Section title={m.hosting_invoices()} description={m.hosting_rate_note()}>
            <ul className="-my-1 flex flex-col">
              {rows.map((invoice) => {
                const key = periodKey(invoice.period)
                const running = invoice.status === 'accumulating'
                const entry = line(invoice.period)
                const open = !!entry?.owed
                const state = running ? 'running' : !open ? 'paid' : overdue(invoice.period) ? 'overdue' : 'due'
                const badge = badges[state]
                const month = formatMonth(invoice.period)
                return (
                  <li key={key} className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b py-3.5 last:border-b-0">
                    <span className="flex min-w-40 flex-1 flex-col items-start gap-1">
                      <span className="font-semibold">{month}</span>
                      <span className="flex flex-wrap gap-1.5">
                        <Badge variant={badge.variant}>{badge.label()}</Badge>
                        {open && entry.received > 0 && (
                          <Badge variant="warning">{m.hosting_part_paid()}</Badge>
                        )}
                      </span>
                      <span className="text-sm">
                        <PartPaid site={site} invoice={invoice} line={entry} payable={payable} />
                      </span>
                      {running && (
                        <BalanceWill bill={bills?.find((bill) => bill.key === site.pid)} />
                      )}
                      {!!entry?.byBalance && (
                        <span className="text-sm text-success-foreground">
                          {m.balance_paid_from({ amount: formatMoney(entry.byBalance, site.currency) })}
                        </span>
                      )}
                      {running && <span className="text-sm text-muted-foreground">{m.hosting_running_note()}</span>}
                      {confirming(invoice.period) && (
                        <span className="text-sm text-muted-foreground">{m.hosting_confirming()}</span>
                      )}
                      {waiting(invoice.period) && (
                        <span className="text-sm text-warning-foreground">{m.hosting_waiting()}</span>
                      )}
                    </span>
                    <bdi className="font-bold tabular-nums">
                      {running ? money(amount(invoice)) : open ? money(payable(invoice)) : settled(invoice)}
                    </bdi>
                    <span className="flex gap-2">
                      <Button
                        variant="outline"
                        size="sm"
                        aria-pressed={!!selected && periodKey(selected) === key}
                        aria-label={m.hosting_breakdown_named({ month })}
                        onClick={() => setSelected(invoice.period)}
                      >
                        {m.hosting_breakdown()}
                      </Button>
                      {open && !waiting(invoice.period) && (
                        <Button
                          size="sm"
                          aria-label={m.pay_named({ name: month })}
                          onClick={() =>
                            setPaying({
                              periods: [invoice.period],
                              amount: amount(invoice),
                              total: payable(invoice),
                              amountUsd: usd([invoice]),
                              name: month,
                            })
                          }
                        >
                          {m.pay()}
                        </Button>
                      )}
                    </span>
                  </li>
                )
              })}
            </ul>
          </Section>
          {selected && (
            <Breakdown
              orgPid={orgPid}
              site={site}
              period={selected}
              confirming={confirming(selected)}
              line={line(selected)}
            />
          )}
        </div>
      )}
      <div className="grid items-start gap-7 xl:grid-cols-2">
        <Received site={site} received={received} confirming={confirming} />
        {!!site.monitor?.daily.length && <Daily daily={site.monitor.daily} />}
      </div>
      {sent && (
        <p
          ref={sentNote}
          tabIndex={-1}
          className="rounded-md text-sm text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {m.pay_reference_sample()}
        </p>
      )}
      <PayShell
        open={!!paying}
        focusAfterSubmit={sentNote}
        onSubmitted={() => {
          setSent(true)
          reload()
        }}
        onClose={() => setPaying(undefined)}
      >
        {(submitted) =>
          shown && (
            <PayForm
              title={m.pay_title({ name: shown.name })}
              dueAmount={shown.total}
              amount={shown.amount}
              fixedTax={shown.total - shown.amount}
              terms={site}
              currencyNote={m.hosting_pay_local()}
              source={<SourceAmount site={site} amountUsd={shown.amountUsd} />}
              onTransfer={(value, reference) =>
                hostingSource.submitTransfer(orgPid, site.pid, {
                  periods: shown.periods,
                  amount: value + shown.total - shown.amount,
                  reference,
                })
              }
              onSubmitted={submitted}
              bankAccount={sampleBankAccount}
            />
          )
        }
      </PayShell>
    </>
  )
}

function SourceAmount({ site, amountUsd }: { site: Site; amountUsd: number }) {
  return (
    <div className="flex flex-col gap-1 rounded-lg bg-stage px-3 py-2 text-sm tabular-nums">
      <p className="flex justify-between gap-4">
        <span>{m.hosting_source_amount()}</span>
        <bdi className="font-semibold">{formatMoney(amountUsd, 'USD')}</bdi>
      </p>
      <p className="flex flex-wrap items-center justify-between gap-2">
        <bdi dir="ltr">{m.payment_rate({ from: 'USD', rate: formatRate(site.localPerUsd), to: site.currency })}</bdi>
        <Badge variant="warning">{m.hosting_sample_rate()}</Badge>
      </p>
    </div>
  )
}

function Balance({ site, total, balance }: { site: Site; total: number; balance: number }) {
  const tax = taxOn(balance, site.taxBasisPoints)
  const rows = [
    [m.pay_breakdown_amount(), total],
    ...(total > balance ? [[m.hosting_covered(), balance - total] as const] : []),
    [m.pay_breakdown_tax({ rate: formatPercent(site.taxBasisPoints / 10_000) }), tax],
  ] as const

  return (
    <>
      {rows.map(([label, value]) => (
        <div key={label} className="col-span-2 grid grid-cols-subgrid gap-x-4">
          <dt className="text-muted-foreground">{label}</dt>
          <dd className="justify-self-end">
            <bdi>{formatMoney(value, site.currency)}</bdi>
          </dd>
        </div>
      ))}
      <div className="col-span-2 grid grid-cols-subgrid gap-x-4 border-t pt-2 text-base font-bold">
        <dt>{m.pay_breakdown_total()}</dt>
        <dd className="justify-self-end">
          <bdi>{formatMoney(balance + tax, site.currency)}</bdi>
        </dd>
      </div>
      <p className="col-span-2 text-muted-foreground">{m.hosting_incl_tax()}</p>
    </>
  )
}

function Summary({ monitor, pending }: { monitor: Monitor; pending: string }) {
  const { request_count, total_time_ms, avg_response_ms } = monitor.usage
  const figures = [
    { label: m.hosting_requests_month(), value: formatNumber(request_count) },
    { label: m.hosting_total_time(), value: m.hosting_ms({ value: formatNumber(total_time_ms) }) },
    { label: m.hosting_avg_response(), value: m.hosting_ms({ value: formatNumber(avg_response_ms) }) },
    { label: m.hosting_total_pending(), value: pending, note: m.hosting_incl_tax() },
  ]

  return (
    <dl className={`${surface} grid grid-cols-2 gap-4 p-5 sm:p-7 md:grid-cols-4`}>
      {figures.map(({ label, value, note }) => (
        <div key={label} className="flex min-w-0 flex-col items-start gap-0.5">
          <dt className="text-sm text-muted-foreground">{label}</dt>
          <dd className="text-xl font-bold tabular-nums wrap-anywhere">
            <bdi>{value}</bdi>
          </dd>
          {note && <dd className="text-sm text-muted-foreground">{note}</dd>}
        </div>
      ))}
    </dl>
  )
}

type BreakdownProps = {
  orgPid: string
  site: Site
  period: Period
  confirming: boolean
  line: Line | undefined
}

function Breakdown({ orgPid, site, period, confirming, line }: BreakdownProps) {
  const load = useCallback(
    (key: string) => {
      const [year, month] = key.split('-').map(Number)
      return hostingSource.invoice(orgPid, site.pid, { year, month })
    },
    [orgPid, site.pid],
  )
  const { data, failed, reload } = useSource(periodKey(period), load)
  const money = (value: number) =>
    data?.status === 'paid' || confirming
      ? formatMoney(toMinor(value, 'USD'), 'USD')
      : formatMoney(toLocal(value, site), site.currency)
  const count = (value: number) => formatNumber(value)
  const time = (value: number) => m.hosting_ms({ value: formatNumber(value) })
  const rows = data && [
    [m.hosting_requests(), count(data.request_count)],
    [m.hosting_free_quota(), count(data.free_quota)],
    [m.hosting_overage_requests(), count(data.overage_requests)],
    [m.hosting_total_time(), time(data.total_time_ms)],
    [m.hosting_avg_response(), time(data.avg_response_ms)],
    [m.hosting_base_rent(), money(data.base_rent_usd)],
    [m.hosting_request_charge(), money(data.overage_amount)],
    [m.hosting_file_charge(), money(data.r2_overage_amount)],
    [m.hosting_file_storage(), money(data.r2_storage_cost)],
    [m.hosting_file_class_a(), money(data.r2_class_a_cost)],
    [m.hosting_file_class_b(), money(data.r2_class_b_cost)],
    [m.hosting_cache_charge(), money(data.redis_amount)],
    [m.hosting_cache_commands(), money(data.redis_command_cost)],
    [m.hosting_cache_storage(), money(data.redis_storage_cost)],
  ]

  return (
    <Section title={m.hosting_breakdown_named({ month: formatMonth(period) })}>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()}>
          <Skeleton className="h-56 motion-reduce:animate-none" />
        </div>
      )}
      {data && (
        <dl className="grid grid-cols-[1fr_auto] gap-y-1.5 text-sm tabular-nums">
          {rows!.map(([label, value]) => (
            <div key={label} className="col-span-2 grid grid-cols-subgrid gap-x-4">
              <dt className="text-muted-foreground">{label}</dt>
              <dd className="justify-self-end">
                <bdi>{value}</bdi>
              </dd>
            </div>
          ))}
          {line?.owed ? (
            <Balance site={site} total={toLocal(data.total_usd, site)} balance={toLocal(line.balance / 100, site)} />
          ) : (
            <>
              <div className="col-span-2 grid grid-cols-subgrid gap-x-4 border-t pt-2 text-base font-bold">
                <dt>{m.project_total()}</dt>
                <dd className="justify-self-end">
                  <bdi>{money(data.total_usd)}</bdi>
                </dd>
              </div>
            </>
          )}
          {confirming && <p className="col-span-2 text-muted-foreground">{m.hosting_confirming()}</p>}
          {data.paid_at && (
            <p className="col-span-2 text-success-foreground">{m.payment_paid_on({ date: formatDay(data.paid_at) })}</p>
          )}
        </dl>
      )}
    </Section>
  )
}

type ReceivedItem = {
  period: Period
  amount: number
  currency: string
  payment: HostingPayment | undefined
  creditedUsd: number
  extra: number
}

type ReceivedProps = { site: Site; received: ReceivedItem[]; confirming: (period: Period) => boolean }

function Received({ site, received, confirming }: ReceivedProps) {
  function charged({ charged, exchangeRate }: HostingPayment, creditedUsd: number) {
    const amounts = m.payment_charged({
      charged: formatMoney(charged.amount, charged.currency),
      credited: formatMoney(creditedUsd, 'USD'),
    })
    const rate = isolate(m.payment_rate({ from: 'USD', rate: formatRate(exchangeRate), to: charged.currency }))
    return `${amounts} · ${rate}`
  }

  return (
    <Section title={m.hosting_received()}>
      {received.length || site.transfers.length ? (
        <ul className="-my-1 flex flex-col">
          {site.transfers.map((transfer) => (
            <li key={transfer.pid} className="flex justify-between gap-4 border-b py-3.5 last:border-b-0">
              <span className="flex min-w-0 flex-col items-start">
                <span className="font-semibold">{transfer.periods.map(formatMonth).join(' · ')}</span>
                <span className="text-sm text-warning-foreground">{m.hosting_waiting()}</span>
                <span className="text-sm text-muted-foreground wrap-anywhere">
                  {m.payment_transfer_submitted({
                    amount: formatMoney(transfer.amount, site.currency),
                    reference: transfer.reference,
                  })}
                </span>
              </span>
              <bdi className="font-bold tabular-nums">{formatMoney(transfer.amount, site.currency)}</bdi>
            </li>
          ))}
          {received.map(({ period, amount, currency, payment, creditedUsd, extra }) => (
            <li key={`${periodKey(period)} ${payment?.at}`} className="flex justify-between gap-4 border-b py-3.5 last:border-b-0">
              <span className="flex min-w-0 flex-col items-start">
                <span className="font-semibold">{formatMonth(period)}</span>
                {payment ? (
                  <>
                    <span className="text-sm text-success-foreground">
                      {m.payment_paid_on({ date: formatDay(payment.at) })} · <MethodName method={payment.method} />
                    </span>
                    <span className="text-sm text-muted-foreground">{charged(payment, creditedUsd)}</span>
                {extra > 0 && (
                  <span className="text-sm text-success-foreground">
                    {m.balance_extra_went({ amount: formatMoney(extra, currency) })}
                  </span>
                )}
                    {confirming(period) && (
                      <span className="text-sm text-muted-foreground">{m.hosting_confirming()}</span>
                    )}
                  </>
                ) : (
                  <span className="text-sm text-muted-foreground">{m.hosting_no_record()}</span>
                )}
              </span>
              <bdi className="font-bold tabular-nums">{formatMoney(amount, currency)}</bdi>
            </li>
          ))}
        </ul>
      ) : (
        <p className="text-muted-foreground">{m.hosting_no_received()}</p>
      )}
    </Section>
  )
}

function Daily({ daily }: { daily: Monitor['daily'] }) {
  const oldestFirst = [...daily].reverse()
  const most = Math.max(1, ...daily.map((day) => day.request_count))
  const id = useId()
  const label = (day: Monitor['daily'][number]) =>
    m.hosting_day_requests({ date: formatDay(day.date), count: formatNumber(day.request_count) })

  return (
    <Section title={<span id={id}>{m.hosting_daily()}</span>}>
      <ul aria-labelledby={id} className="flex h-32 items-end gap-0.5">
        {oldestFirst.map((day) => (
          <li key={day.date} title={label(day)} className="flex h-full min-w-0 flex-1 items-end">
            <span className="sr-only">{label(day)}</span>
            <span
              aria-hidden="true"
              className="w-full rounded-t-sm bg-primary/70"
              style={{ height: `${(day.request_count / most) * 100}%` }}
            />
          </li>
        ))}
      </ul>
      <p className="flex justify-between gap-4 text-sm text-muted-foreground">
        <span>{formatDay(oldestFirst[0].date)}</span>
        <span>{formatDay(oldestFirst.at(-1)!.date)}</span>
      </p>
    </Section>
  )
}
