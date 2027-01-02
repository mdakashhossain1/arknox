import {
  Add01Icon,
  Alert02Icon,
  ArrowDown01Icon,
  ArrowDownLeft01Icon,
  ArrowUpRight01Icon,
  BankIcon,
  Calendar03Icon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useMemo, useRef, useState } from 'react'
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from '@/components/ui/collapsible'
import { Skeleton } from '@/components/ui/skeleton'
import { nextBill, shortfall, type Bill } from '../balance/forecast'
import type { BalanceRange, Entry, Wallet } from '../balance/types'
import { useForecast } from '../balance/useForecast'
import { formatDay, formatMoney, formatMonth, isolate } from '../format'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import type { BankAccount } from '../projects/types'
import { useSource } from '../projects/useSource'
import { answers, rangeParams } from '../range/describeRange'
import { RangeEmpty } from '../range/RangeEmpty'
import { RangePicker } from '../range/RangePicker'
import { RANGE_PRESETS } from '../range/resolveRange'
import type { RangeState } from '../range/useRange'
import { useScreenRange } from '../range/useScreenRange'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { AddMoney } from './AddMoney'
import { AutoPaySwitches } from './AutoPay'
import { BankDetails } from './BankDetails'
import { MethodName } from './MethodName'

export function Balance() {
  const { current } = usePanel()
  const range = useScreenRange({ screen: 'balance', defaultPreset: 'all_time', allowed: RANGE_PRESETS })
  const params = useMemo(() => rangeParams(range.range), [range.range])
  const { wallet, sites, projects, bills, reload, moneyMoved } = useForecast({ range: params })
  const bank = useSource(current?.pid, projectsSource.bankAccount)
  const [adding, setAdding] = useState(false)
  const [sent, setSent] = useState(false)
  const sentNote = useRef<HTMLParagraphElement>(null)
  const failed = wallet.failed || sites.failed || projects.failed

  if (!wallet.data || !bills) {
    return (
      <Page title={m.menu_balance()}>
        {failed ? (
          <LoadFailure message={m.error_generic()} onRetry={reload} />
        ) : (
          <div role="status" aria-label={m.loading()} className="flex flex-col gap-5">
            <div className="grid gap-6 lg:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
              <Skeleton className="h-48 rounded-xl motion-reduce:animate-none" />
              <Skeleton className="h-48 rounded-xl motion-reduce:animate-none" />
            </div>
            <Skeleton className="h-64 rounded-xl motion-reduce:animate-none" />
          </div>
        )}
      </Page>
    )
  }

  const data = wallet.data
  const short = shortfall(bills, data.billingDay)
  const addCurrency =
    short?.currency ?? data.balances[0]?.currency ?? projects.data?.[0]?.currency ?? data.gatewayCurrencies[0]
  const gatewayHere = data.gateways.length > 0 && !!addCurrency && data.gatewayCurrencies.includes(addCurrency)
  const canAdd = (gatewayHere || bank.data?.on === true) && !!addCurrency
  const add = canAdd && (
    <Button onClick={() => setAdding(true)}>
      <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
      {m.balance_add()}
    </Button>
  )

  return (
    <Page title={m.menu_balance()} description={m.balance_rules()} action={add}>
      {short && (
        <Alert variant="warning" role="status">
          <HugeiconsIcon icon={Alert02Icon} aria-hidden="true" />
          <AlertDescription className="text-foreground font-medium">
            {short.overdue
              ? m.balance_overdue({ amount: formatMoney(short.amount, short.currency) })
              : m.balance_short({ date: formatDay(short.on), amount: formatMoney(short.amount, short.currency) })}
          </AlertDescription>
          {canAdd && (
            <AlertAction>
              <Button size="sm" onClick={() => setAdding(true)}>
                {m.balance_add()}
              </Button>
            </AlertAction>
          )}
        </Alert>
      )}

      <div className="grid items-stretch gap-6 lg:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
        <Available wallet={data} currency={addCurrency} bills={bills} />
        <Card className="p-5 sm:p-6">
          <AutoPaySwitches
            wallet={data}
            sites={sites.data!}
            projects={projects.data!}
            onChange={(saved) => {
              wallet.replace({ ...saved, range: data.range, summary: data.summary, entries: data.entries })
              moneyMoved()
            }}
          />
        </Card>
      </div>

      {sent && (
        <p
          ref={sentNote}
          tabIndex={-1}
          className="rounded-lg border bg-muted/30 px-4 py-3 text-sm text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {m.pay_transfer_sent()}
        </p>
      )}

      {!canAdd && data.gateways.length === 0 && (bank.data !== undefined || bank.failed) && (
        <p role="note" className="rounded-lg border bg-muted/35 px-4 py-3 text-sm text-muted-foreground">
          {m.balance_add_unavailable()}
        </p>
      )}

      {bank.data?.on === true && <BankCard {...bank} />}

      <History wallet={data} range={range} onAdd={canAdd ? () => setAdding(true) : undefined} />

      {canAdd && (
        <AddMoney
          open={adding}
          wallet={data}
          currency={addCurrency}
          suggested={short?.currency === addCurrency ? short.amount : undefined}
          focusAfterSubmit={sentNote}
          onSubmitted={() => {
            setSent(true)
            moneyMoved()
          }}
          onPaid={moneyMoved}
          onClose={() => setAdding(false)}
        />
      )}
    </Page>
  )
}

