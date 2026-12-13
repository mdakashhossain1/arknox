import type { HostingInvoice } from '../../data/hosting'
import { formatMoney, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'

export function Breakdown({ invoice, currency }: { invoice: HostingInvoice; currency: string }) {
  const money = (amount: number) => formatMoney(amount, currency)
  const groups = [
    [
      [m.hosting_base_rent(), money(invoice.baseRent)],
      [m.hosting_requests(), formatNumber(invoice.requestCount)],
      [m.hosting_free_quota(), formatNumber(invoice.freeQuota)],
      [m.hosting_overage_requests(), formatNumber(invoice.overageRequests)],
      [m.hosting_overage_amount(), money(invoice.overageAmount)],
      [m.hosting_total_time(), m.hosting_milliseconds({ value: formatNumber(invoice.totalTimeMs) })],
      [m.hosting_avg_response(), m.hosting_milliseconds({ value: formatNumber(invoice.avgResponseMs) })],
    ],
    [
      [m.hosting_r2_overage(), money(invoice.r2Overage)],
      [m.hosting_r2_storage(), money(invoice.r2Storage)],
      [m.hosting_r2_class_a(), money(invoice.r2ClassA)],
      [m.hosting_r2_class_b(), money(invoice.r2ClassB)],
      [m.hosting_redis_amount(), money(invoice.redisAmount)],
      [m.hosting_redis_commands_cost(), money(invoice.redisCommand)],
      [m.hosting_redis_storage_cost(), money(invoice.redisStorage)],
    ],
  ]

  return (
    <div className="@container flex flex-col gap-3">
      <div className="grid gap-3 @xl:grid-cols-2">
        {groups.map((rows) => (
          <dl key={rows[0]![0]} className="divide-y rounded-lg border text-sm">
            {rows.map(([label, value]) => (
              <div key={label} className="flex justify-between gap-4 px-3 py-2">
                <dt className="text-muted-foreground">{label}</dt>
                <dd className="tabular-nums">{value}</dd>
              </div>
            ))}
          </dl>
        ))}
      </div>
      <p className="flex justify-between gap-4 rounded-lg bg-muted px-3 py-2 font-semibold text-sm">
        <span>{m.money_total()}</span>
        <span className="tabular-nums">{money(invoice.total)}</span>
      </p>
    </div>
  )
}
