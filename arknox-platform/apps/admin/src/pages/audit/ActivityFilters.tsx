import { Calendar03Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { Calendar } from '@/components/ui/calendar'
import { Popover, PopoverPopup, PopoverTrigger } from '@/components/ui/popover'
import { cn } from '@/lib/utils'
import { calendarLocales } from '../../components/calendarLocales'
import { FilterSelect } from '../../components/FilterSelect'
import { Icon } from '../../components/Icon'
import { activityEvents, type Client, type Staff } from '../../data'
import { formatDate } from '../../format'
import { m } from '../../paraglide/messages'
import { getLocale, getTextDirection } from '../../paraglide/runtime'
import { eventLabel } from './labels'

export type ActivityFilterValues = { event: string; actor: string; organization: string; from: string; to: string }

type Props = {
  filters: ActivityFilterValues
  staff: Staff[]
  clients: Client[]
  onChange: (changes: Partial<ActivityFilterValues>) => void
  stacked?: boolean
}

const today = new Date()
const toDay = (date?: Date) => (date ? new Intl.DateTimeFormat('en-CA').format(date) : '')
const fromDay = (day: string) => (day ? new Date(`${day}T00:00:00`) : undefined)

export function ActivityFilters({ filters, staff, clients, onChange, stacked }: Props) {
  const width = stacked ? 'w-full' : 'w-auto'
  const from = fromDay(filters.from)
  const to = fromDay(filters.to)
  const range = from ? (to && filters.to !== filters.from ? `${formatDate(filters.from)} – ${formatDate(filters.to)}` : formatDate(filters.from)) : m.filter_any_date()
  const known = new Set(clients.map((client) => client.pid))

  return (
    <>
      <FilterSelect
        className={cn(width, 'min-w-40')}
        label={m.log_filter_event()}
        value={filters.event || 'all'}
        onChange={(value) => onChange({ event: value === 'all' ? '' : value })}
        items={[{ value: 'all', label: m.filter_all() }, ...activityEvents.map((value) => ({ value, label: eventLabel[value]() }))]}
      />
      <FilterSelect
        className={cn(width, 'min-w-40')}
        label={m.column_who()}
        value={filters.actor || 'all'}
        onChange={(value) => onChange({ actor: value === 'all' ? '' : value })}
        items={[
          { value: 'all', label: m.filter_all() },
          { value: 'staff', label: m.filter_any_staff() },
          { value: 'customer', label: m.filter_any_customer() },
          ...staff.filter((person) => person.name).map((person) => ({ value: person.pid, label: person.name })),
        ]}
      />
      <FilterSelect
        className={cn(width, 'min-w-40')}
        label={m.log_filter_organization()}
        value={filters.organization || 'all'}
        onChange={(value) => onChange({ organization: value === 'all' ? '' : value })}
        items={[
          { value: 'all', label: m.filter_all() },
          ...clients.map((client) => ({ value: client.pid, label: client.name })),
          ...(filters.organization && !known.has(filters.organization) ? [{ value: filters.organization, label: filters.organization }] : []),
        ]}
      />
      <Popover>
        <PopoverTrigger render={<Button variant="outline" className={cn(width, 'justify-start bg-card font-normal')} />}>
          <Icon icon={Calendar03Icon} />
          {range}
        </PopoverTrigger>
        <PopoverPopup align="start">
          <Calendar
            mode="range"
            locale={calendarLocales[getLocale()]}
            dir={getTextDirection()}
            disabled={{ after: today }}
            defaultMonth={from}
            selected={{ from, to }}
            onSelect={(next) => onChange({ from: toDay(next?.from), to: toDay(next?.to) })}
          />
        </PopoverPopup>
      </Popover>
    </>
  )
}
