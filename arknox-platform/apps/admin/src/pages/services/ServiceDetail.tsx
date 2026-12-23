import { Delete02Icon, Edit02Icon, Folder01Icon, PauseIcon, PlayIcon, Search01Icon, StopCircleIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState, type ReactNode } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { DataTable } from '../../components/DataTable'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState, LoadFailure } from '../../components/states'
import { servicesApi, type Service, type ServiceBill, type ServiceStatus } from '../../data/services'
import { formatDueDate, formatMoney, formatNumber, formatRate } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { EditServiceDialog } from './ServiceDialog'
import { BillStatusBadge, ServiceStatusBadge } from './ServiceParts'

export function ServiceDetail() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

const month = (period: string) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(period))

function Page() {
  const { pid = '' } = useParams()
  const { data, error, reload } = useLoad(() => servicesApi.service(pid), `service:${pid}`)
  usePageTitle(data?.name ?? m.nav_services())

  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/services" />}>{m.nav_services()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>{data?.name ?? '…'}</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )

  if (error) {
    return (
      <>
        {crumbs}
        <Card>
          {error === 'not_found' ? (
            <EmptyState icon={Search01Icon} title={errorText.not_found()} description={m.not_found_hint()}>
              <Button variant="outline" render={<Link to="/services" />}>
                {m.nav_services()}
              </Button>
            </EmptyState>
          ) : (
            <LoadFailure error={error} onRetry={reload} />
          )}
        </Card>
      </>
    )
  }
  if (!data || data.pid !== pid) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-4 w-48" />
        <Skeleton className="h-12 w-72" />
        <Skeleton className="h-28 rounded-2xl" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }
  return <Folder service={data} reload={reload} crumbs={crumbs} />
}

type Change = { status: ServiceStatus } | { remove: true }

