import { RepeatIcon } from '@hugeicons/core-free-icons'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDay, formatMoney, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { useSource } from '../projects/useSource'
import { monthlyGross, servicesSource, type Service, type ServiceBill } from '../services/source'
import { AskActions } from '../shell/EmptyActions'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'

const statusLabel = { active: m.service_active, paused: m.service_paused, ended: m.service_ended }
const statusVariant = { active: 'success', paused: 'warning', ended: 'secondary' } as const
const billLabel = { open: m.service_bill_open, paid: m.service_bill_paid, removed: m.service_bill_removed }
const billVariant = { open: 'warning', paid: 'success', removed: 'secondary' } as const

const month = (period: string) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(period))

export function Services() {
  const { current } = usePanel()
  const { data, failed, reload } = useSource(current?.pid, servicesSource.services)

  return (
    <Page title={m.menu_services()} description={m.services_description({ organization: current!.name })}>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="flex flex-col gap-4">
          <Skeleton className="h-40 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <div className={surface}>
          <EmptyState icon={RepeatIcon} title={m.services_none()} description={m.services_none_text()}>
            <AskActions label={m.services_none_action()} store />
          </EmptyState>
        </div>
      )}
      {!!data?.length && (
        <ul className="flex flex-col gap-5">
          {data.map((service) => (
            <li key={service.pid}>
              <ServiceCard service={service} />
            </li>
          ))}
        </ul>
      )}
    </Page>
  )
}

function ServiceCard({ service }: { service: Service }) {
  const { current } = usePanel()
  const money = (amount: number) => formatMoney(amount, service.currency)
  const project = service.projectPid && `/o/${current!.pid}/projects/${service.projectPid}`
  const titleId = `service-${service.pid}`

  return (
    <section aria-labelledby={titleId} className={`${surface} overflow-hidden`}>
      <div className="flex flex-wrap items-start justify-between gap-3 border-b bg-muted/20 px-5 py-4 sm:px-6">
        <div className="flex min-w-0 flex-col gap-1">
          <h2 id={titleId} className="text-base font-semibold wrap-anywhere sm:text-lg">
            <bdi>{service.name}</bdi>
          </h2>
          <p className="text-sm text-muted-foreground">
            {m.service_summary({ amount: money(monthlyGross(service)), day: formatNumber(service.billingDay) })}
            {service.nextBillOn && service.status === 'active' && ` · ${m.service_next({ date: formatDay(service.nextBillOn) })}`}
          </p>
        </div>
        <Badge variant={statusVariant[service.status]}>{statusLabel[service.status]()}</Badge>
      </div>
      <div className="flex flex-col gap-4 p-5 sm:p-6">
      {service.owed > 0 && (
        <p className="text-sm font-semibold">
          {m.service_owed({ amount: money(service.owed) })}
        </p>
      )}
      {service.bills.length ? (
        <ul className="divide-y rounded-lg border">
          {service.bills.map((bill) => (
            <BillRow key={bill.pid} bill={bill} money={money} project={project || undefined} />
          ))}
        </ul>
      ) : (
        <p className="text-sm text-muted-foreground">{m.service_no_bills()}</p>
      )}
      </div>
    </section>
  )
}

function BillRow({ bill, money, project }: { bill: ServiceBill; money: (amount: number) => string; project?: string }) {
  return (
    <li className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-2 px-4 py-3 sm:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto_auto]">
      <span className="font-semibold">{month(bill.period)}</span>
      <span className="text-sm text-muted-foreground max-sm:order-3">{bill.dueOn && m.service_due({ date: formatDay(bill.dueOn) })}</span>
      <bdi className="tabular-nums sm:text-end">{money(bill.gross)}</bdi>
      <Badge variant={billVariant[bill.status]} className="max-sm:order-4 justify-self-end">
        {billLabel[bill.status]()}
      </Badge>
      {bill.status === 'open' && project ? (
        <Button size="sm" className="max-sm:order-5 justify-self-end" render={<Link to={project} />}>
          {m.service_pay()}
        </Button>
      ) : (
        <span className="max-sm:hidden" />
      )}
    </li>
  )
}
