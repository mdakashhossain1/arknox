import { cn } from '@/lib/utils'
import { FilterSelect } from '../../components/FilterSelect'
import { SearchInput } from '../../components/SearchInput'
import { auditActions, type Staff } from '../../data'
import { actionLabel } from '../../labels'
import { m } from '../../paraglide/messages'

export type Filters = { actor: string; action: string; organization: string }

type Props = {
  filters: Filters
  staff: Staff[]
  everyone: boolean
  onChange: (changes: Partial<Filters>) => void
  stacked?: boolean
}

export function AuditFilters({ filters, staff, everyone, onChange, stacked }: Props) {
  const width = stacked ? 'w-full' : 'w-auto'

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
    </>
  )
}
