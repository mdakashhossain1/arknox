import { Search01Icon } from '@hugeicons/core-free-icons'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { usePageTitle } from '../usePageTitle'
import { EmptyState } from '../components/states'
import { m } from '../paraglide/messages'

export function NotFound() {
  usePageTitle(m.error_not_found())
  return (
    <EmptyState icon={Search01Icon} title={m.error_not_found()} description={m.not_found_hint()}>
      <Button variant="outline" render={<Link to="/" />}>
        {m.nav_home()}
      </Button>
    </EmptyState>
  )
}