function BankCard(bank: { data: BankAccount | undefined; failed: boolean; reload: () => void }) {
  const [open, setOpen] = useState(false)

  return (
    <Card className="overflow-hidden">
      <Collapsible open={open} onOpenChange={setOpen}>
        <div className="flex flex-wrap items-center justify-between gap-3 px-5 py-4 sm:px-6">
          <div className="flex min-w-0 items-center gap-3">
            <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-accent text-primary">
              <HugeiconsIcon icon={BankIcon} className="size-5" aria-hidden="true" />
            </span>
            <div className="flex min-w-0 flex-col">
              <h2 className="text-sm font-semibold sm:text-base">{m.balance_bank_title()}</h2>
              <p className="text-xs text-muted-foreground sm:text-sm">{m.balance_bank_text()}</p>
            </div>
          </div>
          <CollapsibleTrigger render={<Button variant="outline" size="sm" />}>
            {open ? m.balance_bank_hide() : m.balance_bank_show()}
            <HugeiconsIcon
              icon={ArrowDown01Icon}
              className={`size-4 transition-transform motion-reduce:transition-none ${open ? 'rotate-180' : ''}`}
              aria-hidden="true"
            />
          </CollapsibleTrigger>
        </div>
        <CollapsiblePanel>
          <div className="border-t px-5 py-4 sm:px-6">
            <BankDetails {...bank} />
          </div>
        </CollapsiblePanel>
      </Collapsible>
    </Card>
  )
}

function Available({ wallet, currency, bills }: { wallet: Wallet; currency?: string; bills: Bill[] }) {
  const shown = wallet.balances.filter((balance) => balance.amount > 0)
  const next = nextBill(bills, wallet.billingDay)

  return (
    <Card className="flex flex-col overflow-hidden">
      <div className="flex flex-1 flex-col justify-center gap-3 p-5 sm:p-6">
        <div className="flex items-center justify-between gap-3">
          <span className="flex items-center gap-2 text-sm font-medium text-muted-foreground">
            <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-accent text-primary">
              <HugeiconsIcon icon={Wallet01Icon} className="size-4.5" aria-hidden="true" />
            </span>
            {m.balance_available()}
          </span>
          {wallet.gateways.length > 0 && (
            <Badge variant="outline" size="sm">
              {wallet.gateways.map((g) => g.charAt(0).toUpperCase() + g.slice(1)).join(' · ')}
            </Badge>
          )}
        </div>

        <dl className="flex flex-col gap-1">
          {shown.map(({ currency: cur, amount }) => (
            <dd key={cur} className="text-3xl font-bold tracking-tight tabular-nums wrap-anywhere sm:text-4xl">
              <bdi>{formatMoney(amount, cur)}</bdi>
            </dd>
          ))}
          {!shown.length &&
            (currency ? (
              <dd className="text-3xl font-bold tracking-tight tabular-nums text-muted-foreground wrap-anywhere sm:text-4xl">
                <bdi>{formatMoney(0, currency)}</bdi>
              </dd>
            ) : (
              <dd className="text-lg font-semibold text-muted-foreground">{m.balance_none()}</dd>
            ))}
          {wallet.localPerUsd !== undefined && <dd className="text-xs text-muted-foreground">{m.balance_converted()}</dd>}
        </dl>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-t bg-muted/20 px-5 py-3.5 text-sm sm:px-6">
        <span className="flex items-center gap-2 font-medium text-muted-foreground">
          <HugeiconsIcon icon={Calendar03Icon} className="size-4 shrink-0" aria-hidden="true" />
          {m.balance_next()}
        </span>
        {next ? (
          <div className="flex flex-wrap items-center gap-2 tabular-nums">
            <span className="text-sm font-semibold text-foreground">
              {m.balance_next_estimate({ date: formatDay(next.on), amount: formatMoney(next.amount, next.currency) })}
            </span>
            {!next.auto && (
              <Badge variant="warning" size="sm">
                {next.onHold ? m.balance_next_on_hold() : m.balance_next_manual()}
              </Badge>
            )}
          </div>
        ) : (
          <span className="text-xs text-muted-foreground">{m.balance_next_none()}</span>
        )}
      </div>
    </Card>
  )
}

