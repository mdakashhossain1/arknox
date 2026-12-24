import { Calendar03Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { Calendar } from '@/components/ui/calendar'
import { Popover, PopoverPopup, PopoverTrigger } from '@/components/ui/popover'
import { cn } from '@/lib/utils'
import { FilterSelect } from '../../components/FilterSelect'
import { calendarLocales } from '../../components/calendarLocales'
import { Icon } from '../../components/Icon'
import { SearchInput } from '../../components/SearchInput'
import { auditActions, type Staff } from '../../data'
import { formatDate } from '../../format'
import { actionLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { getLocale, getTextDirection } from '../../paraglide/runtime'


export type Filters = { actor: string; action: string; organization: string; from: string; to: string }

type Props = {
  filters: Filters
  staff: Staff[]
  everyone: boolean
  onChange: (changes: Partial<Filters>) => void
  stacked?: boolean
}

const today = new Date()
const toDay = (date?: Date) => (date ? new Intl.DateTimeFormat('en-CA').format(date) : '')
const fromDay = (day: string) => (day ? new Date(`${day}T00:00:00`) : undefined)

export function AuditFilters({ filters, staff, everyone, onChange, stacked }: Props) {
  const width = stacked ? 'w-full' : 'w-auto'
  const from = fromDay(filters.from)
  const to = fromDay(filters.to)
  const range = from ? (to && filters.to !== filters.from ? `${formatDate(filters.from)} – ${formatDate(filters.to)}` : formatDate(filters.from)) : m.filter_any_date()

  return (
    <>
      <SearchInput
        className={stacked ? 'w-full' : 'w-56'}
        placeholder={m.filter_organization()}
        value={filters.organization}
        onChange={(organization) => onChange({ organization })}
      />
      {everyone && (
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
      )}
      <FilterSelect
        className={cn(width, 'min-w-40')}
        label={m.column_action()}
        value={filters.action || 'all'}
        onChange={(value) => onChange({ action: value === 'all' ? '' : value })}
        items={[{ value: 'all', label: m.filter_all() }, ...auditActions.map((value) => ({ value, label: actionLabel[value]() }))]}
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
