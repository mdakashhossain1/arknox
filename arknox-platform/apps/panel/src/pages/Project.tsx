import { CheckmarkCircle02Icon, Clock01Icon, HelpCircleIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useCallback, useRef, useState, type ReactNode } from 'react'
import { useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Progress } from '@/components/ui/progress'
import { Skeleton } from '@/components/ui/skeleton'
import type { Bill } from '../balance/forecast'
import { useForecast } from '../balance/useForecast'
import { formatDay, formatMoney, formatPercent, formatRate, isolate } from '../format'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import { isOverdue, taxOn, totals } from '../projects/totals'
import type { Instalment, Project as ProjectData, ProjectStatus } from '../projects/types'
import { useSource } from '../projects/useSource'
import { LoadFailure, NotFound, Page, Section, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { BalanceWill } from './BalanceWill'
import { PayDialog, type PayTarget } from './PayDialog'
import { IdentityNotice } from '../identity/Notice'
import { MethodName } from './MethodName'
import { PaymentTable } from './Payments'
import { paymentsSource } from '../payments/source'

const statusBadge = {
  ongoing: { variant: 'info', label: m.project_status_ongoing },
  on_hold: { variant: 'warning', label: m.project_status_on_hold },
  completed: { variant: 'success', label: m.project_status_completed },
} as const satisfies Record<ProjectStatus, unknown>

export function Project() {
  const { current } = usePanel()
  const { project: pid } = useParams()
  // The bills come from the same projects as the page, so a bill just paid leaves both at once.
  const { projects, bills, reload, moneyMoved } = useForecast()
  const { data, failed } = projects
  const bank = useSource(current?.pid, projectsSource.bankAccount)
  const project = data?.find((item) => item.pid === pid)
  const back = { to: `/o/${current!.pid}/projects`, label: m.menu_projects() }
  const [paying, setPaying] = useState<PayTarget>()
  const [sent, setSent] = useState(false)
  const sentNote = useRef<HTMLParagraphElement>(null)

  if (data && !project) return <NotFound />

  if (!project) {
    return (
      <Page title={m.menu_projects()} back={back}>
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

  const status = statusBadge[project.status]
  // A completed project takes no online payment; a transfer may still settle what is left.
  const offered = project.status === 'completed' ? { ...project, gateways: [] } : project
  // Paying online or by transfer appears only once one of them is offered.
  const payable = offered.gateways.length > 0 || bank.data?.on === true

  return (
    <Page
      title={project.name}
      back={back}
      action={
        <Badge variant={status.variant} size="lg">
          {status.label()}
        </Badge>
      }
    >
      <IdentityNotice />
      <Summary project={project} onPay={payable ? () => setPaying({}) : undefined} />
      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <Payments project={project} bills={bills} onPay={payable ? (instalment) => setPaying({ instalment }) : undefined} />
        <AmountChanges project={project} />
      </div>
      <Receipts project={project} />
      {sent && (
        <p
          ref={sentNote}
          tabIndex={-1}
          className="rounded-md text-sm text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {m.pay_transfer_sent()}
        </p>
      )}
      <PayDialog
        target={paying}
        project={offered}
        focusAfterSubmit={sentNote}
        onSubmitted={() => {
          setSent(true)
          moneyMoved()
        }}
        onPaid={moneyMoved}
        onClose={() => setPaying(undefined)}
      />
    </Page>
  )
}

/** The project's payments with their receipts to download; read again whenever the project changes. */
function Receipts({ project }: { project: ProjectData }) {
  const { current } = usePanel()
  // A new loader for every new copy of the project, so a payment just made shows up.
  const load = useCallback((orgPid: string) => paymentsSource.report(orgPid, { project: project.pid }), [project])
  const { data, failed, reload } = useSource(current?.pid, load)
  if (data && data.length === 0) return null

  return (
    <Section title={m.payments_receipts_title()} description={m.payments_receipts_text()}>
      {failed ? (
        <LoadFailure message={m.error_generic()} onRetry={reload} />
      ) : !data ? (
        <Skeleton className="h-24 rounded-xl motion-reduce:animate-none" />
      ) : (
        <PaymentTable rows={data} />
      )}
    </Section>
  )
}

/** The exchange rate provider, credited as its terms require. */
const RATE_PROVIDER = 'https://www.exchangerate-api.com'

function Summary({ project, onPay }: { project: ProjectData; onPay?: () => void }) {
  const { total, paid, pending, overdue, waiting, payable } = totals(project)
  const ratio = total ? paid / total : 0
  const figures = [
    { label: m.project_total(), amount: total },
    { label: m.project_paid(), amount: paid },
    { label: m.project_pending(), amount: pending },
    { label: m.project_overdue(), amount: overdue, alert: overdue > 0 },
  ]
  const progress = m.project_progress({ percent: formatPercent(ratio) })

  return (
    <div className={`${surface} overflow-hidden`}>
      <dl className="grid grid-cols-2 gap-px bg-border sm:grid-cols-4">
        {figures.map(({ label, amount, alert }) => (
          <div key={label} className="flex min-w-0 flex-col items-start gap-0.5 bg-card p-4 sm:p-5">
            <dt className="text-xs font-medium text-muted-foreground sm:text-sm">{label}</dt>
            <dd className={`text-xl font-bold tabular-nums wrap-anywhere ${alert ? 'text-destructive-foreground' : ''}`}>
              <bdi>{formatMoney(amount, project.currency)}</bdi>
            </dd>
          </div>
        ))}
      </dl>
      <div className="flex flex-col gap-3 border-t p-5 sm:p-6">
      <div className="flex flex-col gap-2">
        <Progress value={Math.round(ratio * 100)} aria-label={progress} />
        <p className="text-sm text-muted-foreground">{progress}</p>
      </div>
      <p className="text-sm text-muted-foreground">{m.amounts_before_tax()}</p>
      {waiting > 0 && (
        <p className="text-sm font-semibold text-warning-foreground">
          {m.payment_waiting_part({ amount: formatMoney(waiting, project.currency) })}
        </p>
      )}
      {payable > 0 && onPay && (
        <Button size="lg" className="self-start" onClick={onPay}>
          {m.pay_balance()}
        </Button>
      )}
      </div>
    </div>
  )
}

type PaymentsProps = { project: ProjectData; bills?: Bill[]; onPay?: (instalment: Instalment) => void }

function Payments({ project, bills, onPay }: PaymentsProps) {
  const { ordered, unscheduled, dues } = totals(project)
  const money = (amount: number) => formatMoney(amount, project.currency)
  const openOf = (item: Instalment) => dues.find((due) => due.pid === item.pid)?.open ?? 0
  const waitingOf = (item: Instalment) => dues.find((due) => due.pid === item.pid)?.waiting ?? 0
  const extra = project.transfers
    .flatMap((transfer) => transfer.parts)
    .reduce((sum, part) => (part.instalmentPid ? sum : sum + part.amount), 0)

  function describe(item: Instalment) {
    if (item.paid) {
      return (
        <>
          {m.payment_paid_on({ date: formatDay(item.paid.at) })} · <MethodName method={item.paid.method} />
        </>
      )
    }
    if (!item.dueOn) return m.project_no_date()
    const date = formatDay(item.dueOn)
    if (!openOf(item)) return m.payment_waiting({ date })
    return isOverdue(item) ? m.payment_overdue_since({ date }) : m.payment_due_on({ date })
  }

  function tone(item: Instalment) {
    if (item.paid) return 'text-success-foreground'
    if (!openOf(item)) return 'text-warning-foreground'
    return isOverdue(item) ? 'text-destructive-foreground' : 'text-muted-foreground'
  }

  function note(item: Instalment) {
    if (!item.paid) {
      const waiting = waitingOf(item)
      if (waiting > 0 && waiting < item.amount - item.covered) return m.payment_waiting_part({ amount: money(waiting) })
      // Money paid other than from the balance, such as a part paid in cash.
      const elsewhere = item.covered - (item.fromBalance?.amount ?? 0)
      return elsewhere > 0 ? m.payment_paid_so_far({ amount: money(elsewhere) }) : undefined
    }
    const { charged, exchangeRate } = item.paid
    if (charged.currency === project.currency && charged.amount === item.amount) return
    const amounts = m.payment_charged({
      charged: formatMoney(charged.amount, charged.currency),
      credited: money(item.amount),
    })
    if (!exchangeRate) return amounts
    const rate = isolate(m.payment_rate({ from: project.currency, rate: formatRate(exchangeRate), to: charged.currency }))
    return `${amounts} · ${rate}`
  }

  // The rate provider's terms ask for a visible credit wherever one of its rates is shown.
  const rated = ordered.some((item) => !!item.paid?.exchangeRate)

  return (
    <Section title={m.payments_title()}>
      <ul className="-my-1 flex flex-col">
        {ordered.map((item) => (
          <Row
            key={item.pid}
            icon={item.paid ? CheckmarkCircle02Icon : Clock01Icon}
            tone={tone(item)}
            title={item.title}
            detail={describe(item)}
            note={note(item)}
            forecast={
              <>
                {!item.paid && !!item.fromBalance && (
                  <span className="block text-sm text-success-foreground">
                    {m.balance_paid_from({ amount: money(item.fromBalance.amount) })}
                  </span>
                )}
                {!item.paid && project.status === 'on_hold' && (
                  <span className="block text-sm text-muted-foreground">{m.balance_on_hold()}</span>
                )}
                {!item.paid && item.held && project.status !== 'on_hold' && (
                  <span className="block text-sm text-warning-foreground">{m.payment_held()}</span>
                )}
                {!item.paid && <BalanceWill bill={bills?.find((bill) => bill.key === item.pid)} />}
              </>
            }
            amount={money(item.amount)}
          >
            {openOf(item) > 0 && onPay && (
              <Button size="sm" aria-label={m.pay_named({ name: item.title })} onClick={() => onPay(item)}>
                {m.pay()}
              </Button>
            )}
          </Row>
        ))}
        {unscheduled > 0 && (
          <Row
            icon={HelpCircleIcon}
            tone="text-muted-foreground"
            title={m.payment_unscheduled()}
            detail={m.payment_unscheduled_text()}
            note={
              extra > 0
                ? m.payment_waiting_balance({ amount: money(extra + taxOn(extra, project.taxBasisPoints)) })
                : undefined
            }
            amount={money(unscheduled)}
          />
        )}
        {project.transfers.map((transfer) => (
          <Row
            key={transfer.pid}
            icon={Clock01Icon}
            tone="text-warning-foreground"
            title={m.transfer_waiting_title()}
            detail={<MethodName method="bank_transfer" />}
            note={m.payment_transfer_submitted({ amount: money(transfer.amount), reference: transfer.reference })}
            amount={money(transfer.amount)}
          />
        ))}
      </ul>
      {rated && (
        <p className="mt-3 text-xs text-muted-foreground">
          <a href={RATE_PROVIDER} target="_blank" rel="noopener" className="underline underline-offset-4 hover:text-foreground">
            {m.payment_rate_credit()}
          </a>
        </p>
      )}
    </Section>
  )
}

type RowProps = {
  icon: IconSvgElement
  tone: string
  title: string
  detail: ReactNode
  note?: ReactNode
  forecast?: ReactNode
  amount: string
  children?: ReactNode
}

function Row({ icon, tone, title, detail, note, forecast, amount, children }: RowProps) {
  return (
    <li className="grid grid-cols-[auto_1fr_auto] items-center gap-x-3 gap-y-2 border-b py-3.5 last:border-b-0 sm:grid-cols-[auto_1fr_auto_6.5rem] sm:gap-x-4">
      <HugeiconsIcon icon={icon} className={`size-5.5 self-start sm:self-center ${tone}`} aria-hidden="true" />
      <span className="flex min-w-0 flex-col items-start">
        <bdi className="font-semibold wrap-anywhere">{title}</bdi>
        <span className={`text-sm ${tone}`}>{detail}</span>
        {note && <span className="text-sm text-muted-foreground wrap-anywhere">{note}</span>}
        {forecast}
      </span>
      <bdi className="justify-self-end font-bold tabular-nums">{amount}</bdi>
      {children && <span className="col-start-3 justify-self-end sm:col-start-4">{children}</span>}
    </li>
  )
}

function AmountChanges({ project }: { project: ProjectData }) {
  const totalAfter = (count: number) =>
    project.changes.slice(0, count).reduce((total, change) => total + change.delta, project.initialAmount)
  const entries = [
    {
      pid: project.pid,
      at: project.agreedAt,
      title: m.change_agreed(),
      detail: '',
      amount: formatMoney(project.initialAmount, project.currency),
      total: project.initialAmount,
    },
    ...project.changes.map((change, index) => ({
      pid: change.pid,
      at: change.at,
      title: change.delta < 0 ? m.change_removed() : m.change_added(),
      detail: change.reason,
      amount: formatMoney(change.delta, project.currency, 'always'),
      total: totalAfter(index + 1),
    })),
  ]

  return (
    <Section title={m.changes_title()}>
      <ol className="-my-1 flex flex-col">
        {entries.map((entry) => (
          <li key={entry.pid} className="flex items-start justify-between gap-4 border-b py-3.5 last:border-b-0">
            <span className="flex min-w-0 flex-col">
              <span className="font-semibold">{entry.title}</span>
              {entry.detail && <span className="text-sm wrap-anywhere">{entry.detail}</span>}
              <span className="text-sm text-muted-foreground">{formatDay(entry.at)}</span>
            </span>
            <span className="flex flex-col items-end tabular-nums">
              <bdi className="font-bold">{entry.amount}</bdi>
              <span className="text-sm text-muted-foreground">
                {m.change_total({ amount: formatMoney(entry.total, project.currency) })}
              </span>
            </span>
          </li>
        ))}
      </ol>
    </Section>
  )
}
