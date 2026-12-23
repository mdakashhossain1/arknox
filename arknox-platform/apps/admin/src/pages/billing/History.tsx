import { Invoice01Icon, Search01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link } from 'react-router'
import { DataTable } from '../../components/DataTable'
import { MethodName } from '../../components/MethodName'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState } from '../../components/states'
import type { HistoryItem } from '../../data'
import { formatDueDate, formatExchange, formatMoney, projectName } from '../../format'
import { m } from '../../paraglide/messages'

const pageSize = 10

export function History({ items }: { items: HistoryItem[] }) {
  const [search, setSearch] = useState('')
  const [wanted, setPage] = useState(1)
  const needle = search.trim().toLowerCase()
  const name = (item: HistoryItem) => projectName({ name: item.project, storeOrder: item.storeOrder })
  const rows = items.filter((item) =>
    [name(item), item.client, item.payment.receipt ?? '', item.payment.number].some((value) => value.toLowerCase().includes(needle)),
  )
  const page = Math.min(wanted, Math.max(1, Math.ceil(rows.length / pageSize)))

  const project = (item: HistoryItem) => (
    <div className="flex min-w-0 flex-col">
      <Link to={`/projects/${item.projectPid}`} className="truncate font-semibold hover:underline">
        {name(item)}
      </Link>
      <span className="truncate text-muted-foreground text-xs">{item.client}</span>
    </div>
  )
  const credited = (item: HistoryItem) => (
    <bdi className="whitespace-nowrap font-semibold tabular-nums">{formatMoney(item.payment.amount + item.payment.tax, item.currency)}</bdi>
  )
  const charged = ({ payment, currency }: HistoryItem) =>
    payment.charged ? (
      <span className="flex flex-col">
        <bdi className="whitespace-nowrap tabular-nums">{formatMoney(payment.charged.amount, payment.charged.currency)}</bdi>
        <span className="text-muted-foreground text-xs">{formatExchange(payment.charged.rate, payment.charged.currency, currency)}</span>
      </span>
    ) : (
      <span className="text-muted-foreground">—</span>
    )

  const columns: ColumnDef<HistoryItem>[] = [
    { id: 'date', header: m.column_date(), enableSorting: false, cell: ({ row }) => formatDueDate(row.original.payment.date) },
    { id: 'number', header: m.column_receipt(), enableSorting: false, cell: ({ row }) => <bdi dir="ltr">{row.original.payment.receipt ?? row.original.payment.number}</bdi> },
    { id: 'project', header: m.column_project(), enableSorting: false, cell: ({ row }) => project(row.original) },
    { id: 'method', header: m.payment_method(), enableSorting: false, cell: ({ row }) => <MethodName method={row.original.payment.method} /> },
    { id: 'charged', header: m.payment_charged(), enableSorting: false, cell: ({ row }) => charged(row.original) },
    { id: 'credited', header: m.payment_credited(), enableSorting: false, cell: ({ row }) => credited(row.original) },
  ]

  return (
    <div className="flex flex-col gap-3">
      <SearchInput
        className="w-full sm:max-w-sm"
        placeholder={m.billing_history_search()}
        value={search}
        onChange={(value) => {
          setSearch(value)
          setPage(1)
        }}
      />
      <DataTable
        label={m.billing_history()}
        columns={columns}
        rows={rows.slice((page - 1) * pageSize, page * pageSize)}
        rowId={(row) => row.payment.pid}
        paging={{ page, pageSize, total: rows.length, onPageChange: setPage }}
        empty={
          search ? (
            <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()} />
          ) : (
            <EmptyState icon={Invoice01Icon} title={m.payments_empty()} />
          )
        }
        renderCard={(item) => (
          <div className="flex flex-col gap-2">
            <div className="flex items-start justify-between gap-3">
              {project(item)}
              {credited(item)}
            </div>
            <span className="text-muted-foreground text-xs">
              {formatDueDate(item.payment.date)} · <bdi dir="ltr">{item.payment.receipt ?? item.payment.number}</bdi> · <MethodName method={item.payment.method} />
            </span>
            {item.payment.charged && <div className="text-sm">{charged(item)}</div>}
          </div>
        )}
      />
    </div>
  )
}
