import { Add01Icon, Wallet01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { available, nextBill, shortfall, type Bill } from '../balance/forecast'
import type { Entry, Wallet } from '../balance/types'
import { useForecast } from '../balance/useForecast'
import { formatDay, formatMoney, formatMonth } from '../format'
import { m } from '../paraglide/messages'
import { SampleNotice } from '../projects/SampleMarker'
import { LoadFailure, Message, Page, Section, surface } from '../shell/Page'
import { AddMoney } from './AddMoney'
import { AutoPaySwitches } from './AutoPay'
import { MethodName } from './MethodName'

export function Balance() {
  const { wallet, sites, projects, bills } = useForecast()
  const [adding, setAdding] = useState(false)
  const [sent, setSent] = useState(false)
  const sentNote = useRef<HTMLParagraphElement>(null)
  const failed = wallet.failed || sites.failed || projects.failed

  if (!wallet.data || !bills) {
    return (
      <Page title={m.menu_balance()}>
        {failed ? (
          <LoadFailure
            message={m.error_generic()}
            onRetry={() => {
              wallet.reload()
              sites.reload()
              projects.reload()
            }}
          />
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
  const short = shortfall(bills)
  const add = (
    <Button size="lg" onClick={() => setAdding(true)}>
      <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
      {m.balance_add()}
    </Button>
  )

  return (
    <Page title={m.menu_balance()} description={m.balance_rules()} action={add}>
      <SampleNotice text={m.balance_sample()} />
      {short && (
        <p className="rounded-lg border border-warning/48 bg-warning/8 px-4 py-3 text-sm font-semibold text-warning-foreground">
          {short.overdue
            ? m.balance_overdue({ amount: formatMoney(short.amount, data.currency) })
            : m.balance_short({ date: formatDay(short.on), amount: formatMoney(short.amount, data.currency) })}
        </p>
      )}
      <div className="grid gap-7 md:grid-cols-2">
        <Available wallet={data} />
        <div className={`${surface} flex flex-col gap-5 p-5 sm:p-7`}>
          <AutoPaySwitches
            wallet={data}
            sites={sites.data!}
            projects={projects.data!}
            onChange={() => {
              wallet.reload()
              sites.reload()
              projects.reload()
            }}
          />
          <Next bills={bills} currency={data.currency} />
        </div>
      </div>
      {sent && (
        <p
          ref={sentNote}
          tabIndex={-1}
          className="rounded-md text-sm text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {m.pay_reference_sample()}
        </p>
      )}
      <History wallet={data} />
      <AddMoney
        open={adding}
        wallet={data}
        suggested={short?.amount}
        focusAfterSubmit={sentNote}
        onSubmitted={() => {
          setSent(true)
          wallet.reload()
        }}
        onClose={() => setAdding(false)}
      />
    </Page>
  )
}

function Available({ wallet }: { wallet: Wallet }) {
  const currencies = [...new Set([wallet.currency, ...wallet.entries.map((entry) => entry.currency)])]

  return (
    <dl className={`${surface} flex flex-col justify-center gap-1 p-5 sm:p-7`}>
      <dt className="text-muted-foreground">{m.balance_available()}</dt>
      {currencies.map((currency) => (
        <dd key={currency} className="text-4xl font-bold tabular-nums wrap-anywhere">
          <bdi>{formatMoney(available(wallet, currency), currency)}</bdi>
        </dd>
      ))}
      <dd className="text-sm text-muted-foreground">{m.balance_converted()}</dd>
    </dl>
  )
}

function Next({ bills, currency }: { bills: Bill[]; currency: string }) {
  const next = nextBill(bills)

  return (
    <div className="flex flex-col gap-1 border-t pt-4">
      <h2 className="font-bold">{m.balance_next()}</h2>
      {next ? (
        <>
          <p className="tabular-nums">
            {m.balance_next_estimate({ date: formatDay(next.on), amount: formatMoney(next.amount, currency) })}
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

function describe({ kind, subject = '', period }: Entry) {
  const month = period ? formatMonth(period) : ''
  if (kind === 'deposit') return m.balance_entry_deposit()
  if (kind === 'hosting') return m.balance_entry_hosting({ name: subject, month })
  if (kind === 'extra') return m.balance_entry_extra({ name: subject, month })
  if (kind === 'refund') return m.balance_entry_refund()
  if (kind === 'adjustment') return m.balance_entry_adjustment()
  return subject
}

function History({ wallet }: { wallet: Wallet }) {
  const running = new Map<string, number>()
  const rows = [...wallet.entries]
    .sort((a, b) => a.at.localeCompare(b.at))
    .map((entry) => {
      const after = (running.get(entry.currency) ?? 0) + entry.amount
      running.set(entry.currency, after)
      return { ...entry, after }
    })
    .reverse()
  const head = 'border-b py-2 text-sm font-semibold whitespace-nowrap text-muted-foreground'
  const cell = 'border-b py-3.5 align-top group-last:border-b-0'

  return (
    <Section title={m.balance_history()}>
      {wallet.deposits.map((deposit) => (
        <p key={deposit.pid} className="rounded-lg bg-stage px-3 py-2 text-sm font-semibold text-warning-foreground">
          {m.balance_waiting({
            amount: formatMoney(deposit.amount, deposit.currency),
            reference: deposit.reference,
          })}
        </p>
      ))}
      {!rows.length && (
        <Message icon={Wallet01Icon} title={m.balance_empty()}>
          <p className="text-muted-foreground">{m.balance_empty_text()}</p>
        </Message>
      )}
      {!!rows.length && (
        <table className="w-full border-collapse tabular-nums">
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
