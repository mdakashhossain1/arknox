import { Add01Icon, ArrowDown01Icon, BankIcon, Wallet01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useMemo, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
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
import { LoadFailure, Page, Section, surface } from '../shell/Page'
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
          <div role="status" aria-label={m.loading()} className="flex flex-col gap-4">
            <Skeleton className="h-36 rounded-xl motion-reduce:animate-none" />
            <Skeleton className="h-56 rounded-xl motion-reduce:animate-none" />
          </div>
        )}
      </Page>
    )
  }

  const data = wallet.data
  const short = shortfall(bills, data.billingDay)
  // Adding money appears only once a gateway or bank transfer is offered.
  const addCurrency =
    short?.currency ?? data.balances[0]?.currency ?? projects.data?.[0]?.currency ?? data.gatewayCurrencies[0]
  const gatewayHere = data.gateways.length > 0 && !!addCurrency && data.gatewayCurrencies.includes(addCurrency)
  const canAdd = (gatewayHere || bank.data?.on === true) && !!addCurrency
  const add = canAdd && (
    <Button size="lg" onClick={() => setAdding(true)}>
      <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
      {m.balance_add()}
    </Button>
  )

  return (
    <Page title={m.menu_balance()} description={m.balance_rules()} action={add}>
      {short && (
        <p className="rounded-lg border border-warning/48 bg-warning/8 px-4 py-3 text-sm font-semibold text-warning-foreground">
          {short.overdue
            ? m.balance_overdue({ amount: formatMoney(short.amount, short.currency) })
            : m.balance_short({ date: formatDay(short.on), amount: formatMoney(short.amount, short.currency) })}
        </p>
      )}
      <div className="grid gap-6 md:grid-cols-2">
        <Available wallet={data} currency={addCurrency} />
        <div className={`${surface} flex flex-col gap-5 p-5 sm:p-6`}>
          <AutoPaySwitches
            wallet={data}
            sites={sites.data!}
            projects={projects.data!}
            onChange={(saved) => {
              wallet.replace({ ...saved, range: data.range, summary: data.summary, entries: data.entries })
              moneyMoved()
            }}
          />
          <Next bills={bills} now={data.billingDay} />
        </div>
      </div>
      {sent && (
        <p
          ref={sentNote}
          tabIndex={-1}
          className="rounded-md text-sm text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {m.pay_transfer_sent()}
        </p>
      )}
      {!canAdd && data.gateways.length === 0 && (bank.data !== undefined || bank.failed) && (
        <p role="note" className="rounded-lg border bg-muted/40 px-4 py-3 text-sm text-muted-foreground">{m.balance_add_unavailable()}</p>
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

/** Where to pay by bank transfer, folded away until asked for; only while staff show it. */
function BankCard(bank: { data: BankAccount | undefined; failed: boolean; reload: () => void }) {
  const [open, setOpen] = useState(false)

  return (
    <Collapsible open={open} onOpenChange={setOpen} className={`${surface} flex flex-col gap-4 p-5 sm:p-6`}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex min-w-0 items-center gap-3">
          <HugeiconsIcon icon={BankIcon} className="size-5.5 shrink-0 text-muted-foreground" aria-hidden="true" />
          <div className="flex min-w-0 flex-col">
            <h2 className="font-bold">{m.balance_bank_title()}</h2>
            <p className="text-sm text-muted-foreground">{m.balance_bank_text()}</p>
          </div>
        </div>
        <CollapsibleTrigger render={<Button variant="outline" size="sm" />}>
          {open ? m.balance_bank_hide() : m.balance_bank_show()}
          <HugeiconsIcon
            icon={ArrowDown01Icon}
            className={`transition-transform motion-reduce:transition-none ${open ? 'rotate-180' : ''}`}
            aria-hidden="true"
          />
        </CollapsibleTrigger>
      </div>
      <CollapsiblePanel>
        <BankDetails {...bank} />
      </CollapsiblePanel>
    </Collapsible>
  )
}

/** `currency` is shown with a zero when nothing is held, so no number appears without one. */
function Available({ wallet, currency }: { wallet: Wallet; currency?: string }) {
  const shown = wallet.balances.filter((balance) => balance.amount > 0)

  return (
    <dl className={`${surface} flex flex-col justify-center gap-1 p-5 sm:p-6`}>
      <dt className="text-muted-foreground">{m.balance_available()}</dt>
      {shown.map(({ currency, amount }) => (
        <dd key={currency} className="text-4xl font-bold tabular-nums wrap-anywhere">
          <bdi>{formatMoney(amount, currency)}</bdi>
        </dd>
      ))}
      {!shown.length &&
        (currency ? (
          <dd className="text-4xl font-bold tabular-nums text-muted-foreground wrap-anywhere">
            <bdi>{formatMoney(0, currency)}</bdi>
          </dd>
        ) : (
          <dd className="text-lg font-semibold text-muted-foreground">{m.balance_none()}</dd>
        ))}
      {wallet.localPerUsd !== undefined && <dd className="text-sm text-muted-foreground">{m.balance_converted()}</dd>}
    </dl>
  )
}

function Next({ bills, now }: { bills: Bill[]; now: string }) {
  const next = nextBill(bills, now)

  return (
    <div className="flex flex-col gap-1 border-t pt-4">
      <h2 className="font-bold">{m.balance_next()}</h2>
      {next ? (
        <>
          <p className="tabular-nums">
            {m.balance_next_estimate({ date: formatDay(next.on), amount: formatMoney(next.amount, next.currency) })}
          </p>
          {!next.auto && (
            <p className="text-sm text-warning-foreground">
              {next.onHold ? m.balance_next_on_hold() : m.balance_next_manual()}
            </p>
          )}
        </>
      ) : (
        <p className="text-muted-foreground">{m.balance_next_none()}</p>
      )}
    </div>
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
    <div className="flex flex-col gap-0.5">
      <dt className="text-sm text-muted-foreground">{label}</dt>
      <dd className={`tabular-nums wrap-anywhere ${strong ? 'text-lg font-bold' : 'font-semibold'}`}>
        <bdi>{formatMoney(amount, currency)}</bdi>
      </dd>
    </div>
  )
}

function Summary({ items }: { items: BalanceRange[] }) {
  return (
    <div className="flex flex-col gap-4 rounded-lg border bg-muted/30 p-4">
      {items.map((item) => (
        <dl key={item.currency} className="grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-4">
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
  // The server sends the entries newest first, each with the balance after it.
  const rows = wallet.entries
  const head = 'border-b py-2 text-sm font-semibold whitespace-nowrap text-muted-foreground'
  const cell = 'border-b py-3.5 align-top group-last:border-b-0'

  return (
    <Section title={m.balance_history()}>
      <div className="flex justify-end max-sm:justify-stretch">
        <RangePicker state={range} />
      </div>
      {!!wallet.summary?.length && <Summary items={wallet.summary} />}
      {wallet.deposits.map((deposit) =>
        deposit.status === 'rejected' ? (
          <p key={deposit.pid} className="rounded-lg border border-destructive/30 bg-destructive/8 px-3.5 py-2.5 text-sm font-medium text-destructive-foreground wrap-anywhere">
            {m.balance_transfer_rejected({
              amount: formatMoney(deposit.amount, deposit.currency),
              reference: deposit.reference,
              reason: deposit.reason ?? '',
              date: formatDay(deposit.at),
            })}
          </p>
        ) : (
          <p key={deposit.pid} className="rounded-lg border border-warning/35 bg-warning/8 px-3.5 py-2.5 text-sm font-medium text-warning-foreground">
            {m.balance_waiting({
              amount: formatMoney(deposit.amount, deposit.currency),
              reference: deposit.reference,
            })}
          </p>
        ),
      )}
      {!rows.length && !settled && <Skeleton className="h-24 rounded-xl motion-reduce:animate-none" />}
      {!rows.length && settled && range.range.preset !== 'all_time' && <RangeEmpty state={range} what={m.balance_empty_range()} />}
      {!rows.length && settled && range.range.preset === 'all_time' && (
        <EmptyState icon={Wallet01Icon} title={m.balance_empty()} description={m.balance_empty_text()}>
          {onAdd && (
            <Button onClick={onAdd}>
              <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
              {m.balance_empty_action()}
            </Button>
          )}
        </EmptyState>
      )}
      {!!rows.length && (
        <table aria-busy={!settled} className={`w-full border-collapse tabular-nums transition-opacity ${settled ? '' : 'opacity-60'}`}>
          <thead className="max-sm:sr-only">
            <tr>
              <th scope="col" className={`${head} pe-4 text-start`}>{m.balance_date()}</th>
              <th scope="col" className={`${head} pe-4 text-start`}>{m.balance_description()}</th>
              <th scope="col" className={`${head} pe-4 text-end`}>{m.pay_breakdown_amount()}</th>
              <th scope="col" className={`${head} text-end`}>{m.balance_after()}</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.pid} className="group">
                <td className={`${cell} pe-4 whitespace-nowrap max-sm:hidden`}>{formatDay(row.at)}</td>
                <td className={`${cell} w-full pe-4`}>
                  <span className="block font-semibold wrap-anywhere">
                    <bdi>{describe(row)}</bdi>
                  </span>
                  {row.method && (
                    <span className="block text-sm text-muted-foreground">
                      <MethodName method={row.method} />
                    </span>
                  )}
                  <span className="block text-sm text-muted-foreground sm:hidden">{formatDay(row.at)}</span>
                </td>
                <td className={`${cell} text-end font-bold whitespace-nowrap sm:pe-4 ${row.amount > 0 ? 'text-success-foreground' : ''}`}>
                  <bdi>{formatMoney(row.amount, row.currency, 'always')}</bdi>
                  <span className="block text-sm font-normal text-muted-foreground sm:hidden">
                    <bdi>{formatMoney(row.after, row.currency)}</bdi>
                  </span>
                </td>
                <td className={`${cell} text-end whitespace-nowrap max-sm:hidden`}>
                  <bdi>{formatMoney(row.after, row.currency)}</bdi>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </Section>
  )
}
