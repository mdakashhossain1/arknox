import {
  Cancel01Icon,
  Logout01Icon,
  MailSend01Icon,
  MoreHorizontalIcon,
  UserAdd01Icon,
  UserGroupIcon,
  UserRemove01Icon,
  UserShield01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useEffect, useState, type ReactNode } from 'react'
import { useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Menu, MenuItem, MenuPopup, MenuTrigger } from '@/components/ui/menu'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { api, ApiError, errorText, type Organization } from '../api'
import { formatDay, initial, isolate } from '../format'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page, surface } from '../shell/Page'
import { canManage, roleLabel, usePanel } from '../shell/panel'
import { ConfirmDialog, InviteDialog, OwnerDialog, type Question } from './MemberDialogs'
import {
  invitationsPath,
  loadMembers,
  mayDecideAbout,
  membersPath,
  type Invitation,
  type Person,
  type Role,
} from './memberApi'
import { ResendVerification } from './ResendVerification'
import { useRoleLost } from './useRoleLost'

export function Members() {
  const { current } = usePanel()
  return current ? <MembersOf key={`${current.pid} ${current.role}`} organization={current} /> : null
}

/** Loaded again when the person's role changes, since that decides what the list holds. */
function MembersOf({ organization }: { organization: Organization }) {
  const { user, notify, organizations, setOrganizations, refreshOrganizations } = usePanel()
  const roleLost = useRoleLost()
  const navigate = useNavigate()
  const { data, cause, failed, reload } = useSource(organization.pid, loadMembers)
  const [inviting, setInviting] = useState(false)
  const [question, setQuestion] = useState<Question>()
  const [heir, setHeir] = useState<Person>()
  const [busy, setBusy] = useState('')
  const manages = canManage(organization)
  const mayInvite = manages && user.email_verified && !organization.suspended
  const removedMeanwhile = cause instanceof ApiError && cause.status === 404

  useEffect(() => {
    if (removedMeanwhile) void refreshOrganizations()
  }, [removedMeanwhile, refreshOrganizations])

  /** What a row does at once, without a dialog. */
  async function atOnce(row: string, action: () => Promise<void>, words = errorText) {
    setBusy(row)
    try {
      await action()
      reload()
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 404) {
        notify(m.members_gone(), 'warning')
        reload()
      } else if (!roleLost(failure)) notify(words(failure), 'error')
    } finally {
      setBusy('')
    }
  }

  const changeRole = (person: Person, role: Role) =>
    atOnce(person.pid, async () => {
      await api(`${membersPath(organization.pid)}/${person.pid}`, 'PATCH', { role })
      notify(m.members_role_changed({ name: isolate(person.name), role: roleLabel[role]() }), 'success')
    })

  const sendAgain = (invitation: Invitation) =>
    atOnce(
      invitation.pid,
      async () => {
        await api(`${invitationsPath(organization.pid)}/${invitation.pid}/resend`, 'POST')
        notify(m.invite_sent({ email: isolate(invitation.email) }), 'success')
      },
      (failure) =>
        failure instanceof ApiError && failure.code === 'email_not_verified' ? m.invite_unverified() : errorText(failure),
    )

  const askRemove = (person: Person) =>
    setQuestion({
      title: m.member_remove_title({ name: isolate(person.name) }),
      text: m.member_remove_text({ organization: isolate(organization.name) }),
      action: m.member_remove(),
      link: { to: `/o/${organization.pid}/keys`, label: m.member_open_keys() },
      run: async () => {
        await api(`${membersPath(organization.pid)}/${person.pid}`, 'DELETE')
        reload()
      },
    })

  const askLeave = () =>
    setQuestion({
      title: m.member_leave_title({ organization: isolate(organization.name) }),
      text: m.member_leave_text(),
      action: m.member_leave(),
      run: async () => {
        await api(`/organizations/${organization.pid}/leave`, 'POST')
        setOrganizations(organizations.filter((other) => other.pid !== organization.pid))
        await navigate('/')
      },
    })

  const askCancel = (invitation: Invitation) =>
    setQuestion({
      title: m.invitation_cancel_title({ email: isolate(invitation.email) }),
      text: m.invitation_cancel_text(),
      action: m.invitation_cancel(),
      keep: m.invitation_keep(),
      run: async () => {
        await api(`${invitationsPath(organization.pid)}/${invitation.pid}`, 'DELETE')
        reload()
      },
    })

  const inviteButton = mayInvite && (
    <Button size="lg" data-invite onClick={() => setInviting(true)}>
      <HugeiconsIcon icon={UserAdd01Icon} aria-hidden="true" />
      {m.invite()}
    </Button>
  )
  const alone = data?.members.length === 1 && !data.invitations?.length

  return (
    <Page
      title={m.members()}
      description={m.members_text({ organization: isolate(organization.name) })}
      action={data && !alone ? inviteButton : undefined}
    >
      {manages && !user.email_verified && (
        <div className={`${surface} flex flex-col items-start gap-3 p-5 sm:p-6`}>
          <h2 className="text-lg font-bold">{m.keys_verify_title()}</h2>
          <p className="text-muted-foreground">{m.invite_unverified()}</p>
          <ResendVerification />
        </div>
      )}
      {failed && !removedMeanwhile && <LoadFailure message={errorText(cause)} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className={`${surface} flex flex-col gap-4 p-5`}>
          <Skeleton className="h-5 w-2/5 motion-reduce:animate-none" />
          <Skeleton className="h-5 w-full motion-reduce:animate-none" />
          <Skeleton className="h-5 w-3/4 motion-reduce:animate-none" />
        </div>
      )}
      {data && (
        <ul aria-label={m.members()} className={`${surface} overflow-hidden`}>
          {data.members.map((person) => (
            <PersonRow
              key={person.pid}
              person={person}
              own={organization.role}
              busy={busy === person.pid}
              onRole={(role) => void changeRole(person, role)}
              onOwner={() => setHeir(person)}
              onRemove={() => askRemove(person)}
              onLeave={askLeave}
            />
          ))}
        </ul>
      )}
      {alone && manages && (
        <div className={surface}>
          <EmptyState icon={UserGroupIcon} title={m.members_alone()} description={m.members_alone_text()}>
            {inviteButton}
          </EmptyState>
        </div>
      )}
      {!!data?.invitations?.length && (
        <section aria-labelledby="waiting-invitations" className="flex flex-col gap-3">
          <h2 id="waiting-invitations" className="text-lg font-bold">
            {m.invitations()}
          </h2>
          <ul className={`${surface} overflow-hidden`}>
            {data.invitations.map((invitation) => (
              <InvitationRow
                key={invitation.pid}
                invitation={invitation}
                busy={busy === invitation.pid}
                mayDecide={mayDecideAbout(organization.role, invitation.role)}
                maySend={mayInvite}
                onAgain={() => void sendAgain(invitation)}
                onCancel={() => askCancel(invitation)}
              />
            ))}
          </ul>
        </section>
      )}
      <InviteDialog organization={organization} open={inviting} onOpenChange={setInviting} onDone={reload} />
      <ConfirmDialog question={question} onClose={() => setQuestion(undefined)} onStale={reload} />
      <OwnerDialog organization={organization} person={heir} onClose={() => setHeir(undefined)} onDone={reload} />
    </Page>
  )
}

