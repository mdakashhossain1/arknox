import { FilterHorizontalIcon, Search01Icon, Audit01Icon } from '@hugeicons/core-free-icons'
import { useRef, useState, type KeyboardEvent } from 'react'
import { Link, useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardFrame, CardFrameFooter } from '@/components/ui/card'
import { Drawer, DrawerClose, DrawerFooter, DrawerHeader, DrawerPanel, DrawerPopup, DrawerTitle, DrawerTrigger } from '@/components/ui/drawer'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { toastManager } from '@/components/ui/toast'
import { cn } from '@/lib/utils'
import { Icon } from '../../components/Icon'
import { EmptyState, LoadFailure } from '../../components/states'
import {
  activityApi,
  activityEvents,
  api,
  type ActivityEvent,
  type ActivityEventName,
  type ActivityMark,
  type ActivityMonth,
  type ActivityPage,
  type ActivityQuery,
  type Client,
  type Staff,
} from '../../data'
import { formatDate, formatDateTime, formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode, useLoad } from '../../useLoad'
import { useMediaQuery } from '../../useMediaQuery'
import { ActivityDetail } from './ActivityDetail'
import { ActivityFilters, type ActivityFilterValues } from './ActivityFilters'
import { Country, Who } from './ActivityParts'
import { useAuditData } from './auditData'
import { Banners } from './Banners'
import { deviceText, eventIcon, eventLabel, markIcon, markLabel, monthLabel, riskEvents } from './labels'

const loadStaff = () => api.staff().catch((): Staff[] => [])
const loadClients = () => api.clients().catch((): Client[] => [])

/** A day from the address; anything else is left out. */
const dayOf = (value: string | null) =>
  value && /^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(`${value}T00:00:00`)) ? value : ''

const none = <span className="text-muted-foreground">-</span>

