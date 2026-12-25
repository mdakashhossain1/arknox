import {
  Archive02Icon,
  ArrowRight01Icon,
  Building06Icon,
  CheckmarkCircle02Icon,
  Key01Icon,
  LockPasswordIcon,
  MailValidation01Icon,
  MoneyReceiveSquareIcon,
  MoneySendSquareIcon,
  ServerStack01Icon,
  UnavailableIcon,
  UserAdd01Icon,
  UserGroupIcon,
} from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import { Fragment } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Card, CardAction, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { cn } from '@/lib/utils'
import { targetParts } from '../components/eventTarget'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { usePageTitle } from '../usePageTitle'
import { PersonAvatar } from '../components/PersonAvatar'
import { EmptyState, LoadFailure } from '../components/states'
import { activityApi, api, type ActivityMonth, type AuditEvent, type Overview } from '../data'
import { formatDateTime, formatNumber, formatRelative } from '../format'
import { actionLabel, actorName } from '../labels'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { rangeKey, rangeParams, rangeSearch } from '../range/describeRange'
import { RangePicker } from '../range/RangePicker'
import { useScreenRange } from '../range/useScreenRange'
import { useStaff } from '../session'
import { useLoad } from '../useLoad'
import { useNow } from '../useNow'
import { firstInTrouble, needsAttention } from './audit/months'
import { MoneyCards } from './MoneyCards'
import { SignUpsChart } from './SignUpsChart'

export function Home() {
  usePageTitle(m.nav_home())
  const staff = useStaff()
  const state = useScreenRange({ screen: 'home' })
  const { data, error, loading, reload } = useLoad(() => api.overview(rangeParams(state.range)), `overview:${rangeKey(state.range)}`)
  const busy = loading && !!data
  // Owners also see failed background jobs; a failure to read them only leaves the line out.
  const owner = can(staff.role, 'manage_settings')
  const failedJobs = useLoad(owner ? () => api.jobsSummary().then((summary) => summary.counts.failed, () => 0) : async () => 0, `failed-jobs:${owner}`)

  const viewer = can(staff.role, 'view_activity')
  const archive = useLoad(
    viewer ? () => activityApi.months().then((months): ArchiveCheck => ({ months }), (): ArchiveCheck => ({ failed: true })) : async (): Promise<ArchiveCheck> => ({ months: [] }),
    `archive-check:${viewer}`,
  )

  return (
    <>
      <PageHeader title={m.home_greeting({ name: staff.name.split(' ')[0]! })} description={m.home_description()}>
        {state.ready && <RangePicker state={state} />}
      </PageHeader>
      {error ? (
        <Card>
          <LoadFailure error={error} onRetry={reload} />
        </Card>
      ) : !data || !state.ready ? (
        <HomeSkeleton />
      ) : (
        <>
          <Stats overview={data} busy={busy} />
          <div className="grid gap-6 xl:grid-cols-3">
            <SignUpsChart overview={data} state={state} busy={busy} className="min-w-0 max-xl:order-2 xl:col-span-2" />
            <Attention attention={data.attention} failedJobs={failedJobs.data ?? 0} archive={archive.data} />
          </div>
          {can(staff.role, 'billing') && <MoneyCards state={state} />}
          <Recent events={data.recent} search={rangeSearch(state.range)} />
        </>
      )}
    </>
  )
}

function Stats({ overview: { totals, lastDay, rangeTotals, attention }, busy }: { overview: Overview; busy: boolean }) {
  return (
    <Card className="overflow-hidden" aria-busy={busy}>
      <dl className="grid grid-cols-2 gap-px bg-border xl:grid-cols-5">
        <Stat icon={UserGroupIcon} label={m.stat_users()} value={totals.users} note={m.stat_now()} />
        <Stat icon={Building06Icon} label={m.stat_organizations()} value={totals.organizations} note={m.stat_organizations_note({ count: formatNumber(attention.suspended) })} />
        <Stat icon={Key01Icon} label={m.stat_keys()} value={totals.activeKeys} note={m.stat_now()} className="max-xl:col-span-2" />
        <Stat
          icon={UserAdd01Icon}
          label={m.stat_sign_ups()}
          value={rangeTotals.signUps}
          note={m.stat_sign_ups_note({ count: formatNumber(lastDay.signUps) })}
          flow
          busy={busy}
        />
        <Stat
          icon={Key01Icon}
          label={m.stat_keys_created()}
          value={rangeTotals.keysCreated}
          note={m.stat_keys_created_note({ revoked: formatNumber(rangeTotals.keysRevoked) })}
          flow
          busy={busy}
        />
      </dl>
    </Card>
  )
}

type StatProps = { icon: IconSvgElement; label: string; value: number; note: string; flow?: boolean; busy?: boolean; className?: string }

function Stat({ icon, label, value, note, flow, busy, className }: StatProps) {
  return (
    <div className={cn('flex flex-col gap-2 bg-card p-4 transition-opacity sm:p-5', flow && busy && 'opacity-60', className)}>
      <dt className="flex items-start justify-between gap-2 text-muted-foreground text-sm">
        {label}
        <Icon icon={icon} className="size-4.5 shrink-0" />
      </dt>
      <dd className="flex flex-col gap-1">
        <span className="font-semibold text-3xl tabular-nums tracking-tight">{formatNumber(value)}</span>
        <span className="text-muted-foreground text-xs">{note}</span>
      </dd>
    </div>
  )
}

type ArchiveCheck = { months?: ActivityMonth[]; failed?: boolean }

