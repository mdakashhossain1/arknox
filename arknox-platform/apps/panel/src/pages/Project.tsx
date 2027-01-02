import {
  AlertCircleIcon,
  Calendar03Icon,
  CheckmarkCircle02Icon,
  Clock01Icon,
  CustomerSupportIcon,
  HelpCircleIcon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useCallback, useRef, useState, type ReactNode } from 'react'
import { useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Progress } from '@/components/ui/progress'
import { Skeleton } from '@/components/ui/skeleton'
import type { Bill } from '../balance/forecast'
import { useForecast } from '../balance/useForecast'
import { formatDay, formatMoney, formatNumber, formatPercent, formatRate, isolate } from '../format'
import { IdentityNotice } from '../identity/Notice'
import { m } from '../paraglide/messages'
import { paymentsSource } from '../payments/source'
import { ProjectReceiptsArt } from '../projects/ProjectArt'
import { projectsSource } from '../projects/source'
import { isOverdue, taxOn, totals } from '../projects/totals'
import type { Instalment, Project as ProjectData, ProjectStatus } from '../projects/types'
import { useSource } from '../projects/useSource'
import { LoadFailure, NotFound, Page } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { BalanceWill } from './BalanceWill'
import { MethodName } from './MethodName'
import { PayDialog, type PayTarget } from './PayDialog'
import { PaymentTable } from './Payments'

const statusBadge = {
  ongoing: { variant: 'success', label: m.project_status_ongoing },
  on_hold: { variant: 'warning', label: m.project_status_on_hold },
  completed: { variant: 'info', label: m.project_status_completed },
} as const satisfies Record<ProjectStatus, unknown>

