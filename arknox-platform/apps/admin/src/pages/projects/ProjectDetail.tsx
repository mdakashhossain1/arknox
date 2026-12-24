import { CheckmarkCircle02Icon, PauseIcon, PlayIcon, RefreshIcon, Search01Icon } from '@hugeicons/core-free-icons'
import { useState, type ReactNode } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Progress, ProgressIndicator, ProgressTrack } from '@/components/ui/progress'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { EmptyState, LoadFailure } from '../../components/states'
import { ProjectStatusBadge } from '../../components/status'
import { api, type Project, type ProjectStatus } from '../../data'
import { closedStoreBill, ledger } from '../../data/projectMath'
import { formatMoney, formatNumber, formatRate, projectName } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { useTabInView } from '../../useTabInView'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { AmountChanges } from './AmountChanges'
import { Details } from './Details'
import { Messages } from './Messages'
import { Payments } from './Payments'

const tabs = ['payments', 'changes', 'messages', 'details'] as const
const tabLabel = { payments: m.tab_payments, changes: m.tab_amount_changes, messages: m.tab_messages, details: m.tab_details }

export function ProjectDetail() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

function Page() {
  const { pid = '' } = useParams()
  const { data, error, reload } = useLoad(() => api.project(pid), pid)
  usePageTitle(data ? projectName(data) : m.nav_projects())

  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/projects" />}>{m.nav_projects()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>{data ? projectName(data) : '…'}</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )

  if (error) {
    return (
      <>
        {crumbs}
        <Card>
          {error === 'not_found' ? (
            <EmptyState icon={Search01Icon} title={errorText.not_found()} description={m.not_found_hint()}>
              <Button variant="outline" render={<Link to="/projects" />}>
                {m.nav_projects()}
              </Button>
            </EmptyState>
          ) : (
            <LoadFailure error={error} onRetry={reload} />
          )}
        </Card>
      </>
    )
  }

  if (!data || data.pid !== pid) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-4 w-48" />
        <Skeleton className="h-12 w-72" />
        <Skeleton className="h-36 rounded-2xl" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }

  return <Folder project={data} reload={reload} crumbs={crumbs} />
}

function Folder({ project, reload, crumbs }: { project: Project; reload: () => void; crumbs: ReactNode }) {
  const [params, setParams] = useSearchParams()
  const [next, setNext] = useState<ProjectStatus>()
  const tab = tabs.find((value) => value === params.get('tab')) ?? 'payments'
  const tabBar = useTabInView(tab)
  const books = ledger(project)
  const money = (amount: number) => formatMoney(amount, project.currency)
  const count = { payments: undefined, changes: project.changes.length, messages: project.messages.length, details: undefined }

  const stats = [
    { label: m.money_total(), value: books.total, note: m.tax_extra({ rate: formatRate(project.taxRate) }) },
    { label: m.money_paid(), value: books.paid },
    { label: m.money_pending(), value: books.pending, note: books.unscheduled > 0 ? m.money_unscheduled({ amount: money(books.unscheduled) }) : undefined },
    { label: m.instalment_overdue(), value: books.overdue, alert: books.overdue > 0 },
  ]

  const confirm = next && {
    ongoing: { title: project.status === 'on_hold' ? m.project_resume() : m.project_reopen(), text: m.project_resume_hint() },
    on_hold: { title: m.project_hold(), text: m.project_hold_hint() },
    completed: {
      title: m.project_complete(),
      text: books.pending > 0 ? m.project_complete_pending({ amount: money(books.pending) }) : m.project_complete_hint(),
    },
  }[next]

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 flex-col gap-1">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <h1 className="font-semibold text-2xl tracking-tight">{projectName(project)}</h1>
              <ProjectStatusBadge status={project.status} />
            </div>
            <p className="text-muted-foreground text-sm">{project.client.name}</p>
          </div>
          <div className="flex flex-wrap gap-2">
            {project.status === 'ongoing' && (
              <>
                <Button variant="outline" onClick={() => setNext('on_hold')}>
                  <Icon icon={PauseIcon} />
                  {m.project_hold()}
                </Button>
                <Button variant="outline" onClick={() => setNext('completed')}>
                  <Icon icon={CheckmarkCircle02Icon} />
                  {m.project_complete()}
                </Button>
              </>
            )}
            {project.status !== 'ongoing' && (
              // A disabled button takes no pointer, so the reason is on what is around it.
              <span title={closedStoreBill(project) ? m.error_store_order_bill() : undefined}>
                <Button variant="outline" disabled={closedStoreBill(project)} onClick={() => setNext('ongoing')}>
                  <Icon icon={project.status === 'on_hold' ? PlayIcon : RefreshIcon} />
                  {project.status === 'on_hold' ? m.project_resume() : m.project_reopen()}
                </Button>
              </span>
            )}
          </div>
        </div>
      </div>

      <Card className="overflow-hidden">
        <dl className="grid grid-cols-2 gap-px bg-border xl:grid-cols-4">
          {stats.map((stat) => (
            <div key={stat.label} className="flex min-w-0 flex-col gap-1 bg-card p-4 sm:p-5">
              <dt className="text-muted-foreground text-sm">{stat.label}</dt>
              <dd className={`break-words font-semibold text-lg tabular-nums sm:text-2xl ${stat.alert ? 'text-destructive-foreground' : ''}`}>
                <bdi>{money(stat.value)}</bdi>
              </dd>
              {stat.note && <dd className="text-muted-foreground text-xs">{stat.note}</dd>}
            </div>
          ))}
        </dl>
        <Progress value={books.progress} locale={getLocale()} aria-label={m.money_progress()} className="flex-row items-center gap-3 border-t px-4 py-3 sm:px-5">
          <ProgressTrack className="h-2 flex-1">
            <ProgressIndicator />
          </ProgressTrack>
          <span className="text-muted-foreground text-xs tabular-nums">
            {m.money_progress_value({ percent: formatNumber(books.progress) })}
          </span>
        </Progress>
      </Card>

      <Tabs
        value={tab}
        onValueChange={(value) =>
          setParams(
            (current) => {
              const query = new URLSearchParams(current)
              query.set('tab', value as string)
              return query
            },
            { replace: true },
          )
        }
        className="gap-4"
      >
        <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {tabs.map((value) => (
              <TabsTab key={value} value={value}>
                {tabLabel[value]()}
                {!!count[value] && (
                  <Badge variant="secondary" size="sm" className="max-sm:hidden">
                    {formatNumber(count[value])}
                  </Badge>
                )}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        <TabsPanel value="payments">
          <Payments project={project} reload={reload} />
        </TabsPanel>
        <TabsPanel value="changes">
          <AmountChanges project={project} reload={reload} />
        </TabsPanel>
        <TabsPanel value="messages">
          <Messages project={project} reload={reload} />
        </TabsPanel>
        <TabsPanel value="details">
          <Details project={project} reload={reload} />
        </TabsPanel>
      </Tabs>

      {confirm && (
        <FormDialog
          title={confirm.title}
          description={confirm.text}
          submitLabel={confirm.title}
          done={m.saved()}
          onClose={() => setNext(undefined)}
          onSubmit={async () => {
            await api.setProjectStatus(project.pid, next)
            reload()
          }}
        />
      )}
    </>
  )
}
