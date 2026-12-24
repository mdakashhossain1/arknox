import { Edit02Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { Textarea } from '@/components/ui/textarea'
import { DataTable } from '../../components/DataTable'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { MoneyField } from '../../components/MoneyField'
import { EmptyState } from '../../components/states'
import { api, type Project } from '../../data'
import { ledger } from '../../data/projectMath'
import { formatDate, formatMoney, formatPeriod, projectCreator } from '../../format'
import { m } from '../../paraglide/messages'
import { reasonGiven, reasonLimit, reasonToSend } from '../../reason'

type Row = { pid: string; at: string; by: string; delta: number; total: number; reason?: string; agreed: boolean }

export function AmountChanges({ project, reload }: { project: Project; reload: () => void }) {
  const [changing, setChanging] = useState(false)
  const rows: Row[] = [
    { pid: project.pid, at: project.createdAt, by: projectCreator(project), delta: project.agreedAmount, total: project.agreedAmount, agreed: true },
    ...project.changes.map((change, index) => ({
      ...change,
      by: change.by || m.by_system(),
      reason: change.billPeriod ? m.bill_for_month({ month: formatPeriod(change.billPeriod) }) : change.reason,
      total: project.changes.slice(0, index + 1).reduce((sum, item) => sum + item.delta, project.agreedAmount),
      agreed: false,
    })),
  ]
  const money = (amount: number) => <bdi className="whitespace-nowrap tabular-nums">{formatMoney(amount, project.currency)}</bdi>

  const kind = (row: Row) => (
    <Badge variant={row.agreed ? 'secondary' : row.delta > 0 ? 'success' : 'warning'}>
      {row.agreed ? m.amount_agreed() : row.delta > 0 ? m.amount_added() : m.amount_reduced()}
    </Badge>
  )
  const delta = (row: Row) => (
    <bdi dir="ltr" className="whitespace-nowrap tabular-nums">
      {!row.agreed && (row.delta > 0 ? '+' : '−')}
      {formatMoney(Math.abs(row.delta), project.currency)}
    </bdi>
  )

  const columns: ColumnDef<Row>[] = [
    { id: 'at', header: m.column_date(), enableSorting: false, cell: ({ row }) => formatDate(row.original.at) },
    { id: 'kind', header: m.column_change(), enableSorting: false, cell: ({ row }) => kind(row.original) },
    { id: 'delta', header: m.column_amount(), enableSorting: false, cell: ({ row }) => delta(row.original) },
    { id: 'total', header: m.column_new_total(), enableSorting: false, cell: ({ row }) => <span className="font-semibold">{money(row.original.total)}</span> },
    { id: 'by', header: m.column_by(), enableSorting: false, cell: ({ row }) => row.original.by },
    {
      id: 'reason',
      header: m.reason(),
      enableSorting: false,
      cell: ({ row }) => (
        <span dir="auto" className="block max-w-64 whitespace-normal text-muted-foreground">
          {row.original.reason ?? '—'}
        </span>
      ),
    },
  ]

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-muted-foreground text-sm">{project.storeOrder ? m.error_store_order_bill() : m.amount_changes_hint()}</p>
        {!project.storeOrder && (
          <Button variant="outline" onClick={() => setChanging(true)}>
            <Icon icon={Edit02Icon} />
            {m.amount_change()}
          </Button>
        )}
      </div>
      <DataTable
        label={m.tab_amount_changes()}
        columns={columns}
        rows={rows}
        rowId={(row) => row.pid}
        empty={<EmptyState icon={Edit02Icon} title={m.tab_amount_changes()} />}
        renderCard={(row) => (
          <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between gap-3">
              {kind(row)}
              <span className="font-semibold">{delta(row)}</span>
            </div>
            <span className="text-muted-foreground text-xs">
              {formatDate(row.at)} · <bdi>{row.by}</bdi> · {m.column_new_total()} {money(row.total)}
            </span>
            {row.reason && (
              <span dir="auto" className="text-sm">
                {row.reason}
              </span>
            )}
          </div>
        )}
      />
      {changing && <ChangeAmount project={project} onClose={() => setChanging(false)} onDone={reload} />}
    </div>
  )
}

function ChangeAmount({ project, onClose, onDone }: { project: Project; onClose: () => void; onDone: () => void }) {
  const [direction, setDirection] = useState<'add' | 'reduce'>('add')
  const [amount, setAmount] = useState<number | null>(null)
  const [reason, setReason] = useState('')
  const [key] = useState(() => crypto.randomUUID())
  const books = ledger(project)
  const money = (value: number) => formatMoney(value, project.currency)
  const delta = (amount ?? 0) * (direction === 'add' ? 1 : -1)
  const total = books.total + delta
  const error = !amount
    ? undefined
    : total < books.paid || total <= 0
      ? m.error_below_paid_amount({ amount: money(books.paid) })
      : total < books.scheduled
        ? m.error_below_scheduled()
        : undefined

  return (
    <FormDialog
      title={m.amount_change()}
      description={m.amount_change_hint()}
      submitLabel={m.amount_change()}
      done={m.amount_changed()}
      blocked={!amount || !!error || !reasonGiven(reason)}
      onClose={onClose}
      onSubmit={async () => {
        await api.changeAmount(project.pid, delta, reasonToSend(reason), key)
        onDone()
      }}
    >
      <Tabs value={direction} onValueChange={(value) => setDirection(value as 'add' | 'reduce')}>
        <TabsList className="w-full">
          <TabsTab value="add">{m.amount_add()}</TabsTab>
          <TabsTab value="reduce">{m.amount_reduce()}</TabsTab>
        </TabsList>
      </Tabs>
      <MoneyField
        name="amount"
        label={m.amount_before_tax()}
        currency={project.currency}
        value={amount}
        onValueChange={setAmount}
        error={error}
        hint={!amount || error ? undefined : m.amount_new_total({ from: money(books.total), to: money(total) })}
      />
      <Field name="reason">
        <FieldLabel>{m.reason()}</FieldLabel>
        <Textarea required dir="auto" maxLength={reasonLimit} value={reason} onChange={(event) => setReason(event.target.value)} />
        <FieldDescription>{m.transfer_reason_hint()}</FieldDescription>
        <FieldError match="valueMissing">{m.field_required()}</FieldError>
      </Field>
    </FormDialog>
  )
}
