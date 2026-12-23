import { Alert02Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { Icon } from '../components/Icon'
import { EmptyState } from '../components/states'
import { m } from '../paraglide/messages'

/** Shown in place of the whole app when a screen fails to draw or its code cannot be loaded. */
export function Crash() {
  return (
    <main role="alert" className="grid min-h-svh place-items-center p-4">
      <EmptyState icon={Alert02Icon} title={m.crash_title()} description={m.crash_description()}>
        <Button onClick={() => window.location.reload()}>
          <Icon icon={RefreshIcon} />
          {m.quote_reload()}
        </Button>
      </EmptyState>
    </main>
  )
}
