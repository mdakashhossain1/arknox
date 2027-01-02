import {
  AlertCircleIcon,
  ArrowRight01Icon,
  Calendar03Icon,
  CheckmarkCircle02Icon,
  CodeSimpleIcon,
  Folder01Icon,
  Invoice01Icon,
  ShoppingBag02Icon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Progress } from '@/components/ui/progress'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { formatDay, formatMoney, formatNumber, formatPercent } from '../format'
import { m } from '../paraglide/messages'
import { ProjectsOverviewArt } from '../projects/ProjectArt'
import { projectsSource } from '../projects/source'
import { isOverdue, owedByCurrency, totals } from '../projects/totals'
import type { Project, ProjectStatus } from '../projects/types'
import { useSource } from '../projects/useSource'
import { AskActions } from '../shell/EmptyActions'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page } from '../shell/Page'
import { usePanel } from '../shell/panel'

const tabs: { status: ProjectStatus; label: () => string; empty: () => string }[] = [
  { status: 'ongoing', label: m.project_status_ongoing, empty: m.projects_none_ongoing },
  { status: 'on_hold', label: m.project_status_on_hold, empty: m.projects_none_on_hold },
  { status: 'completed', label: m.project_status_completed, empty: m.projects_none_completed },
]

export function Projects() {
  const { current } = usePanel()
  const { data, failed, reload } = useSource(current?.pid, projectsSource.projects)
  const [tab, setTab] = useState<ProjectStatus>('ongoing')

  return (
    <Page
      title={m.menu_projects()}
      description={m.projects_description({ organization: current!.name })}
      action={
        <div className="flex flex-wrap items-center gap-2">
          <Badge variant="outline" size="lg" className="text-muted-foreground">
            {m.amounts_before_tax()}
          </Badge>
          {current && (
            <Button render={<Link to={`/o/${current.pid}/store`} />}>
              <HugeiconsIcon icon={ShoppingBag02Icon} aria-hidden="true" />
              {m.projects_quick_store()}
            </Button>
          )}
        </div>
      }
    >
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
          <Skeleton className="h-72 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-96 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <Card>
          <EmptyState icon={Folder01Icon} title={m.projects_none()} description={m.projects_none_text()}>
            <AskActions label={m.projects_none_action()} store />
          </EmptyState>
        </Card>
      )}
      {!!data?.length && (
        <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
          <Tabs value={tab} onValueChange={(value) => setTab(value as ProjectStatus)} className="gap-4">
            <TabsList className="max-w-full rounded-lg border border-border/70 bg-[#eef0f4] p-1 dark:bg-[#232630]">
              {tabs.map(({ status, label }) => (
                <TabsTab key={status} value={status} size="sm">
                  <span>{label()}</span>
                  <span className="ms-1 text-xs text-muted-foreground tabular-nums">
                    {formatNumber(data.filter((project) => project.status === status).length)}
                  </span>
                </TabsTab>
              ))}
            </TabsList>
            {tabs.map(({ status, empty }) => {
              const listed = data.filter((project) => project.status === status)
              return (
                <TabsPanel key={status} value={status}>
                  {listed.length ? (
                    <ProjectList projects={listed} />
                  ) : (
                    <Card className="p-8 text-center text-sm text-muted-foreground">{empty()}</Card>
                  )}
                </TabsPanel>
              )
            })}
          </Tabs>
          <SummarySidebar projects={data} />
        </div>
      )}
    </Page>
  )
}

