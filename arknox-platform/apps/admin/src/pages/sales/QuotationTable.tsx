import { Add01Icon, Copy01Icon, Download01Icon, Edit02Icon, Invoice01Icon, Link01Icon, Search01Icon, ViewIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { Link, useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem } from '@/components/ui/menu'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState, LoadFailure } from '../../components/states'
import { QuotationStatusBadge } from '../../components/status'
import { api, quotationViews, type QuotationSummary, type QuotationView } from '../../data'
import { versionPdfUrl } from '../../data/salesApi'
import { daysUntil } from '../../data/salesMath'
import { formatDueDate, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { useLoad } from '../../useLoad'
import { useLastPage, useParamsUpdate } from '../../useParamsUpdate'
import { downloadPdf, Money, QuoteNumber, useQuotationActions } from './shared'

const pageSize = 10
const viewLabel = { draft: m.quote_view_draft, sent: m.quote_view_sent, accepted: m.quote_view_accepted, closed: m.quote_view_closed }
const emptyTitle: Record<QuotationView, () => string> = {
  draft: m.quote_empty_draft,
  sent: m.quote_empty_sent,
  accepted: m.quote_empty_accepted,
  closed: m.quote_empty_closed,
}

export const quotationPath = (quote: { pid: string; status: string }) =>
  quote.status === 'draft' ? `/sales/quotations/${quote.pid}/edit` : `/sales/quotations/${quote.pid}`

function Validity({ quote }: { quote: QuotationSummary }) {
  if (quote.status === 'draft' || quote.status === 'accepted') return <span className="text-muted-foreground">—</span>
  const left = daysUntil(quote.validUntil)
  const soon = (quote.status === 'sent' || quote.status === 'viewed') && left >= 0 && left <= 3
  return (
    <span className="flex flex-wrap items-center gap-2">
      <span className="whitespace-nowrap">{formatDueDate(quote.validUntil)}</span>
      {soon && (
        <Badge size="sm" variant="warning">
          {m.quote_expires_in({ when: new Intl.RelativeTimeFormat(getLocale(), { numeric: 'auto' }).format(left, 'day') })}
        </Badge>
      )}
    </span>
  )
}

export function QuotationTable({ clientPid }: { clientPid?: string }) {
  const navigate = useNavigate()
  const { params, update, page } = useParamsUpdate()
  const view = quotationViews.find((value) => value === params.get('view')) ?? 'sent'
  const search = clientPid ? '' : (params.get('q') ?? '')
  const query = { view, search, clientPid, page, pageSize }
  const { data, error, loading, reload } = useLoad(() => api.quotations(query), JSON.stringify(query))
  const actions = useQuotationActions(reload)
  useLastPage({ page, pageSize, total: loading ? undefined : data?.total }, (last) => update({ page: String(last) }))

  const menu = (quote: QuotationSummary) => (
    <RowMenu name={quote.number ?? quote.title}>
      <MenuItem onClick={() => void navigate(quotationPath(quote))}>
        <Icon icon={quote.status === 'draft' ? Edit02Icon : ViewIcon} />
        {quote.status === 'draft' ? m.edit() : m.open_details()}
      </MenuItem>
      {quote.number && (
        // The issued version the row shows; a first draft has no PDF of its own.
        <MenuItem onClick={() => downloadPdf(versionPdfUrl(quote.pid, quote.version))}>
          <Icon icon={Download01Icon} />
          {m.download()}
        </MenuItem>
      )}
      {quote.status === 'draft' && (
        <MenuItem onClick={() => actions.issueAndCopy(quote.pid)}>
          <Icon icon={Link01Icon} />
          {m.quote_issue_copy()}
        </MenuItem>
      )}
      {(quote.status === 'sent' || quote.status === 'viewed') && (
        <MenuItem onClick={() => void actions.copyLink(quote)}>
          <Icon icon={Link01Icon} />
          {m.quote_copy_link()}
        </MenuItem>
      )}
      <MenuItem onClick={() => void actions.duplicate(quote.pid)}>
        <Icon icon={Copy01Icon} />
        {m.quote_duplicate()}
      </MenuItem>
    </RowMenu>
  )

  const title = (quote: QuotationSummary) => (
    <Link to={quotationPath(quote)} className="truncate font-semibold hover:underline">
      <bdi>{quote.title}</bdi>
    </Link>
  )

  const columns: ColumnDef<QuotationSummary>[] = [
    {
      id: 'number',
      header: m.quote_column_number(),
      enableSorting: false,
      cell: ({ row }) => <QuoteNumber number={row.original.number} version={row.original.version} />,
    },
    ...(clientPid
      ? []
      : ([{ id: 'client', header: m.column_client(), enableSorting: false, cell: ({ row }) => <bdi>{row.original.client}</bdi> }] satisfies ColumnDef<QuotationSummary>[])),
    { id: 'title', header: m.quote_column_title(), enableSorting: false, cell: ({ row }) => title(row.original) },
    { id: 'total', header: m.money_total(), enableSorting: false, cell: ({ row }) => <Money amount={row.original.total} currency={row.original.currency} /> },
    { id: 'status', header: m.column_status(), enableSorting: false, cell: ({ row }) => <QuotationStatusBadge status={row.original.status} /> },
    { id: 'valid', header: m.quote_valid_until(), enableSorting: false, cell: ({ row }) => <Validity quote={row.original} /> },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  const newButton = (
    <Button render={<Link to={clientPid ? `/sales/quotations/new?client=${clientPid}` : '/sales/quotations/new'} />}>
      <Icon icon={Add01Icon} />
      {m.quote_new()}
    </Button>
  )

  return (
    <div className="flex flex-col gap-3">
      {!clientPid && (
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="max-w-full overflow-x-auto">
            <Tabs value={view} onValueChange={(value) => update({ view: value === 'sent' ? undefined : (value as string) })}>
              <TabsList>
                {quotationViews.map((value) => (
                  <TabsTab key={value} value={value}>
                    {viewLabel[value]()}
                    {data && (
                      <Badge size="sm" variant="secondary">
                        {formatNumber(data.counts[value])}
                      </Badge>
                    )}
                  </TabsTab>
                ))}
              </TabsList>
            </Tabs>
          </div>
          <SearchInput className="w-full sm:max-w-xs" placeholder={m.quote_search()} value={search} onChange={(value) => update({ q: value })} />
        </div>
      )}
      <DataTable
        label={m.sales_tab_quotations()}
        columns={columns}
        rows={loading && !data ? undefined : data?.items}
        rowId={(row) => row.pid}
        onOpen={(row) => void navigate(quotationPath(row))}
        paging={{ page, pageSize, total: data?.total ?? 0, onPageChange: (next) => update({ page: String(next) }) }}
        failure={error && <LoadFailure error={error} onRetry={reload} />}
        empty={
          search ? (
            <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
              <Button variant="outline" onClick={() => update({ q: undefined })}>
                {m.clear_search()}
              </Button>
            </EmptyState>
          ) : (
            <EmptyState icon={Invoice01Icon} title={clientPid ? m.quote_empty_client() : emptyTitle[view]()} description={m.quote_empty_hint()}>
              {newButton}
            </EmptyState>
          )
        }
        renderCard={(quote) => (
          <div className="flex items-start gap-3">
            <div className="flex min-w-0 flex-1 flex-col gap-2 text-sm">
              <div className="flex min-w-0 flex-col">
                {title(quote)}
                <span className="truncate text-muted-foreground text-xs">
                  <QuoteNumber number={quote.number} version={quote.version} />
                  {!clientPid && (
                    <>
                      {' · '}
                      <bdi>{quote.client}</bdi>
                    </>
                  )}
                </span>
              </div>
              <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                <span className="font-semibold">
                  <Money amount={quote.total} currency={quote.currency} />
                </span>
                <QuotationStatusBadge status={quote.status} />
              </div>
            </div>
            {menu(quote)}
          </div>
        )}
      />
      {actions.dialog}
    </div>
  )
}