export function ActivityTab() {
  const [params, setParams] = useSearchParams()
  const { months } = useAuditData()
  const filters: ActivityFilterValues = {
    event: activityEvents.find((value) => value === params.get('event')) ?? '',
    actor: params.get('who') ?? '',
    organization: params.get('organization') ?? '',
    from: dayOf(params.get('from')),
    to: dayOf(params.get('to')),
  }
  const active = Object.values(filters).filter(Boolean).length

  const query: ActivityQuery = {
    event: filters.event ? (filters.event as ActivityEventName) : undefined,
    actor: filters.actor || undefined,
    organization: filters.organization || undefined,
    from: filters.from ? new Date(`${filters.from}T00:00:00`).toISOString() : undefined,
    to: filters.from ? new Date(`${filters.to || filters.from}T23:59:59.999`).toISOString() : undefined,
  }
  const key = JSON.stringify(query)
  const first = useLoad(() => activityApi.list(query), key)
  const staff = useLoad(loadStaff, 'staff')
  const clients = useLoad(loadClients, 'clients')
  const [more, setMore] = useState<{ key: string; items: ActivityEvent[]; next?: string; months?: ActivityMark[] }>()
  const [loadingMore, setLoadingMore] = useState(false)
  const [open, setOpen] = useState<ActivityEvent>()
  const opener = useRef<HTMLElement | null>(null)

  const extra = more?.key === key ? more : undefined
  const events = first.loading ? undefined : first.data && [...first.data.items, ...(extra?.items ?? [])]
  const next = extra ? extra.next : first.data?.next
  const marks = extra ? extra.months : first.data?.months

  async function loadMore() {
    setLoadingMore(true)
    try {
      const page: ActivityPage = await activityApi.list({ ...query, cursor: next })
      setMore({ key, items: [...(extra?.items ?? []), ...page.items], next: page.next, months: page.months })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setLoadingMore(false)
  }

  function change(changes: Partial<ActivityFilterValues>) {
    setParams(
      (current) => {
        const updated = new URLSearchParams(current)
        for (const [name, value] of Object.entries(changes)) {
          const param = name === 'actor' ? 'who' : name
          if (value) updated.set(param, value)
          else updated.delete(param)
        }
        return updated
      },
      { replace: true },
    )
  }

  const clear = () => change({ event: '', actor: '', organization: '', from: '', to: '' })
  const props = { filters, staff: staff.data ?? [], clients: clients.data ?? [], onChange: change }

  function show(event: ActivityEvent, element: HTMLElement) {
    opener.current = element
    setOpen(event)
  }

  const failure = first.error && <LoadFailure error={first.error} onRetry={first.reload} />
  const emptyList = events?.length === 0
  const beforeWindow = emptyList && !!filters.from && !!marks?.length

  return (
    <>
      <div className="flex flex-col gap-3">
        <Banners />
        <Coverage months={months.data} />
        <div className="flex flex-wrap items-center gap-2 max-md:hidden">
          <ActivityFilters {...props} />
          {!!active && (
            <Button variant="ghost" onClick={clear}>
              {m.clear_filters()}
            </Button>
          )}
        </div>
        <div className="flex gap-2 md:hidden">
          <Drawer>
            <DrawerTrigger render={<Button variant="outline" className="bg-card" />}>
              <Icon icon={FilterHorizontalIcon} />
              {m.filters()}
              {!!active && <Badge size="sm">{formatNumber(active)}</Badge>}
            </DrawerTrigger>
            <DrawerPopup showBar>
              <DrawerHeader>
                <DrawerTitle>{m.filters()}</DrawerTitle>
              </DrawerHeader>
              <DrawerPanel className="flex flex-col gap-3">
                <ActivityFilters {...props} stacked />
              </DrawerPanel>
              <DrawerFooter>
                <Button variant="ghost" onClick={clear}>
                  {m.clear_filters()}
                </Button>
                <DrawerClose render={<Button />}>{m.show_results()}</DrawerClose>
              </DrawerFooter>
            </DrawerPopup>
          </Drawer>
        </div>
        {beforeWindow && <p className="text-muted-foreground text-sm">{m.log_marker_before_window()}</p>}
        <CardFrame className="w-full" aria-busy={!events && !failure}>
          {failure ? (
            <div className="rounded-[inherit] bg-card">{failure}</div>
          ) : emptyList && !beforeWindow ? (
            <div className="rounded-[inherit] bg-card">
              {active ? (
                <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
                  <Button variant="outline" onClick={clear}>
                    {m.clear_filters()}
                  </Button>
                </EmptyState>
              ) : (
                <EmptyState icon={Audit01Icon} title={m.log_empty()} description={m.log_empty_hint()} />
              )}
            </div>
          ) : (
            !emptyList && <Rows events={events} onOpen={show} />
          )}
          {!failure && events && (
            <>
              {!emptyList && (
                <CardFrameFooter className="flex flex-wrap items-center justify-between gap-2 px-4 py-2">
                  <p className="text-muted-foreground text-sm" aria-live="polite">
                    {m.showing_events({ count: formatNumber(events.length) })}
                  </p>
                  {next && (
                    <Button variant="outline" size="sm" loading={loadingMore} onClick={() => void loadMore()}>
                      {m.load_more()}
                    </Button>
                  )}
                </CardFrameFooter>
              )}
              {!!marks?.length && <Markers marks={marks} months={months.data} />}
            </>
          )}
        </CardFrame>
      </div>
      <ActivityDetail event={open} onClose={() => setOpen(undefined)} opener={opener} />
    </>
  )
}

function Coverage({ months }: { months?: ActivityMonth[] }) {
  if (!months) return <Skeleton className="h-5 w-72 max-w-full" />
  const live = months
    .filter((month) => month.rowsHeld > 0 && month.firstAt)
    .map((month) => month.firstAt!)
    .sort()[0]
  const archived = months.filter((month) => month.status === 'ready').length
  const deleted = months.filter((month) => month.status === 'deleted').length
  return (
    <p className="text-muted-foreground text-sm">
      {live ? m.log_coverage_live({ date: formatDate(live) }) : m.log_coverage_none()}
      {archived + deleted > 0 && ` ${m.log_coverage_earlier({ archived: formatNumber(archived), deleted: formatNumber(deleted) })}`}
    </p>
  )
}

function Markers({ marks, months }: { marks: ActivityMark[]; months?: ActivityMonth[] }) {
  return (
    <section className="rounded-[inherit] border-t bg-card p-4" aria-label={m.log_markers_title()}>
      <h2 className="mb-2 font-semibold text-sm">{m.log_markers_title()}</h2>
      <ul className="flex flex-col gap-1.5">
        {marks.map(({ month, mark }) => {
          const deletedAt = mark === 'deleted' ? months?.find((item) => item.month === month)?.deletedAt : undefined
          const text = deletedAt ? m.log_mark_deleted_on({ month: monthLabel(month), date: formatDate(deletedAt) }) : markLabel[mark]({ month: monthLabel(month) })
          return (
            <li key={month} className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
              <Icon icon={markIcon[mark]} className="size-4 shrink-0 text-muted-foreground" />
              <span>{text}</span>
              {mark !== 'nothing' && (
                <Link to={`/audit/retention?month=${month}`} className="text-primary text-xs hover:underline">
                  {m.log_mark_open()}
                </Link>
              )}
            </li>
          )
        })}
      </ul>
    </section>
  )
}

/** Up and down move between rows, Enter opens one; focus comes back to the row when its sheet closes. */
function rowKeys(event: KeyboardEvent<HTMLElement>, open: () => void) {
  if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    open()
    return
  }
  if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return
  event.preventDefault()
  const rows = [...(event.currentTarget.closest('[data-rows]')?.querySelectorAll<HTMLElement>('[data-row]') ?? [])]
  rows[rows.indexOf(event.currentTarget) + (event.key === 'ArrowDown' ? 1 : -1)]?.focus()
}

