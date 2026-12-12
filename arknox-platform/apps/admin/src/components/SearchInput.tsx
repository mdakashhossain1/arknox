import { Cancel01Icon, Search01Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group'
import { cn } from '@/lib/utils'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

type Props = { value: string; onChange: (value: string) => void; placeholder: string; className?: string }

export function SearchInput({ value, onChange, placeholder, className }: Props) {
  return (
    <InputGroup className={cn('bg-card', className)}>
      <InputGroupInput
        type="search"
        aria-label={placeholder}
        placeholder={placeholder}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="[&::-webkit-search-cancel-button]:hidden"
      />
      <InputGroupAddon>
        <Icon icon={Search01Icon} />
      </InputGroupAddon>
      {value && (
        <InputGroupAddon align="inline-end">
          <Button variant="ghost" size="icon-xs" aria-label={m.clear_search()} onClick={() => onChange('')}>
            <Icon icon={Cancel01Icon} />
          </Button>
        </InputGroupAddon>
      )}
    </InputGroup>
  )
}
