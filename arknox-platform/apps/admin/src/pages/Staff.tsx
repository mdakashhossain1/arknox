import {
  Cancel01Icon,
  MailSend01Icon,
  SmartPhone01Icon,
  UnavailableIcon,
  UserAdd01Icon,
  UserCheck01Icon,
  UserGroupIcon,
  UserShield01Icon,
  UserSwitchIcon,
} from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, Navigate, useNavigate, useParams, useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardFrame } from '@/components/ui/card'
import { Drawer, DrawerDescription, DrawerHeader, DrawerPanel, DrawerPopup, DrawerTitle } from '@/components/ui/drawer'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { ActionDialog, type Action } from '../components/ActionDialog'
import { DataTable } from '../components/DataTable'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { usePageTitle } from '../usePageTitle'
import { PersonAvatar } from '../components/PersonAvatar'
import { RowMenu } from '../components/RowMenu'
import { EmptyState, LoadFailure } from '../components/states'
import { StaffStatusBadge } from '../components/status'
import { api, staffRoles, type Staff as Person } from '../data'
import { formatDate, formatDateTime, formatRelative } from '../format'
import { actionLabel, errorText, roleLabel } from '../labels'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { useStaff } from '../session'
import { useLoad } from '../useLoad'
import { useMediaQuery } from '../useMediaQuery'
import { StaffInvite } from './StaffInvite'

type Change = Parameters<typeof api.changeStaff>[1]
type Choice = { label: string; icon: IconSvgElement; action: Action; destructive?: boolean; disabled?: boolean }

const displayName = (person: Person) => person.name || person.email

function choicesFor(person: Person, lastOwner: boolean, self: boolean): Choice[] {
  const name = displayName(person)
  const choice = (label: string, icon: IconSvgElement, change: Change, description: string, extra?: Partial<Choice>): Choice => ({
    label,
    icon,
    ...extra,
    action: {
      title: m.staff_action_title({ action: label, name }),
      description,
      submitLabel: label,
      destructive: extra?.destructive,
      code: true,
      done: m.staff_action_done(),
      run: ({ reason, code }) => api.changeStaff(person.pid, change, reason, code),
    },
  })

  if (person.status === 'disabled') return [choice(m.enable(), UserCheck01Icon, { kind: 'enable' }, m.enable_description())]

  const roles = staffRoles
    .filter((role) => role !== person.role)
    .map((role) =>
      choice(m.make_role({ role: roleLabel[role]() }), UserSwitchIcon, { kind: 'role', role }, m.role_change_description(), {
        disabled: lastOwner,
      }),
    )

  if (person.status === 'invited') {
    return [
      ...roles,
      choice(m.resend_invite(), MailSend01Icon, { kind: 'resend_invite' }, m.invite_expiry()),
      choice(m.cancel_invite(), Cancel01Icon, { kind: 'cancel_invite' }, m.cancel_invite_description(), { destructive: true }),
    ]
  }

  return [
    ...roles,
    ...(self
      ? []
      : [
          choice(m.reset_sign_in(), SmartPhone01Icon, { kind: 'reset_two_factor' }, m.reset_sign_in_description()),
          choice(m.disable(), UnavailableIcon, { kind: 'disable' }, m.disable_description(), { destructive: true, disabled: lastOwner }),
        ]),
  ]
}

// Only roles that may manage staff load the list: for the others the API answers not found.
export function Staff() {
  const me = useStaff()
  return can(me.role, 'manage_staff') ? <StaffPage /> : <Navigate to="/" replace />
}

