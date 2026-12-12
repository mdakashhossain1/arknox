import { CheckmarkCircle02Icon, Notification01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { toastManager } from '@/components/ui/toast'
import { DataTable } from '../../components/DataTable'
import { FilterSelect } from '../../components/FilterSelect'
import { Icon } from '../../components/Icon'
import { EmptyState } from '../../components/states'
import { InstalmentBadge } from '../../components/status'
import { api, type DueItem } from '../../data'
import { formatDueDate, formatMoney } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode } from '../../useLoad'

export function Due({ items }: { items: DueItem[] }) {
  const [filter, setFilter] = useState('all')
  const [sending, setSending] = useState<string>()
  const rows = items.filter((item) => filter === 'all' || item.overdue === (filter === 'overdue'))

  async function remind(item: DueItem) {
    setSending(item.instalmentPid)
    try {
      await api.remindInstalment(item.projectPid, item.instalmentPid)
      toastManager.add({ type: 'success', title: m.reminder_sent() })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setSending(undefined)
  }

  const project = (item: DueItem) => (
    <div className="flex min-w-0 flex-col">
      <Link to={`/projects/${item.projectPid}`} className="truncate font-semibold hover:underline">
        {item.project}
      </Link>
      <span className="truncate text-muted-foreground text-xs">{item.client}</span>
    </div>
  )
  const amount = (item: DueItem) => <bdi className="whitespace-nowrap font-semibold tabular-nums">{formatMoney(item.remaining, item.currency)}</bdi>
  const state = (item: DueItem) => <InstalmentBadge state={item.overdue ? 'overdue' : 'due'} />
  const button = (item: DueItem) => (
    <Button variant="outline" size="sm" loading={sending === item.instalmentPid} onClick={() => void remind(item)}>
      <Icon icon={Notification01Icon} />
      {m.instalment_remind()}
    </Button>
  )

  const columns: ColumnDef<DueItem>[] = [
    { id: 'project', accessorKey: 'project', header: m.column_project(), cell: ({ row }) => project(row.original) },
    { id: 'title', header: m.column_instalment(), enableSorting: false, cell: ({ row }) => row.original.title },
    { id: 'due', accessorKey: 'due', header: m.column_due(), cell: ({ row }) => formatDueDate(row.original.due) },
    { id: 'state', header: m.column_status(), enableSorting: false, cell: ({ row }) => state(row.original) },
    { id: 'remaining', accessorKey: 'remaining', header: m.column_amount(), cell: ({ row }) => amount(row.original) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-40 text-end' },
      cell: ({ row }) => button(row.original),
    },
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
              <span>{item.title}</span>
              <span>{formatDueDate(item.due)}</span>
            </div>
            <div>{button(item)}</div>
          </div>
        )}
      />
    </div>
  )
}