function Folder({ service, reload, crumbs }: { service: Service; reload: () => void; crumbs: ReactNode }) {
  const navigate = useNavigate()
  const [editing, setEditing] = useState(false)
  const [change, setChange] = useState<Change>()
  const money = (amount: number) => formatMoney(amount, service.currency)
  const ended = service.status === 'ended'
  const removable = service.bills.length === 0 && !service.projectPid

  const stats = [
    { label: m.service_monthly(), value: money(service.monthlyAmount), note: m.tax_extra({ rate: formatRate(service.taxRateBp) }) },
    { label: m.service_day(), value: formatNumber(service.billingDay), note: m.service_due_after({ days: formatNumber(service.dueDays) }) },
    { label: m.service_next_bill(), value: service.nextBillOn ? formatDueDate(service.nextBillOn) : '—' },
    { label: m.service_owed(), value: money(service.owed), note: m.service_open_bills({ count: formatNumber(service.openBills) }) },
  ]

  const columns: ColumnDef<ServiceBill>[] = [
    { id: 'period', accessorKey: 'period', header: m.service_month(), cell: ({ row }) => <span className="font-medium">{month(row.original.period)}</span> },
    { id: 'billOn', accessorKey: 'billOn', header: m.service_billed_on(), cell: ({ row }) => formatDueDate(row.original.billOn) },
    { id: 'dueOn', accessorFn: (row) => row.dueOn ?? '', header: m.column_next_due(), cell: ({ row }) => (row.original.dueOn ? formatDueDate(row.original.dueOn) : '—') },
    { id: 'gross', accessorKey: 'gross', header: m.service_with_tax(), cell: ({ row }) => <bdi className="tabular-nums">{money(row.original.gross)}</bdi> },
    { id: 'status', accessorKey: 'status', header: m.column_status(), cell: ({ row }) => <BillStatusBadge status={row.original.status} /> },
  ]

  const confirm =
    change &&
    ('remove' in change
      ? { title: m.service_delete(), text: m.service_delete_hint(), destructive: true }
      : {
          active: { title: m.service_resume(), text: m.service_resume_hint(), destructive: false },
          paused: { title: m.service_pause(), text: m.service_pause_hint(), destructive: false },
          ended: { title: m.service_end(), text: m.service_end_hint(), destructive: true },
        }[change.status])

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 flex-col gap-1">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <h1 className="font-semibold text-2xl tracking-tight">{service.name}</h1>
              <ServiceStatusBadge status={service.status} />
            </div>
            <p className="text-muted-foreground text-sm">{service.client.name}</p>
          </div>
          <div className="flex flex-wrap gap-2">
            {service.projectPid && (
              <Button variant="outline" render={<Link to={`/projects/${service.projectPid}`} />}>
                <Icon icon={Folder01Icon} />
                {m.service_open_project()}
              </Button>
            )}
            {!ended && (
              <Button variant="outline" onClick={() => setEditing(true)}>
                <Icon icon={Edit02Icon} />
                {m.service_edit()}
              </Button>
            )}
            {service.status === 'active' && (
              <Button variant="outline" onClick={() => setChange({ status: 'paused' })}>
                <Icon icon={PauseIcon} />
                {m.service_pause()}
              </Button>
            )}
            {service.status === 'paused' && (
              <Button variant="outline" onClick={() => setChange({ status: 'active' })}>
                <Icon icon={PlayIcon} />
                {m.service_resume()}
              </Button>
            )}
            {(!ended || removable) && (
              <RowMenu name={service.name}>
                {!ended && (
                  <MenuItem onClick={() => setChange({ status: 'ended' })}>
                    <Icon icon={StopCircleIcon} />
                    {m.service_end()}
                  </MenuItem>
                )}
                {removable && (
                  <MenuItem variant="destructive" onClick={() => setChange({ remove: true })}>
                    <Icon icon={Delete02Icon} />
                    {m.service_delete()}
                  </MenuItem>
                )}
              </RowMenu>
            )}
          </div>
        </div>
      </div>

      <Card className="overflow-hidden">
        <dl className="grid grid-cols-2 gap-px bg-border xl:grid-cols-4">
          {stats.map((stat) => (
            <div key={stat.label} className="flex min-w-0 flex-col gap-1 bg-card p-4 sm:p-5">
              <dt className="text-muted-foreground text-sm">{stat.label}</dt>
              <dd className="break-words font-semibold text-lg tabular-nums sm:text-2xl">
                <bdi>{stat.value}</bdi>
              </dd>
              {stat.note && <dd className="text-muted-foreground text-xs">{stat.note}</dd>}
            </div>
          ))}
        </dl>
      </Card>

      <section className="flex flex-col gap-3">
        <div className="flex flex-col gap-1">
          <h2 className="font-semibold text-base">{m.service_bills()}</h2>
          <p className="text-muted-foreground text-sm">{m.service_bills_hint()}</p>
        </div>
        <DataTable
          label={m.service_bills()}
          columns={columns}
          rows={service.bills}
          rowId={(row) => row.pid}
          onOpen={service.projectPid ? () => void navigate(`/projects/${service.projectPid}`) : undefined}
          empty={<EmptyState icon={Folder01Icon} title={m.service_no_bills()} description={m.service_no_bills_hint()} />}
          renderCard={(bill) => (
            <div className="flex items-center justify-between gap-3">
              <div className="flex min-w-0 flex-col">
                <span className="font-medium">{month(bill.period)}</span>
                <span className="text-muted-foreground text-xs">{bill.dueOn && formatDueDate(bill.dueOn)}</span>
              </div>
              <div className="flex flex-col items-end gap-1">
                <bdi className="tabular-nums">{money(bill.gross)}</bdi>
                <BillStatusBadge status={bill.status} />
              </div>
            </div>
          )}
        />
      </section>

      {editing && <EditServiceDialog service={service} onClose={() => setEditing(false)} onSaved={reload} />}
      {confirm && change && (
        <FormDialog
          title={confirm.title}
          description={confirm.text}
          submitLabel={confirm.title}
          destructive={confirm.destructive}
          done={'remove' in change ? m.service_deleted() : m.service_status_saved()}
          onClose={() => setChange(undefined)}
          onSubmit={async () => {
            if ('remove' in change) {
              await servicesApi.deleteService(service.pid)
              void navigate('/services')
            } else {
              await servicesApi.setServiceStatus(service.pid, change.status)
              reload()
            }
          }}
        />
      )}
    </>
  )
}
