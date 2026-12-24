import { ArrowDown01Icon, ArrowRight01Icon } from '@hugeicons/core-free-icons'
import { Fragment, useState, type ReactNode } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { CardFrame } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import type { AuditEvent } from '../data'
import { formatDateTime, formatMoney } from '../format'
import { actionLabel, actorName } from '../labels'
import { m } from '../paraglide/messages'
import { targetParts } from './eventTarget'
import { ActorKind } from './eventText'
import { Icon } from './Icon'

type Props = {
  events?: AuditEvent[]
  failure?: ReactNode
  empty: ReactNode
  showOrganization?: boolean
  footer?: ReactNode
  label: string
  linkOrganization?: boolean
}

/** Whether there is anything to show under Target. */
const hasTarget = (event: AuditEvent, showOrganization?: boolean) =>
  !!(event.target || event.amount || event.claimed || (showOrganization && event.organization))

const none = <span className="text-muted-foreground">-</span>

function Target({ event, showOrganization, linkOrganization }: { event: AuditEvent; showOrganization?: boolean; linkOrganization: boolean }) {
  const organization = showOrganization && event.organization
  if (!hasTarget(event, showOrganization)) return none
  return (
    <span className="flex min-w-0 flex-col">
      {organization &&
        (linkOrganization ? (
          <Link to={`/clients/${organization.pid}`} className="truncate font-medium hover:underline">
            {organization.name}
          </Link>
        ) : (
          <span className="truncate font-medium">{organization.name}</span>
        ))}
      {event.amount && <span className="text-muted-foreground text-xs tabular-nums">{m.audit_amount({ amount: formatMoney(event.amount.amount, event.amount.currency) })}</span>}
      {event.claimed && <span className="text-muted-foreground text-xs tabular-nums">{m.audit_claimed({ amount: formatMoney(event.claimed.amount, event.claimed.currency) })}</span>}
      {event.target &&
        targetParts(event.target).map((part, index) =>
          part.formatted ? (
            <span key={index} className="text-muted-foreground text-xs">
              {part.text}
            </span>
          ) : (
            <bdi key={index} dir="ltr" className="truncate font-mono text-muted-foreground text-xs rtl:text-end">
              {part.text}
            </bdi>
          ),
        )}
    </span>
  )
}

export function EventTable({ events, failure, empty, showOrganization, footer, label, linkOrganization = true }: Props) {
  const [open, setOpen] = useState<string[]>([])
  const toggle = (pid: string) => setOpen((list) => (list.includes(pid) ? list.filter((item) => item !== pid) : [...list, pid]))

  if (failure || events?.length === 0) {
    return (
      <CardFrame className="w-full">
        <div className="rounded-[inherit] bg-card">{failure ?? empty}</div>
      </CardFrame>
    )
  }

  const reason = (event: AuditEvent) => (
    <p className="text-sm">
      <span className="font-semibold">{m.reason_prefix()}</span> <span dir="auto">{event.reason}</span>
    </p>
  )

  const expander = (event: AuditEvent) =>
    event.reason && (
      <Button variant="ghost" size="icon-xs" aria-expanded={open.includes(event.pid)} aria-label={m.show_reason()} onClick={() => toggle(event.pid)}>
        <Icon icon={open.includes(event.pid) ? ArrowDown01Icon : ArrowRight01Icon} className={open.includes(event.pid) ? '' : 'rtl:rotate-180'} />
      </Button>
    )

  const ip = (event: AuditEvent) =>
    event.ip ? (
      <bdi dir="ltr" className="font-mono text-muted-foreground text-xs">
        {event.ip}
      </bdi>
    ) : (
      none
    )

  return (
    <CardFrame className="w-full" aria-busy={!events}>
      <div className="max-lg:hidden">
        <Table variant="card" aria-label={label}>
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead className="w-10">
                <span className="sr-only">{m.show_reason()}</span>
              </TableHead>
              <TableHead>{m.column_time()}</TableHead>
              <TableHead>{m.column_who()}</TableHead>
              <TableHead>{m.column_action()}</TableHead>
              <TableHead>{m.column_target()}</TableHead>
              <TableHead>{m.column_ip()}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {!events
              ? Array.from({ length: 8 }, (_, row) => (
                  <TableRow key={row}>
                    {[0, 1, 2, 3, 4, 5].map((cell) => (
                      <TableCell key={cell}>
                        <Skeleton className={cell ? 'my-2 h-4 w-24' : 'size-4'} />
                      </TableCell>
                    ))}
                  </TableRow>
                ))
              : events.map((event) => (
                  <Fragment key={event.pid}>
                    <TableRow>
                      <TableCell>{expander(event)}</TableCell>
                      <TableCell className="py-2.5 text-muted-foreground tabular-nums">
                        <time dateTime={event.at}>{formatDateTime(event.at)}</time>
                      </TableCell>
                      <TableCell>
                        <span className="flex items-center gap-2">
                          <span className="font-semibold">{actorName(event.actor) || none}</span>
                          <ActorKind actor={event.actor} />
                        </span>
                      </TableCell>
                      <TableCell>{actionLabel[event.action]()}</TableCell>
                      <TableCell className="max-w-56">
                        <Target event={event} showOrganization={showOrganization} linkOrganization={linkOrganization} />
                      </TableCell>
                      <TableCell>{ip(event)}</TableCell>
                    </TableRow>
                    {open.includes(event.pid) && (
                      <TableRow className="hover:bg-transparent">
                        <TableCell />
                        <TableCell colSpan={5} className="whitespace-normal py-3">
                          {reason(event)}
                        </TableCell>
                      </TableRow>
                    )}
                  </Fragment>
                ))}
          </TableBody>
        </Table>
      </div>
      <ul className="divide-y rounded-[inherit] bg-card lg:hidden" aria-label={label}>
        {!events
          ? Array.from({ length: 5 }, (_, row) => (
              <li key={row} className="flex flex-col gap-2 p-4">
                <Skeleton className="h-4 w-44" />
                <Skeleton className="h-4 w-32" />
              </li>
            ))
          : events.map((event) => (
              <li key={event.pid} className="flex flex-col gap-1.5 p-4 text-sm">
                <div className="flex items-start justify-between gap-2">
                  <span className="font-semibold">{actionLabel[event.action]()}</span>
                  {expander(event)}
                </div>
                <span className="flex flex-wrap items-center gap-2">
                  {actorName(event.actor) || none}
                  <ActorKind actor={event.actor} />
                </span>
                {hasTarget(event, showOrganization) && <Target event={event} showOrganization={showOrganization} linkOrganization={linkOrganization} />}
                <span className="flex flex-wrap gap-x-3 text-muted-foreground text-xs">
                  <time dateTime={event.at}>{formatDateTime(event.at)}</time>
                  {event.ip && <bdi dir="ltr">{event.ip}</bdi>}
                </span>
                {open.includes(event.pid) && <div className="rounded-lg bg-muted p-3">{reason(event)}</div>}
              </li>
            ))}
      </ul>
      {footer}
    </CardFrame>
  )
}
