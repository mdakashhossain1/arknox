import { Add01Icon, CloudServerIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { PageHeader } from '../../components/PageHeader'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState, LoadFailure } from '../../components/states'
import { BillingBadge, ConnectionBadge } from '../../components/status'
import { api } from '../../data'
import type { SiteSummary } from '../../data/hosting'
import { formatDueDate, formatMoney, formatNumber, formatRelative, formatList } from '../../format'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { SiteDialog } from './SiteDialog'

export function Hosting() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <List canEdit={can(staff.role, 'manage_settings')} /> : <NotFound />
}

const host = (site: SiteSummary) => new URL(site.url).host

function Name({ site }: { site: SiteSummary }) {
  return (
    <span className="flex min-w-0 flex-col">
      <Link to={`/hosting/${site.pid}`} className="truncate font-medium hover:underline">
        <bdi dir="ltr">{host(site)}</bdi>
      </Link>
      <span className="truncate text-muted-foreground text-xs">{site.client}</span>
    </span>
  )
}

function Payment({ site }: { site: SiteSummary }) {
  if (!site.syncedAt) return '—'
  return (
    <span className="flex flex-col items-start gap-0.5">
      <BillingBadge billing={site.billing} />
      {site.billing.state !== 'clear' && (
        <span className="text-muted-foreground text-xs">{m.hosting_due_by({ date: formatDueDate(site.billing.dueBy) })}</span>
      )}
    </span>
  )
}

function Unpaid({ site }: { site: SiteSummary }) {
  return (
    <span className="flex flex-wrap items-center gap-2">
      <span className="tabular-nums">{site.syncedAt ? formatMoney(site.unpaid, site.currency) : '—'}</span>
      {site.partPaid > 0 && (
        <Badge size="sm" variant="warning">
          {m.hosting_part_paid_short()}
        </Badge>
      )}
      {site.awaiting > 0 && (
        <Badge size="sm" variant="info">
          {m.hosting_awaiting_approval()}
        </Badge>
      )}
      {site.unconfirmed > 0 && (
        <Badge size="sm" variant="warning">
          {m.hosting_unconfirmed_short()}
        </Badge>
      )}
    </span>
  )
}

function Received({ site }: { site: SiteSummary }) {
  return (
    <span className="flex flex-wrap items-center gap-2">
      <span className="tabular-nums">{site.syncedAt ? formatMoney(site.received, site.currency) : '—'}</span>
      {site.balance.length > 0 && (
        <Badge size="sm" variant="info" className="h-auto max-w-full whitespace-normal py-0.5 text-start">
          {m.balance_of_client({ amount: formatList(site.balance.map((item) => formatMoney(item.amount, item.currency))) })}
        </Badge>
      )}
      {site.unrecorded > 0 && (
        <Badge size="sm" variant="warning">
          {m.hosting_unrecorded({ count: formatNumber(site.unrecorded) })}
        </Badge>
      )}
    </span>
  )
}

function List({ canEdit }: { canEdit: boolean }) {
  usePageTitle(m.nav_hosting())
  const navigate = useNavigate()
  const [search, setSearch] = useState('')
  const [adding, setAdding] = useState(false)
  const { data, error, reload } = useLoad(api.hostingSites, 'hosting')

  const needle = search.trim().toLocaleLowerCase()
  const rows = data?.filter((site) => `${site.client} ${site.url}`.toLocaleLowerCase().includes(needle))
  const money = (amount: number, site: SiteSummary) => <span className="tabular-nums">{site.syncedAt ? formatMoney(amount, site.currency) : '—'}</span>
  const synced = (site: SiteSummary) => (site.syncedAt ? formatRelative(site.syncedAt) : m.hosting_never_synced())

  const columns: ColumnDef<SiteSummary>[] = [
    { id: 'site', accessorFn: host, header: m.hosting_site(), cell: ({ row }) => <Name site={row.original} /> },
    { id: 'connection', accessorKey: 'connection', header: m.hosting_connection(), cell: ({ row }) => <ConnectionBadge state={row.original.connection} /> },
    { id: 'billing', accessorFn: (site) => (site.billing.state === 'clear' ? '9' : site.billing.dueBy), header: m.hosting_payment_state(), cell: ({ row }) => <Payment site={row.original} /> },
    { id: 'running', accessorKey: 'running', header: m.hosting_running(), cell: ({ row }) => money(row.original.running, row.original) },
    { id: 'unpaid', accessorKey: 'unpaid', header: m.hosting_unpaid(), cell: ({ row }) => <Unpaid site={row.original} /> },
    { id: 'received', accessorKey: 'received', header: m.hosting_received(), cell: ({ row }) => <Received site={row.original} /> },
    { id: 'syncedAt', accessorFn: (site) => site.syncedAt ?? '', header: m.hosting_last_sync(), cell: ({ row }) => synced(row.original) },
  ]

  const addButton = canEdit && (
    <Button onClick={() => setAdding(true)}>
      <Icon icon={Add01Icon} />
      {m.hosting_add_site()}
    </Button>
  )

  return (
    <>
      <PageHeader title={m.nav_hosting()} description={m.hosting_description()}>
        {addButton}
      </PageHeader>
      <div className="flex flex-col gap-3">
        <SearchInput className="w-full sm:max-w-sm" placeholder={m.hosting_search()} value={search} onChange={setSearch} />
        <DataTable
          label={m.nav_hosting()}
          columns={columns}
          rows={rows}
          rowId={(site) => site.pid}
          onOpen={(site) => void navigate(`/hosting/${site.pid}`)}
          failure={error && <LoadFailure error={error} onRetry={reload} />}
          empty={
            search ? (
              <EmptyState icon={CloudServerIcon} title={m.no_match()} />
            ) : (
              <EmptyState icon={CloudServerIcon} title={m.hosting_empty()} description={m.hosting_empty_hint()}>
                {addButton}
              </EmptyState>
            )
          }
          renderCard={(site) => (
            <div className="flex flex-col gap-2">
              <div className="flex items-start justify-between gap-3">
                <Name site={site} />
                <ConnectionBadge state={site.connection} />
              </div>
              {site.syncedAt && <Payment site={site} />}
              <dl className="grid grid-cols-3 gap-2 text-xs">
                {[
                  { label: m.hosting_running(), value: money(site.running, site) },
                  { label: m.hosting_unpaid(), value: <Unpaid site={site} /> },
                  { label: m.hosting_received(), value: <Received site={site} /> },
                ].map((item) => (
                  <div key={item.label} className="flex min-w-0 flex-col gap-0.5">
                    <dt className="text-muted-foreground">{item.label}</dt>
                    <dd className="font-medium">{item.value}</dd>
                  </div>
                ))}
              </dl>
              <span className="text-muted-foreground text-xs">
                {m.hosting_last_sync()}: {synced(site)}
              </span>
            </div>
          )}
        />
      </div>
      {adding && <SiteDialog onClose={() => setAdding(false)} onSaved={(pid) => void navigate(`/hosting/${pid}`)} />}
    </>
  )
}
