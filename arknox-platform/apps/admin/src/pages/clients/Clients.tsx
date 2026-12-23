import {
  Add01Icon,
  Building06Icon,
  Cancel01Icon,
  Copy01Icon,
  Edit02Icon,
  PlayIcon,
  Search01Icon,
  UnavailableIcon,
  ViewIcon,
} from '@hugeicons/core-free-icons'
import type { ColumnDef, SortingState } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { PageHeader } from '../../components/PageHeader'
import { PersonAvatar } from '../../components/PersonAvatar'
import { RowMenu } from '../../components/RowMenu'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState, LoadFailure } from '../../components/states'
import { copyText } from '../../copyText'
import { api, attentionFilters, type ClientSummary } from '../../data'
import { formatCountry, formatMoney, formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { useLastPage, useParamsUpdate } from '../../useParamsUpdate'
import { suspendAction, unsuspendAction } from '../organizationActions'
import { ClientDialog } from './ClientDialog'

const pageSize = 10

function NameCell({ client }: { client: ClientSummary }) {
  return (
    <div className="flex min-w-0 items-center gap-3">
      <PersonAvatar name={client.legalName} className="rounded-lg" />
      <div className="flex min-w-0 flex-col">
        <span className="flex min-w-0 items-center gap-2">
          <Link to={`/clients/${client.pid}`} className="truncate font-semibold hover:underline">
            <bdi>{client.legalName}</bdi>
          </Link>
          {client.status === 'suspended' && (
            <Badge size="sm" variant="error">
              {m.status_suspended()}
            </Badge>
          )}
        </span>
        {client.match && (
          <span className="truncate text-muted-foreground text-xs">
            {client.match.kind === 'email' ? m.match_email() : m.match_prefix()} <bdi dir="ltr">{client.match.value}</bdi>
          </span>
        )}
      </div>
    </div>
  )
}

function Owed({ client }: { client: ClientSummary }) {
  if (!client.owed.length) return <span className="text-muted-foreground">—</span>
  return (
    <span className="flex flex-col">
      {client.owed.map((money) => (
        <bdi key={money.currency} className="tabular-nums">
          {formatMoney(money.amount, money.currency)}
        </bdi>
      ))}
    </span>
  )
}

export function Clients() {
  usePageTitle(m.nav_clients())
  const staff = useStaff()
  const navigate = useNavigate()
  const billing = can(staff.role, 'billing')
  const { params, update, page } = useParamsUpdate()
  const [action, setAction] = useState<Action>()
  const [editing, setEditing] = useState<ClientSummary | 'new'>()

  const search = params.get('q') ?? ''
  const account = (['yes', 'no'] as const).find((value) => value === params.get('account'))
  const status = (['active', 'suspended'] as const).find((value) => value === params.get('status'))
  const attention = attentionFilters.find((value) => value === params.get('attention'))
  const sort = params.get('sort') === 'name' ? ('name' as const) : ('createdAt' as const)
  const descending = params.get('dir') !== 'asc'
  const query = { search, account, status, attention, sort, descending, page, pageSize }
  const { data, error, loading, reload } = useLoad(() => api.salesClients(query), JSON.stringify(query))

  useLastPage({ page, pageSize, total: loading ? undefined : data?.total }, (last) => update({ page: String(last) }))

  const filtered = !!(search || account || status || attention)
  const clear = () => update({ q: undefined, account: undefined, status: undefined, attention: undefined })
  const sorting: SortingState = [{ id: sort, desc: descending }]

  async function organizationAction(pid: string, make: typeof suspendAction) {
    try {
      setAction(make(await api.organization(pid)))
    } catch (failed) {
      toastManager.add({ type: 'error', title: errorText[errorCode(failed)]() })
    }
  }

  const menu = (client: ClientSummary) => (
    <RowMenu name={client.legalName}>
      <MenuItem onClick={() => void navigate(`/clients/${client.pid}`)}>
        <Icon icon={ViewIcon} />
        {m.open_details()}
      </MenuItem>
      {billing && (
        <MenuItem onClick={() => setEditing(client)}>
          <Icon icon={Edit02Icon} />
          {m.client_edit()}
        </MenuItem>
      )}
      <MenuItem onClick={() => void copyText(client.email)}>
        <Icon icon={Copy01Icon} />
        {m.client_copy_email()}
      </MenuItem>
      {client.account && can(staff.role, 'suspend') && (
        <>
          <MenuSeparator />
          {client.status === 'active' ? (
            <MenuItem variant="destructive" onClick={() => void organizationAction(client.pid, suspendAction)}>
              <Icon icon={UnavailableIcon} />
              {m.suspend_menu()}
            </MenuItem>
          ) : (
            <MenuItem onClick={() => void organizationAction(client.pid, unsuspendAction)}>
              <Icon icon={PlayIcon} />
              {m.unsuspend_menu()}
            </MenuItem>
          )}
        </>
      )}
    </RowMenu>
  )

  const accountText = (client: ClientSummary) => (client.account ? m.client_account_yes() : m.client_account_no())

  const columns: ColumnDef<ClientSummary>[] = [
    { id: 'name', accessorKey: 'legalName', header: m.column_client(), cell: ({ row }) => <NameCell client={row.original} /> },
    {
      id: 'email',
      header: m.email(),
      enableSorting: false,
      cell: ({ row }) => (
        <bdi dir="ltr" className="text-muted-foreground">
          {row.original.email}
        </bdi>
      ),
    },
    { id: 'country', header: m.country(), enableSorting: false, cell: ({ row }) => row.original.country && formatCountry(row.original.country) },
    { id: 'account', header: m.client_column_account(), enableSorting: false, cell: ({ row }) => accountText(row.original) },
    ...(billing
      ? ([
          { id: 'projects', header: m.nav_projects(), enableSorting: false, cell: ({ row }) => <span className="tabular-nums">{formatNumber(row.original.projects)}</span> },
          { id: 'owed', header: m.client_column_owed(), enableSorting: false, cell: ({ row }) => <Owed client={row.original} /> },
        ] satisfies ColumnDef<ClientSummary>[])
      : []),
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  const addButton = billing && (
    <Button onClick={() => setEditing('new')}>
      <Icon icon={Add01Icon} />
      {m.client_add_title()}
    </Button>
  )

  return (
    <>
      <PageHeader title={m.nav_clients()} description={data && m.clients_description({ count: data.totalUnfiltered })}>
        {addButton}
      </PageHeader>
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="max-w-full overflow-x-auto">
            <Tabs value={account ?? 'all'} onValueChange={(value) => update({ account: value === 'all' ? undefined : (value as string) })}>
              <TabsList>
                <TabsTab value="all">{m.filter_all()}</TabsTab>
                <TabsTab value="yes">{m.client_has_account()}</TabsTab>
                <TabsTab value="no">{m.client_no_account()}</TabsTab>
              </TabsList>
            </Tabs>
          </div>
          <SearchInput className="w-full sm:max-w-xs" placeholder={m.clients_search()} value={search} onChange={(value) => update({ q: value })} />
        </div>
        {(attention || status) && (
          <div className="flex flex-wrap items-center gap-2">
            {attention && (
              <Badge size="lg" variant="warning" render={<button type="button" onClick={() => update({ attention: undefined })} />}>
                {attention === 'unverified' ? m.attention_unverified() : m.attention_failed()}
                <Icon icon={Cancel01Icon} />
                <span className="sr-only">{m.remove_filter()}</span>
              </Badge>
            )}
            {status && (
              <Badge size="lg" variant="warning" render={<button type="button" onClick={() => update({ status: undefined })} />}>
                {status === 'suspended' ? m.status_suspended() : m.status_active()}
                <Icon icon={Cancel01Icon} />
                <span className="sr-only">{m.remove_filter()}</span>
              </Badge>
            )}
          </div>
        )}
        <DataTable
          label={m.nav_clients()}
          columns={columns}
          rows={loading && !data ? undefined : data?.items}
          rowId={(row) => row.pid}
          onOpen={(row) => void navigate(`/clients/${row.pid}`)}
          sorting={sorting}
          onSortingChange={([next]) => next && update({ sort: next.id === 'name' ? 'name' : undefined, dir: next.desc ? undefined : 'asc' })}
          paging={{ page, pageSize, total: data?.total ?? 0, onPageChange: (next) => update({ page: String(next) }) }}
          failure={error && <LoadFailure error={error} onRetry={reload} />}
          empty={
            filtered ? (
              <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
                <Button variant="outline" onClick={clear}>
                  {m.clear_filters()}
                </Button>
              </EmptyState>
            ) : (
              <EmptyState icon={Building06Icon} title={m.clients_empty()} description={m.clients_empty_hint()}>
                {addButton}
              </EmptyState>
            )
          }
          renderCard={(client) => (
            <div className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-2">
                <NameCell client={client} />
                <bdi dir="ltr" className="truncate text-muted-foreground text-sm rtl:text-end">
                  {client.email}
                </bdi>
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
                  {client.country && <span>{formatCountry(client.country)}</span>}
                  <span>{client.account ? m.client_has_account() : m.client_no_account()}</span>
                  {billing && !!client.owed.length && (
                    <span className="flex items-center gap-1">
                      {m.client_column_owed()}: <Owed client={client} />
                    </span>
                  )}
                </div>
              </div>
              {menu(client)}
            </div>
          )}
        />
      </div>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
      {editing && (
        <ClientDialog
          client={editing === 'new' ? undefined : editing}
          onClose={() => setEditing(undefined)}
          onSaved={(pid) => (editing === 'new' ? void navigate(`/clients/${pid}`) : reload())}
        />
      )}
    </>
  )
}
