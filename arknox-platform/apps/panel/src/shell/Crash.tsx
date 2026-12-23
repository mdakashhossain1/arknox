import { Alert02Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'
import { Message } from './Page'

/** Shown in place of the whole panel when a screen fails to draw or its code cannot be loaded. */
export function Crash() {
  return (
    <main role="alert" className="grid min-h-svh place-items-center p-4">
      <Message icon={Alert02Icon} title={m.crash_title()} heading>
        <p className="text-muted-foreground">{m.crash_description()}</p>
        <Button onClick={() => window.location.reload()}>
          <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
          {m.crash_reload()}
        </Button>
      </Message>
    </main>
  )
}
