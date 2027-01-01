import {
  Activity01Icon,
  CloudServerIcon,
  Edit02Icon,
  Folder01Icon,
  InformationCircleIcon,
  Invoice01Icon,
  Key01Icon,
  PlayIcon,
  Search01Icon,
  SecurityCheckIcon,
  UnavailableIcon,
  UserGroupIcon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import type { ReactNode } from 'react'
import { useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { Icon } from '../../components/Icon'
import { PersonAvatar } from '../../components/PersonAvatar'
import { EmptyState, LoadFailure } from '../../components/states'
import { OrganizationStatusBadge, ProjectStatusBadge } from '../../components/status'
import { api, type OrganizationDetail, type SalesClient } from '../../data'
import { formatCountry, formatDate, formatDateTime, formatMoney, formatNumber, formatState, projectName } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { useTabInView } from '../../useTabInView'
import { ClientBalancePanel } from '../ClientBalance'
import { suspendAction, unsuspendAction } from '../organizationActions'
import { ClientHosting } from '../hosting/ClientHosting'
import { ClientKyc } from '../kyc/ClientKyc'
import { QuotationTable } from '../sales/QuotationTable'
import { Activity, Keys, Members } from './AccountPanels'
import { ClientDialog } from './ClientDialog'

export function ClientDetail() {
  const { pid = '' } = useParams()
  const staff = useStaff()
  const client = useLoad(() => api.salesClient(pid), pid)
  // Members, keys and activity exist only for a client with an account; if they cannot
  // load, the page still opens with its other tabs.
  const account = useLoad(
    () =>
      api
        .salesClient(pid)
        .then((found) => (found.account ? api.organization(pid) : undefined))
        .catch(() => undefined)
        .then((organization) => ({ pid, organization })),
    pid,
  )
  usePageTitle(client.data?.legalName ?? m.nav_clients())

  const error = client.error ?? account.error
  const reload = () => {
    client.reload()
    account.reload()
  }
  const data = client.data?.pid === pid ? client.data : undefined
  // While an action reloads the page, it keeps showing what it has, with the open dialog.
  const loaded = account.data?.pid === pid ? account.data : undefined
  const ready = !!data && (!data.account || !!loaded)

  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/clients" />}>{m.nav_clients()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>
            <bdi>{data?.legalName ?? '…'}</bdi>
          </BreadcrumbPage>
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
              <Button variant="outline" render={<Link to="/clients" />}>
                {m.nav_clients()}
              </Button>
            </EmptyState>
          ) : (
            <LoadFailure error={error} onRetry={reload} />
          )}
        </Card>
      </>
    )
  }

  if (!ready) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-4 w-48" />
        <Skeleton className="h-12 w-72" />
        <Skeleton className="h-10 rounded-xl" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }

  return <Page client={data} organization={loaded?.organization} crumbs={crumbs} billing={can(staff.role, 'billing')} reload={reload} />
}

type PageProps = {
  client: SalesClient
  organization?: OrganizationDetail
  crumbs: ReactNode
  billing: boolean
  reload: () => void
}