function StaffPage() {
  usePageTitle(m.nav_staff())
  const me = useStaff()
  const { pid } = useParams()
  const navigate = useNavigate()
  const [params, setParams] = useSearchParams()
  const { data, error, reload } = useLoad(api.staff, 'staff')
  const [action, setAction] = useState<Action>()
  const [inviting, setInviting] = useState(params.has('invite'))
  if (params.has('invite') && !inviting) setInviting(true)

  const owners = data?.filter((person) => person.role === 'owner' && person.status === 'active').length ?? 0
  const isLastOwner = (person: Person) => person.role === 'owner' && person.status === 'active' && owners < 2
  const choices = (person: Person) => choicesFor(person, isLastOwner(person), person.pid === me.pid)

  function closeInvite() {
    setInviting(false)
    if (params.has('invite')) setParams({}, { replace: true })
  }

  const menu = (person: Person) => (
    <RowMenu name={displayName(person)}>
      {choices(person).map((choice) => (
        <MenuItem
          key={choice.label}
          disabled={choice.disabled}
          variant={choice.destructive ? 'destructive' : 'default'}
          onClick={() => setAction(choice.action)}
        >
          <Icon icon={choice.icon} />
          {choice.label}
        </MenuItem>
      ))}
      {isLastOwner(person) && (
        <>
          <MenuSeparator />
          <p className="max-w-56 px-2 py-1 text-muted-foreground text-xs">{m.last_owner()}</p>
        </>
      )}
    </RowMenu>
  )

  const who = (person: Person) => (
    <div className="flex min-w-0 items-center gap-3">
      <PersonAvatar name={displayName(person)} />
      <div className="flex min-w-0 flex-col">
        <span className="flex items-center gap-2">
          <Link to={`/staff/${person.pid}`} className="truncate font-semibold hover:underline">
            {person.name || m.invite_pending()}
          </Link>
          {person.pid === me.pid && (
            <Badge size="sm" variant="secondary">
              {m.you()}
            </Badge>
          )}
        </span>
        <bdi dir="ltr" className="truncate text-muted-foreground text-xs rtl:text-end">
          {person.email}
        </bdi>
      </div>
    </div>
  )

  const twoFactor = (person: Person) => (
    <Badge variant={person.twoFactor ? 'outline' : 'warning'}>{person.twoFactor ? m.two_factor_on() : m.two_factor_pending()}</Badge>
  )
  const lastSignIn = (person: Person) => (person.lastSignInAt ? formatRelative(person.lastSignInAt) : m.never())

  const columns: ColumnDef<Person>[] = [
    { id: 'name', accessorFn: displayName, header: m.name(), cell: ({ row }) => who(row.original) },
    { id: 'role', accessorKey: 'role', header: m.column_role(), cell: ({ row }) => roleLabel[row.original.role]() },
    { id: 'twoFactor', accessorKey: 'twoFactor', header: m.column_two_factor(), cell: ({ row }) => twoFactor(row.original) },
    { id: 'status', accessorKey: 'status', header: m.column_status(), cell: ({ row }) => <StaffStatusBadge status={row.original.status} /> },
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
    <>
      <PageHeader title={m.nav_staff()} description={m.staff_description()}>
        <Button variant="outline" render={<Link to="/staff/roles" />}>
          <Icon icon={UserShield01Icon} />
          {m.roles_title()}
        </Button>
        <Button onClick={() => setInviting(true)}>
          <Icon icon={UserAdd01Icon} />
          {m.invite_staff()}
        </Button>
      </PageHeader>
      <DataTable
        label={m.nav_staff()}
        columns={columns}
        rows={data}
        rowId={(row) => row.pid}
        onOpen={(row) => void navigate(`/staff/${row.pid}`)}
        failure={error && <LoadFailure error={error} onRetry={reload} />}
        empty={<EmptyState icon={UserGroupIcon} title={m.staff_alone()} />}
        renderCard={(person) => (
          <div className="flex items-start gap-3">
            <div className="flex min-w-0 flex-1 flex-col gap-2">
              {who(person)}
              <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
                <span>{roleLabel[person.role]()}</span>
                <StaffStatusBadge status={person.status} />
                {twoFactor(person)}
              </div>
            </div>
            {menu(person)}
          </div>
        )}
      />
      {data?.length === 1 && (
        <CardFrame>
          <div className="rounded-[inherit] bg-card">
            <EmptyState icon={UserGroupIcon} title={m.staff_alone()} description={m.staff_alone_hint()}>
              <Button onClick={() => setInviting(true)}>{m.invite_staff()}</Button>
            </EmptyState>
          </div>
        </CardFrame>
      )}
      <StaffPanel
        person={data?.find((person) => person.pid === pid)}
        choices={choices}
        onAction={setAction}
        onClose={() => void navigate('/staff')}
      />
      <StaffInvite open={inviting} onClose={closeInvite} onDone={reload} />
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </>
  )
}

