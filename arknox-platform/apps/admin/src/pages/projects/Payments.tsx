import {
  Add01Icon,
  Delete02Icon,
  Invoice01Icon,
  Mail01Icon,
  Money01Icon,
  PencilEdit02Icon,
  PlayIcon,
  Scissor01Icon,
  SquareLock02Icon,
  Undo02Icon,
} from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { MethodName } from '../../components/MethodName'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState } from '../../components/states'
import { InstalmentBadge } from '../../components/status'
import { api, type Payment, type Project } from '../../data'
import { ledger, paymentNumber, type InstalmentLine } from '../../data/projectMath'
import { billTitle, formatDueDate, formatExchange, formatMoney } from '../../format'
import { gateways } from '../../gateways'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { errorCode } from '../../useLoad'
import { PaymentDialog, type PaymentTask } from './PaymentDialogs'

/** Paid through a gateway, not written down by staff under its name: its money came through the balance. */
const online = (payment: Payment) => !payment.by && gateways.some((gateway) => gateway.id === payment.method)

export function Payments({ project, reload }: { project: Project; reload: () => void }) {
  const { role } = useStaff()
  const [task, setTask] = useState<PaymentTask>()
  const [reversal, setReversal] = useState<Action>()
  const books = ledger(project)
  const money = (amount: number) => <bdi className="whitespace-nowrap tabular-nums">{formatMoney(amount, project.currency)}</bdi>

  async function run(action: () => Promise<void>, done: string) {
    try {
      await action()
      toastManager.add({ type: 'success', title: done })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  const locked = (
    <span className="inline-flex size-8 items-center justify-center text-muted-foreground" title={m.payments_locked()}>
      <Icon icon={SquareLock02Icon} className="size-4" />
      <span className="sr-only">{m.payments_locked()}</span>
    </span>
  )

  const menu = (line: InstalmentLine) =>
    line.remaining <= 0 ? (
      locked
    ) : (
      <RowMenu name={billTitle(line.title, line.period)}>
        <MenuItem onClick={() => setTask({ kind: 'record', line })}>
          <Icon icon={Money01Icon} />
          {m.payment_record()}
        </MenuItem>
        <MenuItem onClick={() => void run(() => api.remindInstalment(project.pid, line.pid), m.instalment_reminded())}>
          <Icon icon={Mail01Icon} />
          {m.instalment_remind()}
        </MenuItem>
        {line.held && (
          <MenuItem onClick={() => void run(() => api.releaseInstalment(project.pid, line.pid), m.instalment_released())}>
            <Icon icon={PlayIcon} />
            {m.instalment_release()}
          </MenuItem>
        )}
        {!project.storeOrder && (
          <>
            <MenuSeparator />
            <MenuItem onClick={() => setTask({ kind: 'instalment', line })}>
              <Icon icon={PencilEdit02Icon} />
              {m.instalment_edit()}
            </MenuItem>
            <MenuItem onClick={() => setTask({ kind: 'split', line })}>
              <Icon icon={Scissor01Icon} />
              {m.instalment_split()}
            </MenuItem>
            {line.paid === 0 && (
              <MenuItem variant="destructive" onClick={() => setTask({ kind: 'remove', line })}>
                <Icon icon={Delete02Icon} />
                {m.instalment_remove()}
              </MenuItem>
            )}
          </>
        )}
      </RowMenu>
    )

  const due = (line: InstalmentLine) => (line.due ? formatDueDate(line.due) : m.no_due_date())
  const state = (line: InstalmentLine) => (
    <span className="inline-flex flex-wrap items-center gap-1.5">
      <InstalmentBadge state={line.state} />
      {line.held && line.remaining > 0 && <Badge variant="warning">{m.instalment_held()}</Badge>}
    </span>
  )
  const number = (payment: Payment) => (
    <span className="flex flex-col">
      <bdi dir="ltr">{payment.receipt ?? payment.number}</bdi>
      {payment.reverses && <span className="text-muted-foreground text-xs">{m.payment_reversal_of({ number: paymentNumber(project, payment.reverses) })}</span>}
      {payment.reversedBy && <span className="text-muted-foreground text-xs">{m.payment_reversed_by({ number: paymentNumber(project, payment.reversedBy) })}</span>}
    </span>
  )

  const schedule: ColumnDef<InstalmentLine>[] = [
    { id: 'title', header: m.column_instalment(), enableSorting: false, cell: ({ row }) => <span className="font-semibold">{billTitle(row.original.title, row.original.period)}</span> },
    { id: 'state', header: m.column_status(), enableSorting: false, cell: ({ row }) => state(row.original) },
    { id: 'due', header: m.column_due(), enableSorting: false, cell: ({ row }) => due(row.original) },
    { id: 'amount', header: m.column_amount(), enableSorting: false, cell: ({ row }) => money(row.original.amount) },
    { id: 'paid', header: m.money_paid(), enableSorting: false, cell: ({ row }) => money(row.original.paid) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  const receipt = (payment: Payment) => (
    <Button variant="ghost" size="sm" onClick={() => setTask({ kind: 'receipt', payment })}>
      <Icon icon={Invoice01Icon} />
      {m.payment_receipt()}
    </Button>
  )

  function reverse(payment: Payment) {
    // One key while the dialog is open, so trying again after a wrong code or a lost answer reverses once.
    const key = crypto.randomUUID()
    setReversal({
      title: m.payment_reverse_title({ number: payment.receipt ?? payment.number }),
      description: online(payment)
        ? m.payment_reverse_description_online()
        : payment.method === 'bank_transfer'
          ? m.payment_reverse_description_transfer()
          : m.payment_reverse_description(),
      submitLabel: m.payment_reverse_submit(),
      destructive: true,
      code: true,
      done: m.payment_reversed_done(),
      run: (input) => api.reversePayment(project.pid, payment.pid, input, key),
    })
  }

  const paymentActions = (payment: Payment) => (
    <span className="flex items-center justify-end gap-1">
      {receipt(payment)}
      {can(role, 'adjust_balance') && !payment.reverses && !payment.reversedBy && (
        <RowMenu name={payment.receipt ?? payment.number}>
          <MenuItem variant="destructive" onClick={() => reverse(payment)}>
            <Icon icon={Undo02Icon} />
            {m.payment_reverse()}
          </MenuItem>
        </RowMenu>
      )}
    </span>
  )

  const received: ColumnDef<Payment>[] = [
    { id: 'date', accessorKey: 'date', header: m.column_date(), cell: ({ row }) => formatDueDate(row.original.date) },
    { id: 'number', accessorKey: 'number', header: m.column_receipt(), cell: ({ row }) => number(row.original) },
    { id: 'method', header: m.payment_method(), enableSorting: false, cell: ({ row }) => <MethodName method={row.original.method} /> },
    { id: 'amount', accessorKey: 'amount', header: m.column_amount(), cell: ({ row }) => money(row.original.amount) },
    { id: 'tax', accessorKey: 'tax', header: m.tax(), cell: ({ row }) => money(row.original.tax) },
    {
      id: 'gross',
      accessorFn: (row) => row.amount + row.tax,
      header: m.column_with_tax(),
      cell: ({ row }) => (
        <span className="flex flex-col">
          {money(row.original.amount + row.original.tax)}
          {row.original.charged && (
            <span className="text-muted-foreground text-xs">
              {m.payment_charged_as({ amount: formatMoney(row.original.charged.amount, row.original.charged.currency) })}
              {' · '}
              {formatExchange(row.original.charged.rate, project.currency, row.original.charged.currency)}
            </span>
          )}
        </span>
      ),
    },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-36 text-end' },
      cell: ({ row }) => paymentActions(row.original),
    },
  ]

  return (
    <div className="flex flex-col gap-8">
      <section className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-col gap-1">
            <h2 className="font-semibold text-base">{m.payments_schedule()}</h2>
            {project.storeOrder && <p className="text-muted-foreground text-sm">{m.error_store_order_bill()}</p>}
          </div>
          <div className="flex flex-wrap gap-2">
            {!project.storeOrder && (
              <Button variant="outline" disabled={books.unscheduled === 0} onClick={() => setTask({ kind: 'instalment' })}>
                <Icon icon={Add01Icon} />
                {m.instalment_add()}
              </Button>
            )}
            <Button disabled={books.pending === 0} onClick={() => setTask({ kind: 'record' })}>
              <Icon icon={Money01Icon} />
              {m.payment_record()}
            </Button>
          </div>
        </div>
        <DataTable
          label={m.payments_schedule()}
          columns={schedule}
          rows={books.lines}
          rowId={(row) => row.pid}
          empty={<EmptyState icon={Money01Icon} title={m.instalments_empty()} description={m.instalments_empty_hint()} />}
          renderCard={(line) => (
            <div className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-2">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="font-semibold">{billTitle(line.title, line.period)}</span>
                  {money(line.amount)}
                </div>
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
                  {state(line)}
                  <span>{due(line)}</span>
                  <span>
                    {m.money_paid()} {money(line.paid)}
                  </span>
                </div>
              </div>
              {menu(line)}
            </div>
          )}
        />
        {books.unscheduled > 0 && !project.storeOrder && (
          <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-dashed px-4 py-3 text-sm">
            <span className="text-muted-foreground">{m.money_unscheduled({ amount: formatMoney(books.unscheduled, project.currency) })}</span>
            <Button variant="outline" size="sm" onClick={() => setTask({ kind: 'instalment' })}>
              {m.instalment_schedule()}
            </Button>
          </div>
        )}
      </section>

      <section className="flex flex-col gap-3">
        <div className="flex flex-col gap-1">
          <h2 className="font-semibold text-base">{m.payments_received()}</h2>
          <p className="text-muted-foreground text-sm">{m.payments_locked()}</p>
        </div>
        <DataTable
          label={m.payments_received()}
          columns={received}
          rows={project.payments}
          rowId={(row) => row.pid}
          empty={<EmptyState icon={Invoice01Icon} title={m.payments_empty()} />}
          renderCard={(payment) => (
            <div className="flex items-start justify-between gap-3">
              <div className="flex min-w-0 flex-col gap-1">
                <span className="font-semibold">{money(payment.amount + payment.tax)}</span>
                <span className="text-muted-foreground text-xs">
                  {formatDueDate(payment.date)} · <MethodName method={payment.method} />
                </span>
                <span className="text-muted-foreground text-xs">{number(payment)}</span>
              </div>
              {paymentActions(payment)}
            </div>
          )}
        />
      </section>

      {task && <PaymentDialog task={task} project={project} onClose={() => setTask(undefined)} onDone={reload} />}
      <ActionDialog action={reversal} onClose={() => setReversal(undefined)} onDone={reload} />
    </div>
  )
}