function Page({ client, organization, crumbs, billing, reload }: PageProps) {
  const staff = useStaff()
  const [action, setAction] = useState<Action>()
  const [editing, setEditing] = useState(false)
  const [params, setParams] = useSearchParams()
  const tabs = [
    { id: 'overview', label: m.client_tab_overview(), icon: InformationCircleIcon, show: true },
    { id: 'quotations', label: m.sales_tab_quotations(), icon: Invoice01Icon, show: billing },
    { id: 'projects', label: m.nav_projects(), icon: Folder01Icon, show: billing },
    { id: 'members', label: m.column_members(), icon: UserGroupIcon, show: !!organization, count: organization?.people.length },
    { id: 'keys', label: m.column_keys(), icon: Key01Icon, show: !!organization, count: organization?.keys.length },
    { id: 'activity', label: m.tab_activity(), icon: Activity01Icon, show: !!organization },
    { id: 'hosting', label: m.nav_hosting(), icon: CloudServerIcon, show: billing },
    { id: 'identity', label: m.kyc_tab(), icon: SecurityCheckIcon, show: !!organization },
    { id: 'balance', label: m.balance_title(), icon: Wallet01Icon, show: billing },
  ].filter((item) => item.show)
  const tab = tabs.find((item) => item.id === params.get('tab'))?.id ?? 'overview'
  const tabBar = useTabInView(tab)

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-4">
            <PersonAvatar name={client.legalName} className="size-12 rounded-xl" />
            <div className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
              <h1 className="font-semibold text-2xl tracking-tight">
                <bdi>{client.legalName}</bdi>
              </h1>
              {organization ? (
                <OrganizationStatusBadge status={organization.status} />
              ) : (
                !client.account && <Badge variant="secondary">{m.client_no_account()}</Badge>
              )}
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            {billing && (
              <Button variant="outline" render={<Link to={`/sales/quotations/new?client=${client.pid}`} />}>
                <Icon icon={Invoice01Icon} />
                {m.quote_new()}
              </Button>
            )}
            {organization &&
              can(staff.role, 'suspend') &&
              (organization.status === 'active' ? (
                <Button variant="destructive-outline" onClick={() => setAction(suspendAction(organization))}>
                  <Icon icon={UnavailableIcon} />
                  {m.suspend_menu()}
                </Button>
              ) : (
                <Button variant="outline" onClick={() => setAction(unsuspendAction(organization))}>
                  <Icon icon={PlayIcon} />
                  {m.unsuspend_menu()}
                </Button>
              ))}
          </div>
        </div>
      </div>

      {organization?.suspension && (
        <Alert variant="error">
          <Icon icon={UnavailableIcon} />
          <AlertTitle>{m.suspended_by({ name: organization.suspension.by, date: formatDateTime(organization.suspension.at) })}</AlertTitle>
          <AlertDescription dir="auto">{organization.suspension.reason}</AlertDescription>
        </Alert>
      )}

      <Tabs
        value={tab}
        onValueChange={(value) =>
          setParams(
            (current) => {
              const next = new URLSearchParams(current)
              next.set('tab', value as string)
              return next
            },
            { replace: true },
          )
        }
        className="gap-4"
      >
        <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {tabs.map((item) => (
              <TabsTab key={item.id} value={item.id}>
                <Icon icon={item.icon} />
                {item.label}
                {item.count !== undefined && (
                  <Badge variant="secondary" size="sm" className="max-sm:hidden">
                    {formatNumber(item.count)}
                  </Badge>
                )}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        <TabsPanel value="overview">
          <Overview client={client} organization={organization} onEdit={billing ? () => setEditing(true) : undefined} />
        </TabsPanel>
        {billing && (
          <TabsPanel value="quotations">
            <QuotationTable clientPid={client.pid} />
          </TabsPanel>
        )}
        {billing && (
          <TabsPanel value="projects">
            <ClientProjects pid={client.pid} />
          </TabsPanel>
        )}
        {organization && (
          <>
            <TabsPanel value="members">
              <Members organization={organization} onAction={setAction} />
            </TabsPanel>
            <TabsPanel value="keys">
              <Keys organization={organization} onRevoke={setAction} />
            </TabsPanel>
            <TabsPanel value="activity">
              <Activity pid={client.pid} />
            </TabsPanel>
          </>
        )}
        {billing && (
          <TabsPanel value="hosting">
            <ClientHosting client={{ pid: client.pid, name: client.legalName, email: client.email, customer: true }} canEdit={can(staff.role, 'manage_settings')} />
          </TabsPanel>
        )}
        {!!organization && (
          <TabsPanel value="identity">
            <ClientKyc pid={client.pid} canRun={billing} />
          </TabsPanel>
        )}
        {billing && (
          <TabsPanel value="balance">
            <ClientBalancePanel pid={client.pid} />
          </TabsPanel>
        )}
      </Tabs>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
      {editing && <ClientDialog client={client} onClose={() => setEditing(false)} onSaved={reload} />}
    </>
  )
}

function Overview({ client, organization, onEdit }: { client: SalesClient; organization?: OrganizationDetail; onEdit?: () => void }) {
  const facts: { label: string; value: ReactNode }[] = [
    { label: m.client_contact_name(), value: client.contactName && <bdi>{client.contactName}</bdi> },
    { label: m.email(), value: client.email && <bdi dir="ltr">{client.email}</bdi> },
    { label: m.phone(), value: client.phone && <bdi dir="ltr">{client.phone}</bdi> },
    { label: m.country(), value: client.country && formatCountry(client.country) },
    { label: m.state(), value: client.state && <bdi>{formatState(client.state)}</bdi> },
    { label: client.country === 'IN' ? m.gstin() : m.tax_id(), value: client.taxId && <bdi dir="ltr">{client.taxId}</bdi> },
    { label: m.address(), value: client.address && <bdi>{client.address}</bdi> },
    ...(organization
      ? [
          { label: m.column_created(), value: formatDate(organization.createdAt) },
          { label: m.stat_keys(), value: formatNumber(organization.activeKeys) },
        ]
      : []),
  ]

  return (
    <div className="flex flex-col gap-3">
      {onEdit && (
        <Button variant="outline" size="sm" className="self-end" onClick={onEdit}>
          <Icon icon={Edit02Icon} />
          {m.client_edit()}
        </Button>
      )}
      <Card className="overflow-hidden">
        <dl className="grid gap-px bg-border sm:grid-cols-2 xl:grid-cols-3">
          {facts.map((fact) => (
            <div key={fact.label} className="flex min-w-0 flex-col gap-1 bg-card px-5 py-4">
              <dt className="text-muted-foreground text-xs">{fact.label}</dt>
              <dd className="break-words font-semibold text-sm">{fact.value || '—'}</dd>
            </div>
          ))}
          <div className="bg-card sm:col-span-full" />
        </dl>
      </Card>
    </div>
  )
}

function ClientProjects({ pid }: { pid: string }) {
  const { data, error, reload } = useLoad(() => api.clientProjects(pid), pid)

  if (error) {
    return (
      <Card>
        <LoadFailure error={error} onRetry={reload} />
      </Card>
    )
  }
  if (!data) return <Skeleton className="h-40 rounded-2xl" />
  if (!data.length) {
    return (
      <Card>
        <EmptyState icon={Folder01Icon} title={m.client_no_projects()} description={m.client_no_projects_hint()} />
      </Card>
    )
  }
  return (
    <Card>
      <ul className="divide-y">
        {data.map((project) => (
          <li key={project.pid} className="flex flex-wrap items-center justify-between gap-2 px-5 py-3">
            <Link to={`/projects/${project.pid}`} className="min-w-0 truncate font-semibold hover:underline">
              <bdi>{projectName(project)}</bdi>
            </Link>
            <span className="flex items-center gap-3 text-sm">
              <bdi className="tabular-nums">{formatMoney(project.total, project.currency)}</bdi>
              <ProjectStatusBadge status={project.status} />
            </span>
          </li>
        ))}
      </ul>
    </Card>
  )
}