const row = 'flex flex-wrap items-center gap-x-4 gap-y-2.5 border-b px-4 py-3.5 last:border-b-0 sm:flex-nowrap sm:px-6'

type Action = { label: string; icon: IconSvgElement; run: () => void; destructive?: boolean }

function More({ name, busy, actions }: { name: string; busy: boolean; actions: Action[] }) {
  // Keeps the roles of rows with and without a menu in line.
  if (!actions.length) return <span className="hidden shrink-0 sm:block sm:size-8" />
  return (
    <Menu>
      <MenuTrigger
        render={<Button variant="ghost" size="icon" disabled={busy} aria-label={m.members_more({ name: isolate(name) })} />}
      >
        <HugeiconsIcon icon={MoreHorizontalIcon} aria-hidden="true" />
      </MenuTrigger>
      <MenuPopup align="end">
        {actions.map(({ label, icon, run, destructive }) => (
          <MenuItem key={label} variant={destructive ? 'destructive' : 'default'} onClick={run}>
            <HugeiconsIcon icon={icon} aria-hidden="true" />
            {label}
          </MenuItem>
        ))}
      </MenuPopup>
    </Menu>
  )
}

function Who({ name, detail, children }: { name: string; detail?: ReactNode; children?: ReactNode }) {
  return (
    <div className="flex min-w-0 flex-1 basis-full items-center gap-3 sm:basis-0">
      <span className="grid size-10 shrink-0 place-items-center rounded-full bg-accent font-bold text-primary" aria-hidden="true">
        {initial(name)}
      </span>
      <div className="flex min-w-0 flex-col">
        <span className="flex min-w-0 items-center gap-2 font-bold">
          <bdi className="truncate">{name}</bdi>
          {children}
        </span>
        {detail && <span className="truncate text-sm text-muted-foreground">{detail}</span>}
      </div>
    </div>
  )
}

