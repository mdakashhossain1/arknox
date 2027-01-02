import { ArrowRight01Icon, Folder01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState, type ReactNode } from 'react'
import { Link } from 'react-router'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { formatDay, formatMoney, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import { isOverdue, owedByCurrency, totals } from '../projects/totals'
import type { Project, ProjectStatus } from '../projects/types'
import { useSource } from '../projects/useSource'
import { AskActions } from '../shell/EmptyActions'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page, surface } from '../shell/Page'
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
    <Page title={m.menu_projects()} description={m.projects_description({ organization: current!.name })}>
      <p className="-mt-4 text-sm text-muted-foreground">{m.amounts_before_tax()}</p>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="flex flex-col gap-4">
          <Skeleton className="h-28 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-48 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <div className={surface}>
          <EmptyState icon={Folder01Icon} title={m.projects_none()} description={m.projects_none_text()}>
            <AskActions label={m.projects_none_action()} store />
          </EmptyState>
        </div>
      )}
      {!!data?.length && (
        <div className="grid items-start gap-6 xl:grid-cols-[20rem_minmax(0,1fr)]">
          <Owed projects={data} />
          <Tabs value={tab} onValueChange={(value) => setTab(value as ProjectStatus)} className="gap-4">
            <TabsList className="max-w-full text-muted-foreground!">
              {tabs.map(({ status, label }) => (
                <TabsTab key={status} value={status}>
                  {label()}
                  <span className="text-muted-foreground">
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
                    <p className={`${surface} p-6 text-center text-muted-foreground`}>{empty()}</p>
                  )}
                </TabsPanel>
              )
            })}
          </Tabs>
        </div>
      )}
    </Page>
  )
}

function Owed({ projects }: { projects: Project[] }) {
  return (
    <section aria-labelledby="owed" className={`${surface} flex flex-col gap-3 p-5 sm:p-6`}>
      <h2 id="owed" className="font-semibold text-muted-foreground">
        {m.projects_owed()}
      </h2>
      <ul className="flex flex-wrap gap-x-12 gap-y-4 xl:flex-col">
        {owedByCurrency(projects).map(({ currency, pending, overdue }) => (
          <li key={currency} className="flex flex-col gap-1">
            <bdi className="self-start text-3xl font-bold tracking-tight tabular-nums">{formatMoney(pending, currency)}</bdi>
            {overdue > 0 && (
              <span className="text-sm font-semibold text-destructive-foreground">
                {m.projects_owed_overdue({ amount: formatMoney(overdue, currency) })}
              </span>
            )}
          </li>
        ))}
      </ul>
    </section>
  )
}

const columns = 'sm:grid-cols-[1.6fr_1fr_1fr_1fr_1.1fr_1.25rem] sm:items-center sm:gap-3'

function ProjectList({ projects }: { projects: Project[] }) {
  const { current } = usePanel()

  return (
    <div className={`${surface} overflow-hidden`}>
      <div
        aria-hidden="true"
        className={`hidden border-b bg-muted/30 px-6 py-2.5 text-xs font-semibold tracking-wide text-muted-foreground uppercase sm:grid ${columns}`}
      >
        <span>{m.project_column_name()}</span>
        <span className="text-end">{m.project_total()}</span>
        <span className="text-end">{m.project_paid()}</span>
        <span className="text-end">{m.project_pending()}</span>
        <span className="text-end">{m.project_next_due()}</span>
      </div>
      <ul>
        {projects.map((project) => {
          const { total, paid, pending, next } = totals(project)
          return (
            <li key={project.pid} className="border-b last:border-b-0">
              <Link
                to={`/o/${current!.pid}/projects/${project.pid}`}
                className={`grid grid-cols-2 gap-x-4 gap-y-3 px-4 py-4 transition-colors -outline-offset-2! hover:bg-muted/30 sm:px-6 ${columns}`}
              >
                <span className="col-span-2 font-bold wrap-anywhere sm:col-span-1">
                  <bdi>{project.name}</bdi>
                </span>
                <Cell label={m.project_total()}>
                  <bdi>{formatMoney(total, project.currency)}</bdi>
                </Cell>
                <Cell label={m.project_paid()}>
                  <bdi>{formatMoney(paid, project.currency)}</bdi>
                </Cell>
                <Cell label={m.project_pending()}>
                  <bdi className="font-bold">{formatMoney(pending, project.currency)}</bdi>
                </Cell>
                <Cell label={m.project_next_due()}>
                  {next ? (
                    <span className={isOverdue(next) ? 'font-semibold text-destructive-foreground' : ''}>
                      {next.dueOn ? formatDay(next.dueOn) : m.project_no_date()}
                      {isOverdue(next) && <span className="block text-xs">{m.project_overdue()}</span>}
                    </span>
                  ) : (
                    <span className="text-muted-foreground">{m.project_nothing_due()}</span>
                  )}
                </Cell>
                <HugeiconsIcon
                  icon={ArrowRight01Icon}
                  className="hidden size-5 text-muted-foreground sm:block rtl:-scale-x-100"
                  aria-hidden="true"
                />
              </Link>
            </li>
          )
        })}
      </ul>
    </div>
  )
}

function Cell({ label, children }: { label: string; children: ReactNode }) {
  return (
    <span className="flex min-w-0 flex-col items-start tabular-nums sm:items-end sm:text-end">
      <span className="text-xs text-muted-foreground sm:sr-only">{label}</span>
      {children}
    </span>
  )
}
