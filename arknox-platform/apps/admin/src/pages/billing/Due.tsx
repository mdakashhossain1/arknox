import { CheckmarkCircle02Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link } from 'react-router'
import { DataTable } from '../../components/DataTable'
import { FilterSelect } from '../../components/FilterSelect'
import { EmptyState } from '../../components/states'
import { InstalmentBadge } from '../../components/status'
import type { DueItem } from '../../data'
import { billTitle, formatDueDate, formatMoney, projectName } from '../../format'
import { m } from '../../paraglide/messages'

export function Due({ items }: { items: DueItem[] }) {
  const [filter, setFilter] = useState('all')
  const rows = items.filter((item) => filter === 'all' || item.overdue === (filter === 'overdue'))

  const project = (item: DueItem) => (
    <div className="flex min-w-0 flex-col">
      <Link to={`/projects/${item.projectPid}`} className="truncate font-semibold hover:underline">
        {projectName({ name: item.project, storeOrder: item.storeOrder })}
      </Link>
      <span className="truncate text-muted-foreground text-xs">{item.client}</span>
    </div>
  )
  const amount = (item: DueItem) => <bdi className="whitespace-nowrap font-semibold tabular-nums">{formatMoney(item.remaining, item.currency)}</bdi>
  const state = (item: DueItem) => <InstalmentBadge state={item.overdue ? 'overdue' : 'due'} />
  // Reminders wait for email.
  const columns: ColumnDef<DueItem>[] = [
    { id: 'project', accessorKey: 'project', header: m.column_project(), cell: ({ row }) => project(row.original) },
    { id: 'title', header: m.column_instalment(), enableSorting: false, cell: ({ row }) => billTitle(row.original.title, row.original.period) },
    { id: 'due', accessorKey: 'due', header: m.column_due(), cell: ({ row }) => formatDueDate(row.original.due) },
    { id: 'state', header: m.column_status(), enableSorting: false, cell: ({ row }) => state(row.original) },
    { id: 'remaining', accessorKey: 'remaining', header: m.column_amount(), cell: ({ row }) => amount(row.original) },
  ]

  return (
    <div className="flex flex-col gap-3">
      <FilterSelect
        className="w-auto min-w-44 self-start max-sm:w-full"
        label={m.column_status()}
        value={filter}
        onChange={setFilter}
        items={[
          { value: 'all', label: m.filter_all() },
          { value: 'overdue', label: m.instalment_overdue() },
          { value: 'upcoming', label: m.billing_upcoming() },
        ]}
      />
      <DataTable
        label={m.billing_due()}
        columns={columns}
        rows={rows}
        rowId={(row) => row.instalmentPid}
        empty={<EmptyState icon={CheckmarkCircle02Icon} title={m.billing_due_empty()} description={m.billing_due_empty_hint()} />}
        renderCard={(item) => (
          <div className="flex flex-col gap-2">
            <div className="flex items-start justify-between gap-3">
              {project(item)}
              {amount(item)}
            </div>
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
              {state(item)}
              <span>{billTitle(item.title, item.period)}</span>
              <span>{formatDueDate(item.due)}</span>
            </div>
          </div>
        )}
      />
    </div>
  )
}
