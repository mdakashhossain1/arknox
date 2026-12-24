import { AlertCircleIcon, Clock01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { formatDay, formatMoney, formatMonth, formatNumber } from '../format'
import type { Line } from '../hosting/ledger'
import { months, periodKey } from '../hosting/months'
import { m } from '../paraglide/messages'
import type { InvoiceSummary, Site } from '../hosting/types'

export function Health({ site }: { site: Site }) {
  if (!site.monitor) {
    return (
      <Badge variant="error" size="lg">
        {m.hosting_unreachable()}
      </Badge>
    )
  }
  if (months(site).stopped) {
    return (
      <Badge variant="error" size="lg">
        {m.hosting_stopped()}
      </Badge>
    )
  }
  const { status, ping_ms } = site.monitor.health
  return (
    <span className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
      <Badge variant={status === 'healthy' ? 'success' : 'error'} size="lg">
        {status === 'healthy' ? m.hosting_healthy() : m.hosting_unhealthy()}
      </Badge>
      {ping_ms !== null && <bdi>{m.hosting_ping({ value: formatNumber(ping_ms) })}</bdi>}
    </span>
  )
}

export function Standing({ site, onPayAll }: { site: Site; onPayAll?: () => void }) {
  const { stopped, due, owed, pending, payable, waiting, unsent, line } = months(site)
  const money = (value: number) => formatMoney(value, site.currency)

  if (stopped) {
    return (
      <div
        role="alert"
        className="grid gap-x-10 gap-y-3 rounded-lg border border-destructive/40 bg-destructive/6 px-4 py-3 lg:grid-cols-[minmax(0,1fr)_minmax(0,26rem)]"
      >
        <div className="flex flex-col items-start gap-3">
          <p className="flex items-center gap-2 font-bold text-destructive-foreground">
            <HugeiconsIcon icon={AlertCircleIcon} className="size-5 shrink-0" aria-hidden="true" />
            {m.hosting_stopped()}
          </p>
          <p className="text-sm">{m.hosting_stopped_text()}</p>
          <p className="text-sm text-muted-foreground">{m.hosting_restore_time()}</p>
        </div>
        <div className="flex flex-col gap-3">
          <dl className="grid w-full grid-cols-[1fr_auto] gap-x-4 gap-y-1 text-sm tabular-nums">
            {owed.map((invoice) => (
              <div key={periodKey(invoice.period)} className="col-span-2 grid grid-cols-subgrid">
                <dt>
                  {formatMonth(invoice.period)}
                  <PartPaid site={site} invoice={invoice} line={line(invoice.period)} payable={payable} />
                  {waiting(invoice.period) && (
                    <span className="block text-warning-foreground">{m.hosting_waiting()}</span>
                  )}
                </dt>
                <dd className="justify-self-end">
                  <bdi>{money(payable(invoice))}</bdi>
                </dd>
              </div>
            ))}
            <div className="col-span-2 grid grid-cols-subgrid border-t pt-1 font-bold">
              <dt>{m.hosting_restore_total()}</dt>
              <dd className="justify-self-end">
                <bdi>{money(pending)}</bdi>
              </dd>
            </div>
          </dl>
          <p className="text-sm text-muted-foreground">{m.hosting_incl_tax()}</p>
        </div>
        {onPayAll && unsent.periods.length > 0 && (
          <Button className="justify-self-start lg:col-span-2" onClick={onPayAll}>
            {m.hosting_pay_all()}
          </Button>
        )}
      </div>
    )
  }

  if (!due) return null

  return (
    <p role="status" className="flex items-start gap-2 rounded-lg border border-warning/40 bg-warning/8 px-4 py-3 text-sm font-semibold text-warning-foreground">
      <HugeiconsIcon icon={Clock01Icon} className="size-5 shrink-0" aria-hidden="true" />
      {due.daysLeft
        ? m.hosting_due_warning({ date: formatDay(due.by), days: formatNumber(due.daysLeft) })
        : m.hosting_due_today({ date: formatDay(due.by) })}
    </p>
  )
}

type PartPaidProps = {
  site: Site
  invoice: InvoiceSummary
  line: Line | undefined
  payable: (invoice: InvoiceSummary) => number
}

export function PartPaid({ site, invoice, line, payable }: PartPaidProps) {
  if (!line?.owed) return null
  const money = (value: number) => formatMoney(value, site.currency)
  return (
    <span className="block text-muted-foreground">
      {line.received > 0 &&
        m.hosting_part_received({ received: money(line.received), balance: money(payable(invoice)) })}
    </span>
  )
}
