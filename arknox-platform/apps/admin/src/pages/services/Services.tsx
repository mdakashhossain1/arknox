import { Add01Icon, RepeatIcon, Search01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { Button } from '@/components/ui/button'
import { DataTable } from '../../components/DataTable'
import { FilterSelect } from '../../components/FilterSelect'
import { Icon } from '../../components/Icon'
import { PageHeader } from '../../components/PageHeader'
import { EmptyState, LoadFailure } from '../../components/states'
import { serviceStatuses, servicesApi, type Service } from '../../data/services'
import { formatDueDate, formatMoney, formatNumber } from '../../format'
import { serviceStatusLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { NewServiceDialog } from './ServiceDialog'
import { ServiceStatusBadge } from './ServiceParts'

export function Services() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <List /> : <NotFound />
}

function Money({ amount, currency }: { amount: number; currency: string }) {
  return <bdi className="tabular-nums">{formatMoney(amount, currency)}</bdi>
}

function List() {
  usePageTitle(m.nav_services())
  const navigate = useNavigate()
  const [params, setParams] = useSearchParams()
  const [creating, setCreating] = useState(false)
  const status = serviceStatuses.find((value) => value === params.get('status'))
  const { data, error, reload } = useLoad(() => servicesApi.services(status), `services:${status ?? 'all'}`)

  const choose = (value: string) =>
    setParams(
      (current) => {
        const query = new URLSearchParams(current)
        if (value === 'all') query.delete('status')
        else query.set('status', value)
        return query
      },
      { replace: true },
    )

  const next = (service: Service) => (service.nextBillOn ? formatDueDate(service.nextBillOn) : '—')
  const columns: ColumnDef<Service>[] = [
    {
      id: 'name',
      accessorKey: 'name',
      header: m.service_name(),
      cell: ({ row }) => (
        <Link to={`/services/${row.original.pid}`} className="truncate font-semibold hover:underline">
          {row.original.name}
        </Link>
      ),
    },
    { id: 'client', accessorFn: (row) => row.client.name, header: m.column_client(), cell: ({ row }) => <span className="text-muted-foreground">{row.original.client.name}</span> },
    { id: 'monthly', accessorKey: 'monthlyAmount', header: m.service_monthly(), cell: ({ row }) => <Money amount={row.original.monthlyAmount} currency={row.original.currency} /> },
    { id: 'day', accessorKey: 'billingDay', header: m.service_day(), cell: ({ row }) => <span className="tabular-nums">{formatNumber(row.original.billingDay)}</span> },
    { id: 'next', accessorFn: (row) => row.nextBillOn ?? '', header: m.service_next_bill(), cell: ({ row }) => next(row.original) },
    { id: 'owed', accessorKey: 'owed', header: m.service_owed(), cell: ({ row }) => <Money amount={row.original.owed} currency={row.original.currency} /> },
    { id: 'status', accessorKey: 'status', header: m.column_status(), cell: ({ row }) => <ServiceStatusBadge status={row.original.status} /> },
  ]

  const newButton = (
    <Button onClick={() => setCreating(true)}>
      <Icon icon={Add01Icon} />
      {m.service_new()}
    </Button>
  )

  return (
    <>
      <PageHeader title={m.nav_services()} description={m.services_description()}>
        {newButton}
      </PageHeader>
      <div className="flex flex-col gap-3">
        <FilterSelect
          className="w-fit"
          label={m.column_status()}
          value={status ?? 'all'}
          items={[{ value: 'all', label: m.filter_all() }, ...serviceStatuses.map((value) => ({ value, label: serviceStatusLabel[value]() }))]}
          onChange={choose}
        />
        <DataTable
          label={m.nav_services()}
          columns={columns}
          rows={data}
          rowId={(row) => row.pid}
          onOpen={(row) => void navigate(`/services/${row.pid}`)}
          failure={error && <LoadFailure error={error} onRetry={reload} />}
          empty={
            status ? (
              <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
                <Button variant="outline" onClick={() => choose('all')}>
                  {m.clear_filters()}
                </Button>
              </EmptyState>
            ) : (
              <EmptyState icon={RepeatIcon} title={m.services_empty()} description={m.services_empty_hint()}>
                {newButton}
              </EmptyState>
            )
          }
          renderCard={(service) => (
            <div className="flex flex-col gap-3">
              <div className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 flex-col">
                  <Link to={`/services/${service.pid}`} className="truncate font-semibold hover:underline">
                    {service.name}
                  </Link>
                  <span className="truncate text-muted-foreground text-xs">{service.client.name}</span>
                </div>
                <ServiceStatusBadge status={service.status} />
              </div>
              <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
                {[
                  { label: m.service_monthly(), value: <Money amount={service.monthlyAmount} currency={service.currency} /> },
                  { label: m.service_next_bill(), value: next(service) },
                  { label: m.service_owed(), value: <Money amount={service.owed} currency={service.currency} /> },
                ].map(({ label, value }) => (
                  <div key={label} className="flex flex-col gap-0.5">
                    <dt className="text-muted-foreground text-xs">{label}</dt>
                    <dd>{value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          )}
        />
      </div>
      {creating && <NewServiceDialog onClose={() => setCreating(false)} />}
    </>
  )
}