function Rows({ events, onOpen }: { events?: ActivityEvent[]; onOpen: (event: ActivityEvent, element: HTMLElement) => void }) {
  const risky = (event: ActivityEvent) => riskEvents.includes(event.event)
  const name = (event: ActivityEvent) => (
    <span className="flex flex-wrap items-center gap-x-2 gap-y-0.5">
      <span className="flex items-center gap-2">
        <Icon icon={eventIcon[event.event]} className={cn('size-4 shrink-0', risky(event) ? 'text-warning-foreground' : 'text-muted-foreground')} />
        <span className="font-medium">{eventLabel[event.event]()}</span>
      </span>
      {event.overLimit && (
        <Badge variant="secondary" size="sm" title={m.log_events_suppressed_hint()}>
          {m.log_events_suppressed()}
        </Badge>
      )}
    </span>
  )
  const label = (event: ActivityEvent) => `${m.log_row_open()}: ${eventLabel[event.event]()}`
  const wide = useMediaQuery('(min-width: 1024px)')

  return wide ? (
    <>
      <div>
        <Table variant="card" aria-label={m.audit_tab_activity()} data-rows="">
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{m.column_time()}</TableHead>
              <TableHead>{m.log_col_event()}</TableHead>
              <TableHead>{m.column_who()}</TableHead>
              <TableHead>{m.log_col_organization()}</TableHead>
              <TableHead>{m.log_col_country()}</TableHead>
              <TableHead>{m.log_col_network()}</TableHead>
              <TableHead>{m.log_col_device()}</TableHead>
              <TableHead className="text-end">{m.log_col_count()}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {!events
              ? Array.from({ length: 8 }, (_, row) => (
                  <TableRow key={row}>
                    {Array.from({ length: 8 }, (_, cell) => (
                      <TableCell key={cell}>
                        <Skeleton className="my-2 h-4 w-20" />
                      </TableCell>
                    ))}
                  </TableRow>
                ))
              : events.map((event) => (
                  <TableRow
                    key={event.pid}
                    data-row=""
                    tabIndex={0}
                    aria-haspopup="dialog"
                    aria-label={label(event)}
                    className="cursor-pointer outline-none focus-visible:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
                    onClick={(click) => onOpen(event, click.currentTarget)}
                    onKeyDown={(key) => rowKeys(key, () => onOpen(event, key.currentTarget))}
                  >
                    <TableCell className="py-2.5 text-muted-foreground tabular-nums">
                      <time dateTime={event.firstAt} dir="ltr">
                        {formatDateTime(event.firstAt)}
                      </time>
                    </TableCell>
                    <TableCell>{name(event)}</TableCell>
                    <TableCell>
                      <Who actor={event.actor} />
                    </TableCell>
                    <TableCell className="max-w-48 truncate">
                      {event.organization ? (
                        <Link to={`/clients/${event.organization.pid}`} className="hover:underline" onClick={(click) => click.stopPropagation()}>
                          {event.organization.name}
                        </Link>
                      ) : (
                        none
                      )}
                    </TableCell>
                    <TableCell>{event.country ? <Country code={event.country} /> : none}</TableCell>
                    <TableCell>
                      {event.network ? (
                        <bdi dir="ltr" className="font-mono text-muted-foreground text-xs">
                          {event.network}
                        </bdi>
                      ) : (
                        none
                      )}
                    </TableCell>
                    <TableCell className="text-muted-foreground">{deviceText(event.device) ?? none}</TableCell>
                    <TableCell className="text-end tabular-nums">
                      {event.count > 1 ? <bdi dir="ltr">{m.log_count({ count: formatNumber(event.count) })}</bdi> : none}
                    </TableCell>
                  </TableRow>
                ))}
          </TableBody>
        </Table>
      </div>
    </>
  ) : (
    <>
      <ul className="divide-y rounded-[inherit] bg-card" aria-label={m.audit_tab_activity()} data-rows="">
        {!events
          ? Array.from({ length: 5 }, (_, row) => (
              <li key={row} className="flex flex-col gap-2 p-4">
                <Skeleton className="h-4 w-44" />
                <Skeleton className="h-4 w-32" />
              </li>
            ))
          : events.map((event) => (
              <li key={event.pid}>
                <button
                  type="button"
                  data-row=""
                  aria-haspopup="dialog"
                  aria-label={label(event)}
                  className="flex w-full flex-col gap-1.5 p-4 text-start text-sm outline-none focus-visible:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
                  onClick={(click) => onOpen(event, click.currentTarget)}
                  onKeyDown={(key) => {
                    if (key.key === 'ArrowDown' || key.key === 'ArrowUp') rowKeys(key, () => {})
                  }}
                >
                  {name(event)}
                  <Who actor={event.actor} />
                  <span className="flex flex-wrap gap-x-3 text-muted-foreground text-xs">
                    <time dateTime={event.firstAt} dir="ltr">
                      {formatDateTime(event.firstAt)}
                    </time>
                    {event.country && <Country code={event.country} />}
                  </span>
                </button>
              </li>
            ))}
      </ul>
    </>
  )
}