type PanelProps = { person?: Person; choices: (person: Person) => Choice[]; onAction: (action: Action) => void; onClose: () => void }

function StaffPanel({ person, choices, onAction, onClose }: PanelProps) {
  const [shown, setShown] = useState(person)
  if (person && person !== shown) setShown(person)
  const wide = useMediaQuery('(min-width: 640px)')

  return (
    <Drawer position={wide ? 'right' : 'bottom'} open={!!person} onOpenChange={(open) => !open && onClose()}>
      <DrawerPopup showCloseButton showBar={!wide} variant="inset" className="sm:max-w-md">
        {shown && <Details person={shown} choices={choices(shown)} onAction={onAction} />}
      </DrawerPopup>
    </Drawer>
  )
}

function Details({ person, choices, onAction }: { person: Person; choices: Choice[]; onAction: (action: Action) => void }) {
  const activity = useLoad(() => api.audit({ actor: person.pid }), person.pid)
  const facts = [
    { label: m.column_role(), value: roleLabel[person.role]() },
    { label: m.column_status(), value: <StaffStatusBadge status={person.status} /> },
    { label: m.column_two_factor(), value: person.twoFactor ? m.two_factor_on() : m.two_factor_pending() },
    { label: m.column_last_sign_in(), value: person.lastSignInAt ? formatDateTime(person.lastSignInAt) : m.never() },
    { label: m.invited_on(), value: formatDate(person.invitedAt) },
  ]

  return (
    <>
      <DrawerHeader>
        <PersonAvatar name={displayName(person)} className="size-12" />
        <DrawerTitle>{person.name || m.invite_pending()}</DrawerTitle>
        <DrawerDescription>
          <bdi dir="ltr">{person.email}</bdi>
        </DrawerDescription>
      </DrawerHeader>
      <DrawerPanel className="flex flex-col gap-6">
        <dl className="divide-y rounded-xl border text-sm">
          {facts.map((fact) => (
            <div key={fact.label} className="flex items-center justify-between gap-4 px-4 py-2.5">
              <dt className="text-muted-foreground">{fact.label}</dt>
              <dd className="font-medium">{fact.value}</dd>
            </div>
          ))}
        </dl>
        <section className="flex flex-col gap-2">
          <h3 className="font-semibold text-sm">{m.column_actions()}</h3>
          <div className="flex flex-wrap gap-2">
            {choices.map((choice) => (
              <Button
                key={choice.label}
                size="sm"
                variant={choice.destructive ? 'destructive-outline' : 'outline'}
                disabled={choice.disabled}
                onClick={() => onAction(choice.action)}
              >
                <Icon icon={choice.icon} />
                {choice.label}
              </Button>
            ))}
          </div>
          {choices.some((choice) => choice.disabled) && <p className="text-muted-foreground text-xs">{m.last_owner()}</p>}
        </section>
        <section className="flex flex-col gap-2">
          <h3 className="font-semibold text-sm">{m.recent_activity()}</h3>
          {activity.loading && <Skeleton className="h-16" />}
          {activity.error && (
            <p role="alert" className="text-muted-foreground text-sm">
              {errorText[activity.error]()}
            </p>
          )}
          {!activity.loading && activity.data && !activity.data.items.length && <p className="text-muted-foreground text-sm">{m.audit_empty()}</p>}
          <ul className="divide-y text-sm">
            {!activity.loading && activity.data?.items.slice(0, 5).map((event) => (
              <li key={event.pid} className="flex items-baseline justify-between gap-3 py-2">
                <span>{actionLabel[event.action]()}</span>
                <time className="shrink-0 text-muted-foreground text-xs" dateTime={event.at}>
                  {formatRelative(event.at)}
                </time>
              </li>
            ))}
          </ul>
        </section>
      </DrawerPanel>
    </>
  )
}
