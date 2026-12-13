import { Wallet01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { Link } from 'react-router'
import { Card } from '@/components/ui/card'
import { DataTable } from '../../components/DataTable'
import { EmptyState, LoadFailure } from '../../components/states'
import { api } from '../../data'
import { balanceHref, type BalanceSummary } from '../../data/balance'
import { formatDate, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

function Name({ item }: { item: BalanceSummary }) {
  return (
    <Link to={balanceHref(item.client)} className="truncate font-semibold hover:underline">
      <bdi>{item.client.name}</bdi>
    </Link>
  )
}

function Amounts({ item }: { item: BalanceSummary }) {
  return (
    <span className="flex flex-wrap gap-x-4 gap-y-1">
      {item.balances.map(({ currency, amount }) => (
        <bdi key={currency} className="whitespace-nowrap font-semibold tabular-nums">
          {formatMoney(amount, currency)}
        </bdi>
      ))}
    </span>
  )
}

const columns: ColumnDef<BalanceSummary>[] = [
  { id: 'client', header: () => m.column_client(), enableSorting: false, cell: ({ row }) => <Name item={row.original} /> },
  { id: 'balance', header: () => m.column_balance(), enableSorting: false, cell: ({ row }) => <Amounts item={row.original} /> },
  { id: 'last', header: () => m.column_last_activity(), enableSorting: false, cell: ({ row }) => formatDate(row.original.lastAt) },
]

export function Balances() {
  const { data, error, reload } = useLoad(api.balances, 'balances')

  return (
    <DataTable
      label={m.billing_balances()}
      columns={columns}
      rows={data}
      rowId={(item) => item.client.pid}
      failure={error && <LoadFailure error={error} onRetry={reload} />}
      empty={
        <Card>
          <EmptyState icon={Wallet01Icon} title={m.balances_empty()} description={m.balances_empty_hint()} />
        </Card>
      }
      renderCard={(item) => (
        <div className="flex min-w-0 flex-col gap-1">
          <Name item={item} />
          <Amounts item={item} />
          <span className="text-muted-foreground text-xs">
            {m.column_last_activity()}: {formatDate(item.lastAt)}
          </span>
        </div>
      )}
    />
  )
}
