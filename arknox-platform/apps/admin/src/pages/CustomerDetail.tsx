import {
  Activity01Icon,
  Key01Icon,
  LockPasswordIcon,
  MailSend01Icon,
  PlayIcon,
  Search01Icon,
  UnavailableIcon,
  UserGroupIcon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../components/ActionDialog'
import { DataTable } from '../components/DataTable'
import { EventTable } from '../components/EventTable'
import { Icon } from '../components/Icon'
import { usePageTitle } from '../usePageTitle'
import { useTabInView } from '../useTabInView'
import { PersonAvatar } from '../components/PersonAvatar'
import { RowMenu } from '../components/RowMenu'
import { EmptyState, LoadFailure } from '../components/states'
import { OrganizationStatusBadge } from '../components/status'
import { api, type ApiKey, type Member, type OrganizationDetail } from '../data'
import { formatDate, formatDateTime, formatNumber, formatRelative } from '../format'
import { errorText, memberRoleLabel } from '../labels'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { useStaff } from '../session'
import { errorCode, useLoad } from '../useLoad'
import { ClientBalancePanel } from './ClientBalance'
import { suspendAction, unsuspendAction } from './organizationActions'

const tabs = ['members', 'keys', 'activity', 'balance'] as const

export function CustomerDetail() {
  const { pid = '' } = useParams()
  const staff = useStaff()
  const { data, error, reload } = useLoad(() => api.organization(pid), pid)
  const [action, setAction] = useState<Action>()
  const [params, setParams] = useSearchParams()
  const billing = can(staff.role, 'billing')
  const tab = tabs.find((value) => value === params.get('tab') && (value !== 'balance' || billing)) ?? 'members'
  usePageTitle(data?.name ?? m.nav_customers())
  const tabBar = useTabInView(tab)

  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/customers" />}>{m.nav_customers()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>{data?.name ?? '…'}</BreadcrumbPage>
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
              <Button variant="outline" render={<Link to="/customers" />}>
                {m.nav_customers()}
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
        <Skeleton className="h-24 rounded-2xl" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }

  const facts = [
    { label: m.column_owner(), value: <bdi dir="ltr">{data.owner.email}</bdi> },
    { label: m.column_created(), value: formatDate(data.createdAt) },
    { label: m.column_members(), value: formatNumber(data.people.length) },
    { label: m.stat_keys(), value: formatNumber(data.activeKeys) },
  ]

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-4">
            <PersonAvatar name={data.name} className="size-12 rounded-xl" />
            <div className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
              <h1 className="font-semibold text-2xl tracking-tight">{data.name}</h1>
              <OrganizationStatusBadge status={data.status} />
            </div>
          </div>
          {can(staff.role, 'suspend') &&
            (data.status === 'active' ? (
              <Button variant="destructive-outline" onClick={() => setAction(suspendAction(data))}>
                <Icon icon={UnavailableIcon} />
                {m.suspend_menu()}
              </Button>
            ) : (
              <Button variant="outline" onClick={() => setAction(unsuspendAction(data))}>
                <Icon icon={PlayIcon} />
                {m.unsuspend_menu()}
              </Button>
            ))}
        </div>
      </div>

      {data.suspension && (
        <Alert variant="error">
          <Icon icon={UnavailableIcon} />
          <AlertTitle>{m.suspended_by({ name: data.suspension.by, date: formatDateTime(data.suspension.at) })}</AlertTitle>
          <AlertDescription dir="auto">{data.suspension.reason}</AlertDescription>
        </Alert>
      )}

      <Card className="overflow-hidden">
        <dl className="grid gap-px bg-border sm:grid-cols-2 xl:grid-cols-4">
          {facts.map((fact) => (
            <div key={fact.label} className="flex min-w-0 flex-col gap-1 bg-card px-5 py-4">
              <dt className="text-muted-foreground text-xs">{fact.label}</dt>
              <dd className="truncate font-semibold text-sm">{fact.value}</dd>
            </div>
          ))}
        </dl>
      </Card>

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
            <TabsTab value="members">
              <Icon icon={UserGroupIcon} />
              {m.column_members()}
              <Badge variant="secondary" size="sm" className="max-sm:hidden">
                {formatNumber(data.people.length)}
              </Badge>
            </TabsTab>
            <TabsTab value="keys">
              <Icon icon={Key01Icon} />
              {m.column_keys()}
              <Badge variant="secondary" size="sm" className="max-sm:hidden">
                {formatNumber(data.keys.length)}
              </Badge>
            </TabsTab>
            <TabsTab value="activity">
              <Icon icon={Activity01Icon} />
              {m.tab_activity()}
            </TabsTab>
            {billing && (
              <TabsTab value="balance">
                <Icon icon={Wallet01Icon} />
                {m.balance_title()}
              </TabsTab>
            )}
          </TabsList>
        </div>
        <TabsPanel value="members">
          <Members organization={data} />
        </TabsPanel>
        <TabsPanel value="keys">
          <Keys organization={data} onRevoke={setAction} />
        </TabsPanel>
        <TabsPanel value="activity">
          <Activity pid={data.pid} />
        </TabsPanel>
        {billing && (
          <TabsPanel value="balance">
            <ClientBalancePanel pid={data.pid} />
          </TabsPanel>
        )}
      </Tabs>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </>
  )
}

