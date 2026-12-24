import type { RefObject } from 'react'
import { Link } from 'react-router'
import { Sheet, SheetHeader, SheetPanel, SheetPopup, SheetTitle } from '@/components/ui/sheet'
import { CopyId } from '../../components/CopyId'
import { Icon } from '../../components/Icon'
import type { ActivityEvent } from '../../data'
import { formatDateTime, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useMediaQuery } from '../../useMediaQuery'
import { Country, Who } from './ActivityParts'
import { deviceText, eventIcon, eventLabel } from './labels'

type Props = { event?: ActivityEvent; onClose: () => void; opener: RefObject<HTMLElement | null> }

export function ActivityDetail({ event, onClose, opener }: Props) {
  const mobile = useMediaQuery('(max-width: 639px)')
  return (
    <Sheet open={!!event} onOpenChange={(open) => !open && onClose()}>
      <SheetPopup side={mobile ? 'bottom' : 'right'} finalFocus={opener}>
        {event && <Body event={event} />}
      </SheetPopup>
    </Sheet>
  )
}

function Fact({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5">
      <dt className="text-muted-foreground text-xs">{label}</dt>
      <dd className="min-w-0 text-sm">{children}</dd>
    </div>
  )
}

function Body({ event }: { event: ActivityEvent }) {
  return (
    <>
      <SheetHeader>
        <SheetTitle className="flex items-center gap-2 pe-8">
          <Icon icon={eventIcon[event.event]} className="size-5 shrink-0" />
          {eventLabel[event.event]()}
        </SheetTitle>
      </SheetHeader>
      <SheetPanel>
        <dl className="grid gap-4">
          <Fact label={m.column_who()}>
            <Who actor={event.actor} />
          </Fact>
          {event.organization && (
            <Fact label={m.log_col_organization()}>
              <Link to={`/clients/${event.organization.pid}`} className="font-medium hover:underline">
                {event.organization.name}
              </Link>
            </Fact>
          )}
          <Fact label={m.log_detail_first()}>
            <time dateTime={event.firstAt}>{formatDateTime(event.firstAt)}</time>
          </Fact>
          {event.count > 1 && (
            <>
              <Fact label={m.log_detail_last()}>
                <time dateTime={event.lastAt}>{formatDateTime(event.lastAt)}</time>
              </Fact>
              <Fact label={m.log_col_count()}>
                <bdi dir="ltr">{m.log_count({ count: formatNumber(event.count) })}</bdi>
              </Fact>
            </>
          )}
          {event.country && <Fact label={m.log_col_country()}><Country code={event.country} /></Fact>}
          {event.network && (
            <Fact label={m.log_col_network()}>
              <bdi dir="ltr" className="font-mono text-xs">
                {event.network}
              </bdi>
              <span className="mt-1 block text-muted-foreground text-xs">{m.log_detail_network_note()}</span>
            </Fact>
          )}
          {event.device && <Fact label={m.log_col_device()}>{deviceText(event.device)}</Fact>}
          {event.subjectPid && (
            <Fact label={m.log_detail_subject()}>
              <CopyId id={event.subjectPid} />
            </Fact>
          )}
          <Fact label={m.log_detail_row()}>
            <CopyId id={event.pid} />
          </Fact>
          {event.overLimit && (
            <p className="rounded-lg bg-muted p-3 text-muted-foreground text-sm">{m.log_events_suppressed_hint()}</p>
          )}
        </dl>
      </SheetPanel>
    </>
  )
}