export function Project() {
  const { current } = usePanel()
  const { project: pid } = useParams()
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
          <div role="status" aria-label={m.loading()} className="flex flex-col gap-5">
            <Skeleton className="h-32 rounded-xl motion-reduce:animate-none" />
            <div className="grid gap-6 xl:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
              <Skeleton className="h-64 rounded-xl motion-reduce:animate-none" />
              <Skeleton className="h-64 rounded-xl motion-reduce:animate-none" />
            </div>
          </div>
        )}
      </Page>
    )
  }

  const status = statusBadge[project.status]
  const offered = project.status === 'completed' ? { ...project, gateways: [] } : project
  const payable = offered.gateways.length > 0 || bank.data?.on === true
  const { payable: openPayable } = totals(project)

  return (
    <Page
      title={project.name}
      description={m.projects_detail_subtitle()}
      back={back}
      action={
        <div className="flex flex-wrap items-center gap-2.5">
          <Badge variant={status.variant} size="lg">
            {status.label()}
          </Badge>
          {openPayable > 0 && payable && (
            <Button onClick={() => setPaying({})}>{m.pay_balance()}</Button>
          )}
        </div>
      }
    >
      <IdentityNotice />
      <Summary project={project} />
      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
        <Payments project={project} bills={bills} onPay={payable ? (instalment) => setPaying({ instalment }) : undefined} />
        <SidebarActivity project={project} />
      </div>
      <Receipts project={project} />
      {sent && (
        <p
          ref={sentNote}
          tabIndex={-1}
          className="rounded-lg border bg-muted/30 px-4 py-3 text-sm text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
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

function Receipts({ project }: { project: ProjectData }) {
  const { current } = usePanel()
  const load = useCallback((orgPid: string) => paymentsSource.report(orgPid, { project: project.pid }), [project])
  const { data, failed, reload } = useSource(current?.pid, load)
  if (data && data.length === 0) return null

  return (
    <Card className="overflow-hidden">
      <div className="border-b bg-muted/20 px-5 py-3.5 sm:px-6">
        <h2 className="text-base font-semibold">{m.payments_receipts_title()}</h2>
        <p className="text-xs text-muted-foreground sm:text-sm">{m.payments_receipts_text()}</p>
      </div>
      <div className="p-5 sm:p-6">
        {failed ? (
          <LoadFailure message={m.error_generic()} onRetry={reload} />
        ) : !data ? (
          <Skeleton className="h-24 rounded-xl motion-reduce:animate-none" />
        ) : (
          <PaymentTable rows={data} />
        )}
      </div>
    </Card>
  )
}

const RATE_PROVIDER = 'https://www.exchangerate-api.com'

function Summary({ project }: { project: ProjectData }) {
  const { total, paid, pending, overdue, waiting } = totals(project)
  const ratio = total ? paid / total : 0
  const figures = [
    { label: m.project_total(), amount: total },
    { label: m.project_paid(), amount: paid },
    { label: m.project_pending(), amount: pending },
    { label: m.project_overdue(), amount: overdue, alert: overdue > 0 },
  ]
  const progress = m.projects_paid_percent({ percent: formatPercent(ratio) })

  return (
    <Card className="overflow-hidden">
      <dl className="grid grid-cols-2 gap-px bg-border sm:grid-cols-4">
        {figures.map(({ label, amount, alert }) => (
          <div key={label} className="flex min-w-0 flex-col items-start gap-1 bg-card p-4 sm:p-5">
            <dt className="text-xs font-medium text-muted-foreground sm:text-sm">{label}</dt>
            <dd className={`text-xl font-bold tracking-tight tabular-nums wrap-anywhere sm:text-2xl ${alert ? 'text-destructive-foreground' : ''}`}>
              <bdi>{formatMoney(amount, project.currency)}</bdi>
            </dd>
          </div>
        ))}
      </dl>
      <div className="flex flex-col gap-2.5 border-t bg-muted/15 px-5 py-3.5 sm:px-6">
        <Progress value={Math.round(ratio * 100)} className="h-2" aria-label={progress} />
        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-muted-foreground">
          <span className="font-medium text-foreground tabular-nums">{progress}</span>
          <div className="flex flex-wrap items-center gap-3">
            {waiting > 0 && (
              <span className="font-semibold text-warning-foreground">
                {m.payment_waiting_part({ amount: formatMoney(waiting, project.currency) })}
              </span>
            )}
            <span>{m.amounts_before_tax()}</span>
          </div>
        </div>
      </div>
    </Card>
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

  function iconWrap(item: Instalment) {
    if (item.paid) return 'bg-success/12 text-success-foreground'
    if (!openOf(item)) return 'bg-warning/12 text-warning-foreground'
    return isOverdue(item) ? 'bg-destructive/12 text-destructive-foreground' : 'bg-muted text-muted-foreground'
  }

  function note(item: Instalment) {
    if (!item.paid) {
      const waiting = waitingOf(item)
      if (waiting > 0 && waiting < item.amount - item.covered) return m.payment_waiting_part({ amount: money(waiting) })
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

  const rated = ordered.some((item) => !!item.paid?.exchangeRate)

  return (
    <Card className="overflow-hidden">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b bg-muted/20 px-5 py-3.5 sm:px-6">
        <h2 className="flex items-center gap-2 text-base font-semibold">
          <HugeiconsIcon icon={Calendar03Icon} className="size-4.5 text-muted-foreground" aria-hidden="true" />
          {m.projects_schedule_title()}
        </h2>
        <Badge variant="secondary" size="sm" className="tabular-nums">
          {m.projects_schedule_count({ count: formatNumber(ordered.length) })}
        </Badge>
      </div>
      <ul className="divide-y">
        {ordered.map((item) => {
          const overdue = !item.paid && openOf(item) > 0 && isOverdue(item)
          return (
            <Row
              key={item.pid}
              icon={item.paid ? CheckmarkCircle02Icon : overdue ? AlertCircleIcon : Clock01Icon}
              iconWrap={iconWrap(item)}
              tone={tone(item)}
              title={item.title}
              detail={describe(item)}
              note={note(item)}
              badge={
                item.paid ? (
                  <Badge variant="success" size="sm">
                    {m.service_bill_paid()}
                  </Badge>
                ) : overdue ? (
                  <Badge variant="error" size="sm">
                    {m.home_overdue_tag()}
                  </Badge>
                ) : (
                  <Badge variant="secondary" size="sm">
                    {m.projects_upcoming()}
                  </Badge>
                )
              }
              forecast={
                <>
                  {!item.paid && !!item.fromBalance && (
                    <span className="block text-xs text-success-foreground">
                      {m.balance_paid_from({ amount: money(item.fromBalance.amount) })}
                    </span>
                  )}
                  {!item.paid && project.status === 'on_hold' && (
                    <span className="block text-xs text-muted-foreground">{m.balance_on_hold()}</span>
                  )}
                  {!item.paid && item.held && project.status !== 'on_hold' && (
                    <span className="block text-xs text-warning-foreground">{m.payment_held()}</span>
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
          )
        })}
        {unscheduled > 0 && (
          <Row
            icon={HelpCircleIcon}
            iconWrap="bg-muted text-muted-foreground"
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
            iconWrap="bg-warning/12 text-warning-foreground"
            tone="text-warning-foreground"
            title={m.transfer_waiting_title()}
            detail={<MethodName method="bank_transfer" />}
            note={m.payment_transfer_submitted({ amount: money(transfer.amount), reference: transfer.reference })}
            amount={money(transfer.amount)}
          />
        ))}
      </ul>
      {rated && (
        <p className="border-t px-5 py-3 text-xs text-muted-foreground sm:px-6">
          <a href={RATE_PROVIDER} target="_blank" rel="noopener" className="underline underline-offset-4 hover:text-foreground">
            {m.payment_rate_credit()}
          </a>
        </p>
      )}
    </Card>
  )
}

type RowProps = {
  icon: IconSvgElement
  iconWrap: string
  tone: string
  title: string
  detail: ReactNode
  note?: ReactNode
  badge?: ReactNode
  forecast?: ReactNode
  amount: string
  children?: ReactNode
}

function Row({ icon, iconWrap, tone, title, detail, note, badge, forecast, amount, children }: RowProps) {
  return (
    <li className="grid grid-cols-[auto_1fr_auto] items-center gap-x-3 gap-y-2 px-5 py-4 sm:grid-cols-[auto_1fr_auto_auto] sm:gap-x-4 sm:px-6">
      <span className={`grid size-8 shrink-0 place-items-center rounded-full self-start sm:self-center ${iconWrap}`}>
        <HugeiconsIcon icon={icon} className="size-4.5" aria-hidden="true" />
      </span>
      <span className="flex min-w-0 flex-col items-start gap-0.5">
        <span className="flex flex-wrap items-center gap-2">
          <bdi className="text-sm font-semibold wrap-anywhere">{title}</bdi>
          {badge}
        </span>
        <span className={`text-xs ${tone}`}>{detail}</span>
        {note && <span className="text-xs text-muted-foreground wrap-anywhere">{note}</span>}
        {forecast}
      </span>
      <bdi className="justify-self-end text-sm font-bold tabular-nums">{amount}</bdi>
      {children ? <span className="col-start-3 justify-self-end sm:col-start-4">{children}</span> : <span className="hidden sm:block" />}
    </li>
  )
}

function SidebarActivity({ project }: { project: ProjectData }) {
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
    <Card className="flex flex-col gap-5 p-5 sm:p-6">
      <div className="flex flex-col gap-3">
        <h2 className="text-base font-semibold">{m.projects_receipts_activity()}</h2>
        <ProjectReceiptsArt />
      </div>

      <div className="flex flex-col gap-2">
        <h3 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">{m.changes_title()}</h3>
        <ol className="divide-y rounded-lg border">
          {entries.map((entry) => (
            <li key={entry.pid} className="flex items-start justify-between gap-3 px-3.5 py-3">
              <span className="flex min-w-0 flex-col gap-0.5">
                <span className="text-sm font-medium">{entry.title}</span>
                {entry.detail && <span className="text-xs text-muted-foreground wrap-anywhere">{entry.detail}</span>}
                <span className="text-xs text-muted-foreground">{formatDay(entry.at)}</span>
              </span>
              <span className="flex flex-col items-end tabular-nums">
                <bdi className="text-sm font-semibold">{entry.amount}</bdi>
                <span className="text-[0.6875rem] text-muted-foreground">
                  {m.change_total({ amount: formatMoney(entry.total, project.currency) })}
                </span>
              </span>
            </li>
          ))}
        </ol>
      </div>

      <div className="flex items-start gap-2.5 border-t pt-4 text-xs text-muted-foreground">
        <HugeiconsIcon icon={CustomerSupportIcon} className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <p>
          <span className="font-semibold text-foreground">{m.projects_need_help()}</span>{' '}
          {m.projects_need_help_text()}
        </p>
      </div>
    </Card>
  )
}
