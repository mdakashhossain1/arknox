import { Add01Icon, Folder01Icon, Search01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef, SortingState } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { PageHeader } from '../../components/PageHeader'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState, LoadFailure } from '../../components/states'
import { api, projectStatuses, type ProjectSortKey, type ProjectSummary } from '../../data'
import { formatDueDate, formatMoney, formatNumber } from '../../format'
import { projectStatusLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { NewProject } from './NewProject'

const pageSize = 10
const sortKeys: ProjectSortKey[] = ['name', 'client', 'total', 'paid', 'pending', 'nextDue']
const emptyTitle = { ongoing: m.projects_empty_ongoing, on_hold: m.projects_empty_on_hold, completed: m.projects_empty_completed }

export function Projects() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <List /> : <NotFound />
}

function Money({ amount, currency }: { amount: number; currency: string }) {
  return <bdi className="tabular-nums">{formatMoney(amount, currency)}</bdi>
}

function NameCell({ project }: { project: ProjectSummary }) {
  return (
    <Link to={`/projects/${project.pid}`} className="truncate font-semibold hover:underline">
      {project.name}
    </Link>
  )
}

function Pending({ project }: { project: ProjectSummary }) {
  return (
    <span className="flex flex-wrap items-center gap-2">
      <Money amount={project.pending} currency={project.currency} />
      {project.overdue > 0 && (
        <Badge size="sm" variant="error">
          {m.instalment_overdue()}
        </Badge>
      )}
    </span>
  )
}

function List() {
  usePageTitle(m.nav_projects())
  const navigate = useNavigate()
  const [params, setParams] = useSearchParams()
  const [creating, setCreating] = useState(false)

  const status = projectStatuses.find((value) => value === params.get('status')) ?? 'ongoing'
  const search = params.get('q') ?? ''
  const sort = sortKeys.find((value) => value === params.get('sort')) ?? 'nextDue'
  const descending = params.get('dir') === 'desc'
  const page = Math.max(1, Number(params.get('page')) || 1)
  const query = { status, search, sort, descending, page, pageSize }
  const { data, error, loading, reload } = useLoad(() => api.projects(query), JSON.stringify(query))

  function update(changes: Record<string, string | undefined>) {
    setParams(
      (current) => {
        const next = new URLSearchParams(current)
        for (const [key, value] of Object.entries({ page: undefined, ...changes })) {
          if (value) next.set(key, value)
          else next.delete(key)
        }
        return next
      },
      { replace: true },
    )
  }

  const sorting: SortingState = [{ id: sort, desc: descending }]
  const due = (project: ProjectSummary) => (project.nextDue ? formatDueDate(project.nextDue) : '—')

  const columns: ColumnDef<ProjectSummary>[] = [
    { id: 'name', accessorKey: 'name', header: m.column_project(), cell: ({ row }) => <NameCell project={row.original} /> },
    { id: 'client', accessorKey: 'client', header: m.column_client(), cell: ({ row }) => <span className="text-muted-foreground">{row.original.client}</span> },
    { id: 'total', accessorKey: 'total', header: m.money_total(), cell: ({ row }) => <Money amount={row.original.total} currency={row.original.currency} /> },
    { id: 'paid', accessorKey: 'paid', header: m.money_paid(), cell: ({ row }) => <Money amount={row.original.paid} currency={row.original.currency} /> },
    { id: 'pending', accessorKey: 'pending', header: m.money_pending(), cell: ({ row }) => <Pending project={row.original} /> },
    { id: 'nextDue', accessorFn: (row) => row.nextDue ?? '', header: m.column_next_due(), cell: ({ row }) => due(row.original) },
  ]

  const newButton = (
    <Button onClick={() => setCreating(true)}>
      <Icon icon={Add01Icon} />
      {m.project_new()}
    </Button>
  )

  return (
    <>
      <PageHeader title={m.nav_projects()} description={m.projects_description()}>
        {newButton}
      </PageHeader>
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <Tabs value={status} onValueChange={(value) => update({ status: value === 'ongoing' ? undefined : (value as string) })}>
            <TabsList>
              {projectStatuses.map((value) => (
                <TabsTab key={value} value={value}>
                  {projectStatusLabel[value]()}
                  {data && (
                    <Badge size="sm" variant="secondary">
                      {formatNumber(data.counts[value])}
                    </Badge>
                  )}
                </TabsTab>
              ))}
            </TabsList>
          </Tabs>
          <SearchInput className="w-full sm:max-w-xs" placeholder={m.projects_search()} value={search} onChange={(value) => update({ q: value })} />
        </div>
        <DataTable
          label={m.nav_projects()}
          columns={columns}
          rows={loading && !data ? undefined : data?.items}
          rowId={(row) => row.pid}
          onOpen={(row) => void navigate(`/projects/${row.pid}`)}
          sorting={sorting}
          onSortingChange={([next]) => next && update({ sort: next.id, dir: next.desc ? 'desc' : undefined })}
          paging={{ page, pageSize, total: data?.total ?? 0, onPageChange: (next) => update({ page: String(next) }) }}
          failure={error && <LoadFailure error={error} onRetry={reload} />}
          empty={
            search ? (
              <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
                <Button variant="outline" onClick={() => update({ q: undefined })}>
                  {m.clear_search()}
                </Button>
              </EmptyState>
            ) : (
              <EmptyState icon={Folder01Icon} title={emptyTitle[status]()} description={m.projects_empty_hint()}>
                {newButton}
              </EmptyState>
            )
          }
          renderCard={(project) => (
            <div className="flex flex-col gap-3">
              <div className="flex min-w-0 flex-col">
                <NameCell project={project} />
                <span className="truncate text-muted-foreground text-xs">{project.client}</span>
              </div>
              <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
                {[
                  { label: m.money_total(), value: <Money amount={project.total} currency={project.currency} /> },
                  { label: m.money_paid(), value: <Money amount={project.paid} currency={project.currency} /> },
                  { label: m.money_pending(), value: <Pending project={project} /> },
                  { label: m.column_next_due(), value: due(project) },
                ].map(({ label, value }) => (
                  <div key={label} className="flex flex-col gap-0.5">
                    <dt className="text-muted-foreground text-xs">{label}</dt>
                    <dd>{value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          )}
        />
      </div>
      {creating && <NewProject onClose={() => setCreating(false)} />}
    </>
  )
}
