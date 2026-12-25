import { cn } from '@/lib/utils'
import { FilterSelect } from '../../components/FilterSelect'
import { activityEvents, type Client, type Staff } from '../../data'
import { m } from '../../paraglide/messages'
import { eventLabel } from './labels'

export type ActivityFilterValues = { event: string; actor: string; organization: string }

type Props = {
  filters: ActivityFilterValues
  staff: Staff[]
  clients: Client[]
  onChange: (changes: Partial<ActivityFilterValues>) => void
  stacked?: boolean
}

export function ActivityFilters({ filters, staff, clients, onChange, stacked }: Props) {
  const width = stacked ? 'w-full' : 'w-auto'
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
    </>
  )
}