function SummarySidebar({ projects }: { projects: Project[] }) {
  const { current } = usePanel()
  const base = `/o/${current!.pid}`
  const owed = owedByCurrency(projects)
  const ongoingCount = projects.filter((p) => p.status === 'ongoing').length

  const nextDates = projects
    .filter((p) => p.status === 'ongoing')
    .map((p) => totals(p).next?.dueOn)
    .filter((d): d is string => !!d)
    .sort()
  const nextDue = nextDates[0]

  return (
    <Card className="overflow-hidden">
      <ProjectsOverviewArt />
      <div className="flex flex-col gap-5 p-5 sm:p-6">
        <div className="flex flex-col gap-1.5">
          <p className="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
            <HugeiconsIcon icon={Folder01Icon} className="size-3.5" aria-hidden="true" />
            {m.projects_owed()}
          </p>
          {owed.length ? (
            <ul className="flex flex-col gap-2">
              {owed.map(({ currency, pending, overdue }) => (
                <li key={currency} className="flex flex-wrap items-center gap-2">
                  <bdi className="text-2xl font-bold tracking-tight tabular-nums sm:text-3xl">
                    {formatMoney(pending, currency)}
                  </bdi>
                  {overdue > 0 && (
                    <Badge variant="error" size="sm">
                      {m.projects_owed_overdue({ amount: formatMoney(overdue, currency) })}
                    </Badge>
                  )}
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-2xl font-bold tracking-tight text-muted-foreground tabular-nums">—</p>
          )}
        </div>

        <dl className="grid grid-cols-2 gap-px overflow-hidden rounded-lg border bg-border">
          <div className="flex flex-col gap-0.5 bg-card p-3">
            <dt className="text-xs text-muted-foreground">{m.projects_ongoing_short()}</dt>
            <dd className="text-lg font-bold tabular-nums">{formatNumber(ongoingCount)}</dd>
          </div>
          <div className="flex flex-col gap-0.5 bg-card p-3">
            <dt className="text-xs text-muted-foreground">{m.projects_next_due_short()}</dt>
            <dd className="text-sm font-bold tabular-nums">{nextDue ? formatDay(nextDue) : '—'}</dd>
          </div>
        </dl>

        <nav aria-label={m.all_tools()} className="flex flex-col divide-y rounded-lg border">
          <QuickLink to={`${base}/balance`} icon={Wallet01Icon} label={m.projects_quick_balance()} />
          <QuickLink to={`${base}/payments`} icon={Invoice01Icon} label={m.projects_quick_payments()} />
          <QuickLink to={`${base}/store`} icon={ShoppingBag02Icon} label={m.projects_quick_store()} />
        </nav>
      </div>
    </Card>
  )
}

function QuickLink({ to, icon, label }: { to: string; icon: typeof Wallet01Icon; label: string }) {
  return (
    <Link
      to={to}
      className="group flex items-center justify-between gap-2 px-3.5 py-2.5 text-sm font-medium text-foreground transition-colors hover:bg-muted/40"
    >
      <span className="flex min-w-0 items-center gap-2.5">
        <HugeiconsIcon icon={icon} className="size-4 shrink-0 text-muted-foreground group-hover:text-primary" aria-hidden="true" />
        <span className="truncate">{label}</span>
      </span>
      <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 shrink-0 text-muted-foreground rtl:-scale-x-100" aria-hidden="true" />
    </Link>
  )
}

const columns = 'lg:grid-cols-[minmax(0,1.9fr)_0.9fr_0.9fr_0.9fr_1.1fr_auto] lg:items-center lg:gap-4'

function ProjectList({ projects }: { projects: Project[] }) {
  const { current } = usePanel()

  return (
    <Card className="overflow-hidden">
      <div
        aria-hidden="true"
        className={`hidden border-b bg-muted/30 px-5 py-2.5 text-xs font-semibold tracking-wide text-muted-foreground uppercase lg:grid ${columns}`}
      >
        <span>{m.project_column_name()}</span>
        <span className="text-end">{m.project_total()}</span>
        <span className="text-end">{m.project_paid()}</span>
        <span className="text-end">{m.project_pending()}</span>
        <span className="text-end">{m.project_next_due()}</span>
        <span className="w-16" />
      </div>
      <ul className="divide-y">
        {projects.map((project) => {
          const { total, paid, pending, next } = totals(project)
          const ratio = total ? paid / total : 0
          const percent = Math.round(ratio * 100)
          const isStoreOrder = !!project.storeOrder
          const overdue = !!next && isOverdue(next)
          const fullyPaid = pending <= 0 && total > 0

          return (
            <li key={project.pid}>
              <Link
                to={`/o/${current!.pid}/projects/${project.pid}`}
                className={`group grid grid-cols-2 gap-x-4 gap-y-3 px-5 py-4 transition-colors -outline-offset-2! hover:bg-muted/30 ${columns}`}
              >
                <div className="col-span-2 flex min-w-0 items-center gap-3 lg:col-span-1">
                  <span
                    className={`grid size-9 shrink-0 place-items-center rounded-lg ${
                      isStoreOrder ? 'bg-muted text-muted-foreground' : 'bg-accent text-primary'
                    }`}
                  >
                    <HugeiconsIcon icon={isStoreOrder ? ShoppingBag02Icon : CodeSimpleIcon} className="size-4.5" aria-hidden="true" />
                  </span>
                  <div className="flex min-w-0 flex-1 flex-col gap-1.5">
                    <bdi className="truncate text-sm font-semibold text-foreground group-hover:text-primary">
                      {project.name}
                    </bdi>
                    <div className="flex items-center gap-2">
                      <Progress value={percent} className="h-1.5 max-w-36 flex-1" aria-label={m.projects_paid_percent({ percent: formatPercent(ratio) })} />
                      <span className="shrink-0 text-[0.6875rem] text-muted-foreground tabular-nums">
                        {m.projects_paid_percent({ percent: formatPercent(ratio) })}
                      </span>
                    </div>
                  </div>
                </div>

                <span className="flex flex-col text-sm tabular-nums lg:items-end lg:text-end">
                  <span className="text-xs text-muted-foreground lg:sr-only">{m.project_total()}</span>
                  <bdi>{formatMoney(total, project.currency)}</bdi>
                </span>

                <span className="flex flex-col text-sm text-muted-foreground tabular-nums lg:items-end lg:text-end">
                  <span className="text-xs lg:sr-only">{m.project_paid()}</span>
                  <bdi>{formatMoney(paid, project.currency)}</bdi>
                </span>

                <span className="flex flex-col text-sm font-semibold tabular-nums lg:items-end lg:text-end">
                  <span className="text-xs font-normal text-muted-foreground lg:sr-only">{m.project_pending()}</span>
                  <bdi>{formatMoney(pending, project.currency)}</bdi>
                </span>

                <div className="flex items-center justify-end lg:justify-end">
                  {fullyPaid ? (
                    <Badge variant="success" size="sm" className="gap-1">
                      <HugeiconsIcon icon={CheckmarkCircle02Icon} className="size-3" aria-hidden="true" />
                      {m.service_bill_paid()}
                    </Badge>
                  ) : next ? (
                    <Badge variant={overdue ? 'error' : 'warning'} size="sm" className="gap-1">
                      <HugeiconsIcon icon={overdue ? AlertCircleIcon : Calendar03Icon} className="size-3" aria-hidden="true" />
                      {next.dueOn ? formatDay(next.dueOn) : m.project_no_date()}
                    </Badge>
                  ) : (
                    <span className="text-xs text-muted-foreground">{m.project_nothing_due()}</span>
                  )}
                </div>

                <span className="hidden items-center justify-end gap-1 text-xs font-semibold text-muted-foreground transition-colors group-hover:text-primary lg:inline-flex">
                  {m.projects_view()}
                  <HugeiconsIcon icon={ArrowRight01Icon} className="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
                </span>
              </Link>
            </li>
          )
        })}
      </ul>
      <div className="border-t bg-muted/20 px-5 py-2.5 text-xs text-muted-foreground">
        {m.projects_showing({ count: formatNumber(projects.length) })}
      </div>
    </Card>
  )
}