function describe({ kind, subject: typed = '', period }: Entry) {
  const subject = typed && isolate(typed)
  if (kind === 'reversal') return subject ? m.balance_entry_reversal({ name: subject }) : m.balance_entry_reversal_plain()
  const month = period ? formatMonth(period) : ''
  if (kind === 'deposit') return m.balance_entry_deposit()
  if (kind === 'hosting') return m.balance_entry_hosting({ name: subject, month })
  if (kind === 'extra') return m.balance_entry_extra({ name: subject, month })
  if (kind === 'refund') return m.balance_entry_refund()
  if (kind === 'adjustment') return m.balance_entry_adjustment()
  if (kind === 'gateway_refund') return m.balance_entry_gateway_refund()
  if (kind === 'dispute') return m.balance_entry_dispute()
  return subject
}

function Figure({ label, amount, currency, strong }: { label: string; amount: number; currency: string; strong?: boolean }) {
  return (
    <div className="flex flex-col gap-0.5 bg-card p-4">
      <dt className="text-xs font-medium text-muted-foreground">{label}</dt>
      <dd className={`tabular-nums wrap-anywhere ${strong ? 'text-lg font-bold text-foreground' : 'text-base font-semibold'}`}>
        <bdi>{formatMoney(amount, currency)}</bdi>
      </dd>
    </div>
  )
}

function Summary({ items }: { items: BalanceRange[] }) {
  return (
    <div className="flex flex-col gap-3">
      {items.map((item) => (
        <dl key={item.currency} className="grid grid-cols-2 gap-px overflow-hidden rounded-lg border bg-border sm:grid-cols-4">
          <Figure label={m.balance_opening()} amount={item.opening} currency={item.currency} />
          <Figure label={m.balance_money_in()} amount={item.moneyIn} currency={item.currency} />
          <Figure label={m.balance_money_out()} amount={item.out} currency={item.currency} />
          <Figure label={m.balance_closing()} amount={item.closing} currency={item.currency} strong />
        </dl>
      ))}
    </div>
  )
}