function Attention({ attention, failedJobs, archive }: { attention: Overview['attention']; failedJobs: number; archive?: ArchiveCheck }) {
  const now = useNow()
  const stuck = archive?.months?.filter((month) => needsAttention(month, now)) ?? []
  const items = [
    { count: failedJobs, label: m.attention_failed_jobs({ count: failedJobs }), icon: ServerStack01Icon, to: '/operations', tone: 'bg-destructive/10 text-destructive-foreground' },
    {
      count: stuck.length,
      label: m.attention_archive(),
      icon: Archive02Icon,
      to: `/audit/retention?month=${firstInTrouble(stuck, now)?.month ?? ''}`,
      tone: 'bg-destructive/10 text-destructive-foreground',
    },
    { count: attention.uncredited ?? 0, label: m.attention_uncredited({ count: attention.uncredited ?? 0 }), icon: MoneyReceiveSquareIcon, to: '/billing?tab=approvals', tone: 'bg-warning/15 text-warning-foreground' },
    { count: attention.reversals ?? 0, label: m.attention_reversals({ count: attention.reversals ?? 0 }), icon: MoneySendSquareIcon, to: '/billing?tab=approvals', tone: 'bg-warning/15 text-warning-foreground' },
    { count: attention.failedSignIns, label: m.attention_failed(), icon: LockPasswordIcon, to: '/clients?attention=failed_sign_ins', tone: 'bg-destructive/10 text-destructive-foreground' },
    { count: attention.unverified, label: m.attention_unverified(), icon: MailValidation01Icon, to: '/clients?attention=unverified', tone: 'bg-warning/15 text-warning-foreground' },
    { count: attention.suspended, label: m.attention_suspended(), icon: UnavailableIcon, to: '/clients?status=suspended', tone: 'bg-muted text-foreground' },
  ].filter((item) => item.count)

  return (
    <Card className="min-w-0">
      <CardHeader>
        <CardTitle className="text-base" render={<h2 />}>
          {m.attention_title()}
        </CardTitle>
        <CardDescription>{m.attention_description()}</CardDescription>
      </CardHeader>
      <CardPanel className="flex flex-col gap-2">
        {!items.length && !archive?.failed && <EmptyState icon={CheckmarkCircle02Icon} title={m.attention_empty()} />}
        {archive?.failed && <p className="rounded-lg border border-dashed p-3 text-muted-foreground text-sm">{m.attention_archive_unknown()}</p>}
        {items.map((item) => (
          <Link key={item.label} to={item.to} className="group flex items-center gap-3 rounded-lg border p-3 transition-colors hover:bg-muted/60">
            <span className={cn('grid size-9 shrink-0 place-items-center rounded-lg', item.tone)}>
              <Icon icon={item.icon} className="size-4.5" />
            </span>
            <span className="flex min-w-0 flex-1 flex-col">
              <span className="font-semibold text-lg tabular-nums leading-tight">{formatNumber(item.count)}</span>
              <span className="text-muted-foreground text-sm leading-snug">{item.label}</span>
            </span>
            <Icon icon={ArrowRight01Icon} className="size-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 rtl:rotate-180" />
          </Link>
        ))}
      </CardPanel>
    </Card>
  )
}

function Recent({ events, search }: { events: AuditEvent[]; search: string }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base" render={<h2 />}>
          {m.recent_title()}
        </CardTitle>
        <CardDescription>{m.recent_description()}</CardDescription>
        <CardAction>
          <Button variant="outline" size="sm" render={<Link to={`/audit?${search}`} />}>
            {m.nav_audit()}
            <Icon icon={ArrowRight01Icon} className="rtl:rotate-180" />
          </Button>
        </CardAction>
      </CardHeader>
      <CardPanel>
        {!events.length && <EmptyState icon={CheckmarkCircle02Icon} title={m.audit_empty()} />}
        <ul className="divide-y">
          {events.map((event) => (
            <li key={event.pid} className="flex items-center gap-3 py-3 first:pt-0 last:pb-0">
              <PersonAvatar name={actorName(event.actor)} />
              <div className="flex min-w-0 flex-1 flex-col text-sm">
                <p className="truncate">
                  <span className="font-semibold">{actorName(event.actor)}</span>
                  <span className="text-muted-foreground"> · {actionLabel[event.action]()}</span>
                </p>
                <p className="truncate text-muted-foreground text-xs">
                  {event.organization && (
                    <Link className="font-medium text-foreground hover:underline" to={`/clients/${event.organization.pid}`}>
                      {event.organization.name}
                    </Link>
                  )}
                  {event.organization && event.target && ' · '}
                  {event.target &&
                    targetParts(event.target).map((part, index) => (
                      <Fragment key={index}>
                        {index > 0 && ' · '}
                        {part.formatted ? part.text : <bdi dir="ltr">{part.text}</bdi>}
                      </Fragment>
                    ))}
                </p>
              </div>
              <time className="shrink-0 text-muted-foreground text-xs" dateTime={event.at} title={formatDateTime(event.at)}>
                {formatRelative(event.at)}
              </time>
            </li>
          ))}
        </ul>
      </CardPanel>
    </Card>
  )
}

function HomeSkeleton() {
  return (
    <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
      <Skeleton className="h-32 rounded-2xl" />
      <div className="grid gap-6 xl:grid-cols-3">
        <Skeleton className="h-96 rounded-2xl xl:col-span-2" />
        <Skeleton className="h-96 rounded-2xl" />
      </div>
      <Skeleton className="h-64 rounded-2xl" />
    </div>
  )
}