type PersonProps = {
  person: Person
  own: Role
  busy: boolean
  onRole: (role: Role) => void
  onOwner: () => void
  onRemove: () => void
  onLeave: () => void
}

function PersonRow({ person, own, busy, onRole, onOwner, onRemove, onLeave }: PersonProps) {
  const actions: Action[] = []
  if (person.you) actions.push({ label: m.member_leave(), icon: Logout01Icon, run: onLeave, destructive: true })
  else {
    if (own === 'owner' && person.role !== 'owner') {
      actions.push({ label: m.owner_make(), icon: UserShield01Icon, run: onOwner })
    }
    if (mayDecideAbout(own, person.role)) {
      actions.push({ label: m.member_remove(), icon: UserRemove01Icon, run: onRemove, destructive: true })
    }
  }

  return (
    <li className={row}>
      <Who name={person.name} detail={person.email && <bdi dir="ltr">{person.email}</bdi>}>
        {person.you && <Badge variant="secondary">{m.members_you()}</Badge>}
      </Who>
      <div className="flex w-full items-center justify-between gap-2 ps-13 sm:w-auto sm:justify-end sm:ps-0">
        {own === 'owner' && !person.you ? (
          <RoleSelect person={person} busy={busy} onRole={onRole} />
        ) : (
          <span className="text-sm font-medium sm:w-36 sm:px-3">{roleLabel[person.role]()}</span>
        )}
        <More name={person.name} busy={busy} actions={actions} />
      </div>
    </li>
  )
}

/** Another owner can be made an admin or a member here; making an owner asks for a code. */
function RoleSelect({ person, busy, onRole }: { person: Person; busy: boolean; onRole: (role: Role) => void }) {
  return (
    <Select value={person.role} disabled={busy} onValueChange={(role) => role && role !== person.role && onRole(role as Role)}>
      <SelectTrigger aria-label={m.members_role_of({ name: isolate(person.name) })} className="w-36 bg-background">
        <SelectValue>{roleLabel[person.role]()}</SelectValue>
      </SelectTrigger>
      <SelectPopup alignItemWithTrigger={false}>
        {(['admin', 'member'] as const).map((role) => (
          <SelectItem key={role} value={role} label={roleLabel[role]()}>
            {roleLabel[role]()}
          </SelectItem>
        ))}
      </SelectPopup>
    </Select>
  )
}

type InvitationProps = {
  invitation: Invitation
  busy: boolean
  mayDecide: boolean
  maySend: boolean
  onAgain: () => void
  onCancel: () => void
}

function InvitationRow({ invitation, busy, mayDecide, maySend, onAgain, onCancel }: InvitationProps) {
  const actions: Action[] = []
  if (mayDecide && maySend) actions.push({ label: m.invitation_again(), icon: MailSend01Icon, run: onAgain })
  if (mayDecide) actions.push({ label: m.invitation_cancel(), icon: Cancel01Icon, run: onCancel, destructive: true })

  return (
    <li className={row}>
      <div className="flex min-w-0 flex-1 basis-full flex-col sm:basis-0">
        <bdi dir="ltr" className="truncate text-start font-bold rtl:text-end">
          {invitation.email}
        </bdi>
        <span className="text-sm text-muted-foreground">
          {invitation.ended ? m.invitation_over() : m.invitation_ends({ date: formatDay(invitation.ends_at) })}
        </span>
      </div>
      <div className="flex w-full items-center justify-between gap-2 sm:w-auto sm:justify-end">
        <span className="text-sm font-medium sm:w-36 sm:px-3">{roleLabel[invitation.role]()}</span>
        <More name={invitation.email} busy={busy} actions={actions} />
      </div>
    </li>
  )
}
