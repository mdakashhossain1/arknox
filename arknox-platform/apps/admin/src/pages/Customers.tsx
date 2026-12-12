import { Building06Icon, Cancel01Icon, Copy01Icon, PlayIcon, Search01Icon, UnavailableIcon, ViewIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef, SortingState } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../components/ActionDialog'
import { DataTable } from '../components/DataTable'
import { FilterSelect } from '../components/FilterSelect'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { usePageTitle } from '../usePageTitle'
import { PersonAvatar } from '../components/PersonAvatar'
import { RowMenu } from '../components/RowMenu'
import { SearchInput } from '../components/SearchInput'
import { EmptyState, LoadFailure } from '../components/states'
import { OrganizationStatusBadge } from '../components/status'
import { api, attentionFilters, type OrganizationSummary, type SortKey } from '../data'
import { formatDate, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { useStaff } from '../session'
import { useLoad } from '../useLoad'
import { suspendAction, unsuspendAction } from './organizationActions'

const pageSize = 10
const sortKeys: SortKey[] = ['name', 'members', 'activeKeys', 'createdAt']

function NameCell({ organization }: { organization: OrganizationSummary }) {
  return (
    <div className="flex min-w-0 items-center gap-3">
      <PersonAvatar name={organization.name} className="rounded-lg" />
      <div className="flex min-w-0 flex-col">
        <Link to={`/customers/${organization.pid}`} className="truncate font-semibold hover:underline">
          {organization.name}
        </Link>
        {organization.match && (
          <span className="truncate text-muted-foreground text-xs">
            {organization.match.kind === 'email' ? m.match_email() : m.match_prefix()} <bdi dir="ltr">{organization.match.value}</bdi>
          </span>
        )}
      </div>
    </div>
  )
}

export function Customers() {
  usePageTitle(m.nav_customers())
  const staff = useStaff()
  const navigate = useNavigate()
  const [params, setParams] = useSearchParams()
  const [action, setAction] = useState<Action>()

  const search = params.get('q') ?? ''
  const status = (['active', 'suspended'] as const).find((value) => value === params.get('status'))
  const attention = attentionFilters.find((value) => value === params.get('attention'))
  const sort = sortKeys.find((value) => value === params.get('sort')) ?? 'createdAt'
  const descending = params.get('dir') !== 'asc'
  const page = Math.max(1, Number(params.get('page')) || 1)
  const query = { search, status, attention, sort, descending, page, pageSize }
  const { data, error, loading, reload } = useLoad(() => api.organizations(query), JSON.stringify(query))

  function update(changes: Record<string, string | undefined>) {
    setParams(
      (current) => {
        const next = new URLSearchParams(current)
        for (const [key, value] of Object.entries({ page: undefined, ...changes })) {
          if (value) next.set(key, value)
          else next.delete(key)
        }
        return next
      },
      { replace: true },
    )
  }

  const filtered = !!(search || status || attention)
  const clear = () => update({ q: undefined, status: undefined, attention: undefined })
  const sorting: SortingState = [{ id: sort, desc: descending }]

  const menu = (organization: OrganizationSummary) => (
    <RowMenu name={organization.name}>
      <MenuItem onClick={() => void navigate(`/customers/${organization.pid}`)}>
        <Icon icon={ViewIcon} />
        {m.open_details()}
      </MenuItem>
      <MenuItem
        onClick={() =>
          void navigator.clipboard.writeText(organization.owner.email).then(() => toastManager.add({ type: 'success', title: m.copied() }))
        }
      >
        <Icon icon={Copy01Icon} />
        {m.copy_owner_email()}
      </MenuItem>
      {can(staff.role, 'suspend') && (
        <>
          <MenuSeparator />
          {organization.status === 'active' ? (
            <MenuItem variant="destructive" onClick={() => setAction(suspendAction(organization))}>
              <Icon icon={UnavailableIcon} />
              {m.suspend_menu()}
            </MenuItem>
          ) : (
            <MenuItem onClick={() => setAction(unsuspendAction(organization))}>
              <Icon icon={PlayIcon} />
              {m.unsuspend_menu()}
            </MenuItem>
          )}
        </>
      )}
    </RowMenu>
  )

  const columns: ColumnDef<OrganizationSummary>[] = [
    { id: 'name', accessorKey: 'name', header: m.column_organization(), cell: ({ row }) => <NameCell organization={row.original} /> },
    {
      id: 'owner',
      header: m.column_owner(),
      enableSorting: false,
      cell: ({ row }) => (
        <bdi dir="ltr" className="text-muted-foreground">
          {row.original.owner.email}
        </bdi>
      ),
    },
    {
      id: 'members',
      accessorKey: 'members',
      header: m.column_members(),
      cell: ({ row }) => <span className="tabular-nums">{formatNumber(row.original.members)}</span>,
    },
    {
      id: 'activeKeys',
      accessorKey: 'activeKeys',
      header: m.column_keys(),
      cell: ({ row }) => <span className="tabular-nums">{formatNumber(row.original.activeKeys)}</span>,
    },
    { id: 'createdAt', accessorKey: 'createdAt', header: m.column_created(), cell: ({ row }) => formatDate(row.original.createdAt) },
    { id: 'status', header: m.column_status(), enableSorting: false, cell: ({ row }) => <OrganizationStatusBadge status={row.original.status} /> },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  return (
    <>
      <PageHeader title={m.nav_customers()} description={data && m.customers_description({ count: formatNumber(data.totalUnfiltered) })} />
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center gap-2">
          <SearchInput className="w-full sm:max-w-sm" placeholder={m.customers_search()} value={search} onChange={(value) => update({ q: value })} />
          <FilterSelect
            className="w-auto min-w-44 max-sm:w-full"
            label={m.column_status()}
            value={status ?? 'all'}
            onChange={(value) => update({ status: value === 'all' ? undefined : value })}
            items={[
              { value: 'all', label: m.filter_all() },
              { value: 'active', label: m.status_active() },
              { value: 'suspended', label: m.status_suspended() },
            ]}
          />
          {attention && (
            <Badge size="lg" variant="warning" render={<button type="button" onClick={() => update({ attention: undefined })} />}>
              {attention === 'unverified' ? m.attention_unverified() : m.attention_failed()}
              <Icon icon={Cancel01Icon} />
              <span className="sr-only">{m.remove_filter()}</span>
            </Badge>
          )}
          {filtered && (
            <Button variant="ghost" onClick={clear}>
              {m.clear_filters()}
            </Button>
          )}
        </div>
        <DataTable
          label={m.nav_customers()}
          columns={columns}
          rows={loading && !data ? undefined : data?.items}
          rowId={(row) => row.pid}
          onOpen={(row) => void navigate(`/customers/${row.pid}`)}
          sorting={sorting}
          onSortingChange={([next]) => next && update({ sort: next.id, dir: next.desc ? undefined : 'asc' })}
          paging={{ page, pageSize, total: data?.total ?? 0, onPageChange: (next) => update({ page: String(next) }) }}
          failure={error && <LoadFailure error={error} onRetry={reload} />}
          empty={
            filtered ? (
              <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
                <Button variant="outline" onClick={clear}>
                  {m.clear_search()}
                </Button>
              </EmptyState>
            ) : (
              <EmptyState icon={Building06Icon} title={m.customers_empty()} description={m.customers_empty_hint()} />
            )
          }
          renderCard={(organization) => (
            <div className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-2">
                <NameCell organization={organization} />
                <bdi dir="ltr" className="truncate text-muted-foreground text-sm rtl:text-end">
                  {organization.owner.email}
                </bdi>
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
                  <OrganizationStatusBadge status={organization.status} />
                  <span>{formatDate(organization.createdAt)}</span>
                </div>
              </div>
              {menu(organization)}
            </div>
          )}
        />
      </div>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </>
  )
}