function History({ wallet, range, onAdd }: { wallet: Wallet; range: RangeState; onAdd?: () => void }) {
  const settled = answers(wallet.range, range.range)
  const rows = wallet.entries
  const head = 'border-b bg-muted/30 px-5 py-2.5 text-xs font-semibold tracking-wide whitespace-nowrap text-muted-foreground uppercase'
  const cell = 'border-b px-5 py-3.5 align-middle group-last:border-b-0'

  return (
    <Card className="overflow-hidden">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b bg-muted/20 px-5 py-3.5 sm:px-6">
        <h2 className="text-base font-semibold">{m.balance_history()}</h2>
        <RangePicker state={range} />
      </div>

      <div className="flex flex-col gap-4">
        {(!!wallet.summary?.length || wallet.deposits.length > 0) && (
          <div className="flex flex-col gap-3 px-5 pt-5 sm:px-6">
            {!!wallet.summary?.length && <Summary items={wallet.summary} />}
            {wallet.deposits.map((deposit) =>
              deposit.status === 'rejected' ? (
                <Alert key={deposit.pid} variant="error">
                  <HugeiconsIcon icon={Alert02Icon} aria-hidden="true" />
                  <AlertDescription className="wrap-anywhere">
                    {m.balance_transfer_rejected({
                      amount: formatMoney(deposit.amount, deposit.currency),
                      reference: deposit.reference,
                      reason: deposit.reason ?? '',
                      date: formatDay(deposit.at),
                    })}
                  </AlertDescription>
                </Alert>
              ) : (
                <Alert key={deposit.pid} variant="warning">
                  <HugeiconsIcon icon={Alert02Icon} aria-hidden="true" />
                  <AlertDescription>
                    {m.balance_waiting({
                      amount: formatMoney(deposit.amount, deposit.currency),
                      reference: deposit.reference,
                    })}
                  </AlertDescription>
                </Alert>
              ),
            )}
          </div>
        )}

        {!rows.length && !settled && (
          <div className="p-5 sm:p-6">
            <Skeleton className="h-24 rounded-xl motion-reduce:animate-none" />
          </div>
        )}
        {!rows.length && settled && range.range.preset !== 'all_time' && (
          <div className="p-5 sm:p-6">
            <RangeEmpty state={range} what={m.balance_empty_range()} />
          </div>
        )}
        {!rows.length && settled && range.range.preset === 'all_time' && (
          <div className="p-5 sm:p-6">
            <EmptyState icon={Wallet01Icon} title={m.balance_empty()} description={m.balance_empty_text()}>
              {onAdd && (
                <Button onClick={onAdd}>
                  <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
                  {m.balance_empty_action()}
                </Button>
              )}
            </EmptyState>
          </div>
        )}
        {!!rows.length && (
          <div className="overflow-x-auto border-t">
            <table aria-busy={!settled} className={`w-full border-collapse tabular-nums transition-opacity ${settled ? '' : 'opacity-60'}`}>
              <thead className="max-sm:sr-only">
                <tr>
                  <th scope="col" className={`${head} text-start`}>{m.balance_date()}</th>
                  <th scope="col" className={`${head} text-start`}>{m.balance_description()}</th>
                  <th scope="col" className={`${head} text-end`}>{m.pay_breakdown_amount()}</th>
                  <th scope="col" className={`${head} text-end`}>{m.balance_after()}</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((row) => {
                  const incoming = row.amount > 0
                  return (
                    <tr key={row.pid} className="group transition-colors hover:bg-muted/25">
                      <td className={`${cell} text-sm whitespace-nowrap text-muted-foreground max-sm:hidden`}>
                        {formatDay(row.at)}
                      </td>
                      <td className={`${cell} w-full`}>
                        <div className="flex items-center gap-3">
                          <span
                            className={`grid size-8 shrink-0 place-items-center rounded-full ${
                              incoming ? 'bg-success/12 text-success-foreground' : 'bg-muted text-muted-foreground'
                            }`}
                            aria-hidden="true"
                          >
                            <HugeiconsIcon icon={incoming ? ArrowDownLeft01Icon : ArrowUpRight01Icon} className="size-4" />
                          </span>
                          <div className="min-w-0">
                            <span className="block text-sm font-semibold wrap-anywhere">
                              <bdi>{describe(row)}</bdi>
                            </span>
                            {row.method && (
                              <span className="block text-xs text-muted-foreground">
                                <MethodName method={row.method} />
                              </span>
                            )}
                            <span className="block text-xs text-muted-foreground sm:hidden">{formatDay(row.at)}</span>
                          </div>
                        </div>
                      </td>
                      <td className={`${cell} text-end text-sm font-bold whitespace-nowrap ${incoming ? 'text-success-foreground' : ''}`}>
                        <bdi>{formatMoney(row.amount, row.currency, 'always')}</bdi>
                        <span className="block text-xs font-normal text-muted-foreground sm:hidden">
                          <bdi>{formatMoney(row.after, row.currency)}</bdi>
                        </span>
                      </td>
                      <td className={`${cell} text-end text-sm font-medium whitespace-nowrap text-muted-foreground max-sm:hidden`}>
                        <bdi>{formatMoney(row.after, row.currency)}</bdi>
                      </td>
                    </tr>
                  )
                })}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </Card>
  )
}
