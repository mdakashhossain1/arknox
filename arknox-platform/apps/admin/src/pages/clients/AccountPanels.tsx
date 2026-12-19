import { Activity01Icon, Key01Icon, LockPasswordIcon, MailSend01Icon, UserGroupIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem } from '@/components/ui/menu'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import type { Action } from '../../components/ActionDialog'
import { DataTable } from '../../components/DataTable'
import { EventTable } from '../../components/EventTable'
import { Icon } from '../../components/Icon'
import { PersonAvatar } from '../../components/PersonAvatar'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState, LoadFailure } from '../../components/states'
import { api, type ApiKey, type Member, type OrganizationDetail } from '../../data'
import { formatDate, formatRelative } from '../../format'
import { memberRoleLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'

export function Members({ organization, onAction }: { organization: OrganizationDetail; onAction: (action: Action) => void }) {
  const staff = useStaff()

  const menu = (member: Member) =>
    can(staff.role, 'support_actions') && (
      <RowMenu name={member.name}>
        {!member.verified && (
          <MenuItem
            onClick={() =>
              onAction({
                title: m.resend_verification_title({ name: member.name }),
                description: m.resend_verification_description({ email: member.email }),
                submitLabel: m.resend_verification(),
                done: m.verification_sent({ email: member.email }),
                run: ({ reason }) => api.resendVerification(organization.pid, member.pid, reason),
              })
            }
          >
            <Icon icon={MailSend01Icon} />
            {m.resend_verification()}
          </MenuItem>
        )}
        <MenuItem
          onClick={() =>
            onAction({
              title: m.send_reset_title({ name: member.name }),
              description: m.send_reset_description({ email: member.email }),
              submitLabel: m.send_reset(),
              done: m.reset_sent({ email: member.email }),
              run: ({ reason }) => api.sendPasswordReset(organization.pid, member.pid, reason),
            })
          }
        >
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

export function Keys({ organization, onRevoke }: { organization: OrganizationDetail; onRevoke: (action: Action) => void }) {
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

export function Activity({ pid }: { pid: string }) {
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