function Members({ organization }: { organization: OrganizationDetail }) {
  const staff = useStaff()

  async function send(run: () => Promise<void>, done: string) {
    try {
      await run()
      toastManager.add({ type: 'success', title: done })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  const menu = (member: Member) =>
    can(staff.role, 'support_actions') && (
      <RowMenu name={member.name}>
        {!member.verified && (
          <MenuItem onClick={() => void send(() => api.resendVerification(member.pid), m.verification_sent({ email: member.email }))}>
            <Icon icon={MailSend01Icon} />
            {m.resend_verification()}
          </MenuItem>
        )}
        <MenuItem onClick={() => void send(() => api.sendPasswordReset(member.pid), m.reset_sent({ email: member.email }))}>
          <Icon icon={LockPasswordIcon} />
          {m.send_reset()}
        </MenuItem>
      </RowMenu>
    )

  const who = (member: Member) => (
    <div className="flex min-w-0 items-center gap-3">
      <PersonAvatar name={member.name} />
      <div className="flex min-w-0 flex-col">
        <span className="truncate font-semibold">{member.name}</span>
        <bdi dir="ltr" className="truncate text-muted-foreground text-xs rtl:text-end">
          {member.email}
        </bdi>
      </div>
    </div>
  )

  const verified = (member: Member) => (
    <Badge variant={member.verified ? 'success' : 'warning'}>{member.verified ? m.verified() : m.unverified()}</Badge>
  )
  const lastSignIn = (member: Member) => (member.lastSignInAt ? formatRelative(member.lastSignInAt) : m.never())

  const columns: ColumnDef<Member>[] = [
    { id: 'name', accessorKey: 'name', header: m.name(), cell: ({ row }) => who(row.original) },
    { id: 'role', accessorKey: 'role', header: m.column_role(), cell: ({ row }) => memberRoleLabel[row.original.role]() },
    { id: 'verified', accessorKey: 'verified', header: m.column_email_status(), cell: ({ row }) => verified(row.original) },
    { id: 'lastSignInAt', accessorFn: (row) => row.lastSignInAt ?? '', header: m.column_last_sign_in(), cell: ({ row }) => lastSignIn(row.original) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  return (
    <DataTable
      label={m.column_members()}
      columns={columns}
      rows={organization.people}
      rowId={(row) => row.pid}
      empty={<EmptyState icon={UserGroupIcon} title={m.no_members()} />}
      renderCard={(member) => (
        <div className="flex items-start gap-3">
          <div className="flex min-w-0 flex-1 flex-col gap-2">
            {who(member)}
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
              <span>{memberRoleLabel[member.role]()}</span>
              {verified(member)}
              <span>{lastSignIn(member)}</span>
            </div>
          </div>
          {menu(member)}
        </div>
      )}
    />
  )
}

function Keys({ organization, onRevoke }: { organization: OrganizationDetail; onRevoke: (action: Action) => void }) {
  const staff = useStaff()

  const revoke = (key: ApiKey) =>
    !key.revokedAt &&
    can(staff.role, 'support_actions') && (
      <Button
        variant="destructive-outline"
        size="sm"
        aria-label={m.revoke_key_label({ name: key.name })}
        onClick={() =>
          onRevoke({
            title: m.revoke_title({ name: key.name }),
            description: m.revoke_description({ prefix: key.prefix }),
            submitLabel: m.revoke(),
            destructive: true,
            done: m.revoke_done({ prefix: key.prefix }),
            run: ({ reason }) => api.revokeKey(organization.pid, key.pid, reason),
          })
        }
      >
        {m.revoke()}
      </Button>
    )

  const status = (key: ApiKey) => (
    <Badge variant={key.revokedAt ? 'secondary' : 'success'}>{key.revokedAt ? m.status_revoked() : m.status_active()}</Badge>
  )
  const lastUsed = (key: ApiKey) => (key.lastUsedAt ? formatRelative(key.lastUsedAt) : m.never())
  const prefix = (key: ApiKey) => (
    <bdi dir="ltr" className="rounded-md bg-muted px-1.5 py-0.5 font-mono text-xs">
      {key.prefix}…
    </bdi>
  )

  const columns: ColumnDef<ApiKey>[] = [
    { id: 'name', accessorKey: 'name', header: m.name(), cell: ({ row }) => <span className="font-semibold">{row.original.name}</span> },
    { id: 'prefix', accessorKey: 'prefix', header: m.column_prefix(), enableSorting: false, cell: ({ row }) => prefix(row.original) },
    { id: 'createdAt', accessorKey: 'createdAt', header: m.column_created(), cell: ({ row }) => formatDate(row.original.createdAt) },
    { id: 'lastUsedAt', accessorFn: (row) => row.lastUsedAt ?? '', header: m.column_last_used(), cell: ({ row }) => lastUsed(row.original) },
    { id: 'status', accessorFn: (row) => !!row.revokedAt, header: m.column_status(), cell: ({ row }) => status(row.original) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'text-end' },
      cell: ({ row }) => revoke(row.original),
    },
  ]

  return (
    <DataTable
      label={m.column_keys()}
      columns={columns}
      rows={organization.keys}
      rowId={(row) => row.pid}
      empty={<EmptyState icon={Key01Icon} title={m.no_keys()} description={m.no_keys_hint()} />}
      renderCard={(key) => (
        <div className="flex items-start gap-3">
          <div className="flex min-w-0 flex-1 flex-col gap-2 text-sm">
            <span className="font-semibold">{key.name}</span>
            <span>{prefix(key)}</span>
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
              {status(key)}
              <span>
                {m.column_last_used()}: {lastUsed(key)}
              </span>
            </div>
          </div>
          {revoke(key)}
        </div>
      )}
    />
  )
}

function Activity({ pid }: { pid: string }) {
  const [scope, setScope] = useState<'organization' | 'sign_ins'>('organization')
  const { data, error, loading, reload } = useLoad(() => api.organizationActivity(pid, scope), scope)

  return (
    <div className="flex flex-col gap-3">
      <Tabs value={scope} onValueChange={setScope}>
        <TabsList aria-label={m.tab_activity()}>
          <TabsTab value="organization">{m.activity_organization()}</TabsTab>
          <TabsTab value="sign_ins">{m.activity_sign_ins()}</TabsTab>
        </TabsList>
      </Tabs>
      <EventTable
        label={m.tab_activity()}
        events={loading ? undefined : data}
        failure={error && <LoadFailure error={error} onRetry={reload} />}
        empty={<EmptyState icon={Activity01Icon} title={m.audit_empty()} />}
      />
    </div>
  )
}
