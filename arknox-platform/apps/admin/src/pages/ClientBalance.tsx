import { Wallet01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { cn } from '@/lib/utils'
import { DataTable } from '../components/DataTable'
import { PageHeader } from '../components/PageHeader'
import { EmptyState, LoadFailure } from '../components/states'
import type { ErrorCode } from '../data'
import type { BalanceChange, BalanceLine, BalanceRange, ClientBalance } from '../data/balance'
import { formatDate, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { RangeEmpty } from '../range/RangeEmpty'
import { RangePicker } from '../range/RangePicker'
import { useStaff } from '../session'
import { BalanceChangeDialog } from './BalanceChangeDialog'
import { describeLine } from './balanceLine'
import { useBalanceLoad } from './useBalanceLoad'

function Description({ line }: { line: BalanceLine }) {
  return (
    <span className="flex min-w-0 flex-col">
      <bdi className="font-medium">{describeLine(line)}</bdi>
      {line.reason && (
        <span dir="auto" className="text-muted-foreground text-xs">
          {line.reason}
          {line.by && ` · ${line.by}`}
        </span>
      )}
    </span>
  )
}

function Signed({ line }: { line: BalanceLine }) {
  return (
    <bdi className={`whitespace-nowrap font-semibold tabular-nums ${line.amount > 0 ? 'text-success-foreground' : ''}`}>
      {formatMoney(line.amount, line.currency, { signDisplay: 'exceptZero' })}
    </bdi>
  )
}

const after = (line: BalanceLine) => <bdi className="whitespace-nowrap tabular-nums">{formatMoney(line.after, line.currency)}</bdi>

const columns: ColumnDef<BalanceLine>[] = [
  { id: 'date', header: () => m.column_date(), enableSorting: false, cell: ({ row }) => formatDate(row.original.at) },
  { id: 'description', header: () => m.column_description(), enableSorting: false, cell: ({ row }) => <Description line={row.original} /> },
  { id: 'amount', header: () => m.column_amount(), enableSorting: false, cell: ({ row }) => <Signed line={row.original} /> },
  { id: 'after', header: () => m.column_balance_after(), enableSorting: false, cell: ({ row }) => after(row.original) },
]

export function ClientBalancePanel({ pid }: { pid: string }) {
  const { range, load } = useBalanceLoad(pid)
  return <BalanceView pid={pid} load={load} range={range} />
}

type Loaded = { data?: ClientBalance; error?: ErrorCode; loading: boolean; reload: () => void }
type RangeProps = ReturnType<typeof useBalanceLoad>['range']

function Figure({ label, value, currency, strong }: { label: string; value: number; currency: string; strong?: boolean }) {
  return (
    <div className="flex flex-col gap-0.5">
      <dt className="text-muted-foreground text-xs">{label}</dt>
      <dd>
        <bdi className={cn('tabular-nums', strong ? 'font-semibold text-base' : 'text-sm')}>{formatMoney(value, currency)}</bdi>
      </dd>
    </div>
  )
}

function Summary({ items }: { items: BalanceRange[] }) {
  return (
    <Card>
      <CardPanel className="flex flex-col gap-4">
        {items.map((item) => (
          <dl key={item.currency} className="grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-4">
            <Figure label={m.balance_opening()} value={item.opening} currency={item.currency} />
            <Figure label={m.balance_money_in()} value={item.moneyIn} currency={item.currency} />
            <Figure label={m.balance_money_out()} value={item.out} currency={item.currency} />
            <Figure label={m.balance_closing()} value={item.closing} currency={item.currency} strong />
          </dl>
        ))}
      </CardPanel>
    </Card>
  )
}

export function BalanceView({
  pid,
  load: { data, error, loading, reload },
  range,
  standalone,
}: {
  pid: string
  load: Loaded
  range: RangeProps
  standalone?: boolean
}) {
  const { role } = useStaff()
  const [change, setChange] = useState<BalanceChange['kind']>()

  if (error) {
    return (
      <Card>
        <LoadFailure error={error} onRetry={reload} />
      </Card>
    )
  }
  if (!data) return <Skeleton className="h-72 rounded-2xl" />

  const switches = [
    [m.nav_hosting(), data.autoPay.hosting],
    [m.nav_projects(), data.autoPay.projects],
  ] as const

  return (
    <div className="flex flex-col gap-4">
      {standalone && data.client && (
        <>
          <Breadcrumb>
            <BreadcrumbList>
              <BreadcrumbItem>
                <BreadcrumbLink render={<Link to="/billing?tab=balances" />}>{m.billing_balances()}</BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbPage>{data.client.name}</BreadcrumbPage>
              </BreadcrumbItem>
            </BreadcrumbList>
          </Breadcrumb>
          <PageHeader title={data.client.name} description={data.client.email} />
        </>
      )}
      <div className="grid gap-4 md:grid-cols-2">
        <Card>
          <CardPanel className="flex flex-col gap-3">
            <h2 className="text-muted-foreground text-sm">{m.balance_available()}</h2>
            <p className="flex flex-wrap gap-x-6 gap-y-1 font-semibold text-2xl tabular-nums">
              {data.balances.length === 0 ? '—' : data.balances.map((item) => <bdi key={item.currency}>{formatMoney(item.amount, item.currency)}</bdi>)}
            </p>
            {can(role, 'adjust_balance') && (
              <div className="flex flex-wrap gap-2">
                <Button variant="outline" disabled={!data.balances.some((item) => item.amount > 0)} onClick={() => setChange('refund')}>
                  {m.balance_refund()}
                </Button>
                <Button variant="outline" onClick={() => setChange('adjustment')}>
                  {m.balance_adjust()}
                </Button>
              </div>
            )}
          </CardPanel>
        </Card>
        <Card>
          <CardPanel className="flex flex-col gap-3">
            <h2 className="text-muted-foreground text-sm">{m.balance_autopay()}</h2>
            <dl className="flex flex-col gap-2 text-sm">
              {switches.map(([label, on]) => (
                <div key={label} className="flex items-center justify-between gap-4">
                  <dt>{label}</dt>
                  <dd>
                    <Badge variant={on ? 'success' : 'outline'}>{on ? m.bank_on() : m.bank_off()}</Badge>
                  </dd>
                </div>
              ))}
            </dl>
            <p className="text-muted-foreground text-xs">{m.balance_autopay_hint()}</p>
          </CardPanel>
        </Card>
      </div>
      <div className="flex flex-wrap items-end justify-between gap-3">
        <h2 className="font-semibold text-base">{m.balance_history()}</h2>
        {range.ready && <RangePicker state={range} />}
      </div>
      {!!data.summary?.length && <Summary items={data.summary} />}
      <div className={cn('transition-opacity', loading && 'opacity-60')} aria-busy={loading}>
        <DataTable
          label={m.balance_history()}
          columns={columns}
          rows={data.entries}
          rowId={(line) => line.pid}
          empty={
            <Card>
              {range.range.preset === 'all_time' ? (
                <EmptyState icon={Wallet01Icon} title={m.balance_none()} description={m.balance_none_hint()} />
              ) : (
                <RangeEmpty state={range} what={m.balance_none_range()} />
              )}
            </Card>
          }
          renderCard={(line) => (
            <div className="flex min-w-0 flex-col gap-1">
              <div className="flex items-baseline justify-between gap-3">
                <Signed line={line} />
                <span className="text-muted-foreground text-xs">{formatDate(line.at)}</span>
              </div>
              <Description line={line} />
              <span className="text-muted-foreground text-xs">
                {m.column_balance_after()}: {after(line)}
              </span>
            </div>
          )}
        />
      </div>
      {change && <BalanceChangeDialog clientPid={pid} kind={change} balances={data.balances} onClose={() => setChange(undefined)} onDone={reload} />}
    </div>
  )
}
