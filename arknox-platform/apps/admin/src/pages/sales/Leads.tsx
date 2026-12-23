import { Add01Icon, Invoice01Icon, Search01Icon, UnavailableIcon, UserAdd01Icon, ViewIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { DataTable } from '../../components/DataTable'
import { FilterSelect } from '../../components/FilterSelect'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState, LoadFailure } from '../../components/states'
import { LeadStatusBadge } from '../../components/status'
import { api, leadSources, leadViews, type LeadSummary } from '../../data'
import { formatNumber, formatRelative } from '../../format'
import { leadSourceLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { useLastPage, useParamsUpdate } from '../../useParamsUpdate'
import { LeadDialog } from './LeadDialog'
import { lostAction } from './leadActions'
import { Money, SalesHeader, SalesOnly } from './shared'

const pageSize = 10
const viewLabel = { open: m.lead_view_open, won: m.lead_status_won, lost: m.lead_status_lost }

export function Leads() {
  usePageTitle(m.nav_sales())
  return (
    <SalesOnly>
      <List />
    </SalesOnly>
  )
}

function List() {
  const navigate = useNavigate()
  const { params, update, page } = useParamsUpdate()
  const [adding, setAdding] = useState(false)
  const [action, setAction] = useState<Action>()

  const view = leadViews.find((value) => value === params.get('view')) ?? 'open'
  const source = leadSources.find((value) => value === params.get('source'))
  const search = params.get('q') ?? ''
  const query = { view, source, search, page, pageSize }
  const { data, error, loading, reload } = useLoad(() => api.leads(query), JSON.stringify(query))
  useLastPage({ page, pageSize, total: loading ? undefined : data?.total }, (last) => update({ page: String(last) }))
  const filtered = !!(search || source)
  const clear = () => update({ q: undefined, source: undefined })

  const menu = (lead: LeadSummary) => (
    <RowMenu name={lead.title}>
      <MenuItem onClick={() => void navigate(`/sales/leads/${lead.pid}`)}>
        <Icon icon={ViewIcon} />
        {m.open_details()}
      </MenuItem>
      <MenuItem onClick={() => void navigate(`/sales/quotations/new?lead=${lead.pid}`)}>
        <Icon icon={Invoice01Icon} />
        {m.quote_new()}
      </MenuItem>
      {lead.status !== 'lost' && lead.status !== 'won' && (
        <>
          <MenuSeparator />
          <MenuItem variant="destructive" onClick={() => setAction(lostAction(lead))}>
            <Icon icon={UnavailableIcon} />
            {m.lead_mark_lost()}
          </MenuItem>
        </>
      )}
    </RowMenu>
  )

  const title = (lead: LeadSummary) => (
    <Link to={`/sales/leads/${lead.pid}`} className="truncate font-semibold hover:underline">
      <bdi>{lead.title}</bdi>
    </Link>
  )
  const value = (lead: LeadSummary) => (lead.value ? <Money amount={lead.value} currency={lead.currency} /> : '—')

  const columns: ColumnDef<LeadSummary>[] = [
    { id: 'title', header: m.lead_column_lead(), enableSorting: false, cell: ({ row }) => title(row.original) },
    { id: 'contact', header: m.lead_column_contact(), enableSorting: false, cell: ({ row }) => <bdi>{row.original.contact}</bdi> },
    { id: 'source', header: m.lead_source(), enableSorting: false, cell: ({ row }) => leadSourceLabel[row.original.source]() },
    { id: 'status', header: m.column_status(), enableSorting: false, cell: ({ row }) => <LeadStatusBadge status={row.original.status} /> },
    { id: 'value', header: m.lead_value(), enableSorting: false, cell: ({ row }) => value(row.original) },
    { id: 'updated', header: m.lead_column_updated(), enableSorting: false, cell: ({ row }) => formatRelative(row.original.updatedAt) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  const addButton = (
    <Button onClick={() => setAdding(true)}>
      <Icon icon={Add01Icon} />
      {m.lead_add()}
    </Button>
  )

  return (
    <>
      <SalesHeader tab="leads">{addButton}</SalesHeader>
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="max-w-full overflow-x-auto">
            <Tabs value={view} onValueChange={(next) => update({ view: next === 'open' ? undefined : (next as string) })}>
              <TabsList>
                {leadViews.map((item) => (
                  <TabsTab key={item} value={item}>
                    {viewLabel[item]()}
                    {data && (
                      <Badge size="sm" variant="secondary">
                        {formatNumber(data.counts[item])}
                      </Badge>
                    )}
                  </TabsTab>
                ))}
              </TabsList>
            </Tabs>
          </div>
          <div className="flex flex-wrap items-center gap-2 max-sm:w-full">
            <FilterSelect
              className="w-auto min-w-40 max-sm:w-full"
              label={m.lead_source()}
              value={source ?? 'all'}
              onChange={(next) => update({ source: next === 'all' ? undefined : next })}
              items={[{ value: 'all', label: m.filter_all() }, ...leadSources.map((item) => ({ value: item, label: leadSourceLabel[item]() }))]}
            />
            <SearchInput className="w-full sm:w-64" placeholder={m.lead_search()} value={search} onChange={(next) => update({ q: next })} />
          </div>
        </div>
        <DataTable
          label={m.sales_tab_leads()}
          columns={columns}
          rows={loading && !data ? undefined : data?.items}
          rowId={(row) => row.pid}
          onOpen={(row) => void navigate(`/sales/leads/${row.pid}`)}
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
              <EmptyState icon={UserAdd01Icon} title={data?.totalUnfiltered ? m.lead_empty_view() : m.lead_empty()} description={m.lead_empty_hint()}>
                {addButton}
              </EmptyState>
            )
          }
          renderCard={(lead) => (
            <div className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-2 text-sm">
                <div className="flex min-w-0 flex-col">
                  {title(lead)}
                  <bdi className="truncate text-muted-foreground text-xs">{lead.contact}</bdi>
                </div>
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                  <LeadStatusBadge status={lead.status} />
                  <span className="font-semibold">{value(lead)}</span>
                </div>
              </div>
              {menu(lead)}
            </div>
          )}
        />
      </div>
      {adding && <LeadDialog onClose={() => setAdding(false)} onSaved={(pid) => void navigate(`/sales/leads/${pid}`)} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </>
  )
}
