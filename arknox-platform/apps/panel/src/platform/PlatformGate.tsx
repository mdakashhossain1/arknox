import { Logo } from '@/components/Logo'
import { RefreshIcon, Settings02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useEffect, useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { usePageTitle } from '../usePageTitle'
import { maintenanceEvent, PlatformContext, type PlatformStatus } from './status'

type Loaded = { status: PlatformStatus | null }

/** `fresh` goes past the browser's cache, which may still hold the answer from before. */
async function readStatus(fresh: boolean): Promise<PlatformStatus | null> {
  try {
    const response = await fetch(`/api/v1/platform?lang=${encodeURIComponent(getLocale())}`, fresh ? { cache: 'reload' } : undefined)
    if (!response.ok) return null
    const data: unknown = await response.json()
    // Anything else than the expected shape counts as unreadable, so the panel still works.
    const readable =
      typeof data === 'object' && data !== null && 'maintenance' in data && typeof data.maintenance === 'object' && data.maintenance !== null
    return readable ? (data as PlatformStatus) : null
  } catch {
    return null
  }
}

/**
 * Reads the platform status before the panel shows anything. While maintenance mode is on,
 * every page shows the maintenance notice instead.
 */
export function PlatformGate({ children }: { children: ReactNode }) {
  const [loaded, setLoaded] = useState<Loaded>()

  const load = useCallback((fresh: boolean) => {
    void readStatus(fresh).then((status) => setLoaded({ status }))
  }, [])

  useEffect(() => {
    load(false)
    const reload = () => load(true)
    window.addEventListener(maintenanceEvent, reload)
    return () => window.removeEventListener(maintenanceEvent, reload)
  }, [load])

  if (!loaded) {
    return (
      <div className="grid min-h-svh place-items-center">
        <Spinner className="size-8 text-muted-foreground" />
      </div>
    )
  }
  const { status } = loaded
  if (status?.maintenance.on) {
    return (
      <Maintenance
        title={status.maintenance.title}
        message={status.maintenance.message}
        onRetry={() => {
          setLoaded(undefined)
          load(true)
        }}
      />
    )
  }
  return <PlatformContext value={status}>{children}</PlatformContext>
}

function Maintenance({ title, message, onRetry }: { title: string; message: string; onRetry: () => void }) {
  usePageTitle(title || m.maintenance_title())

  return (
    <main className="grid min-h-svh place-items-center bg-window px-6 py-16">
      <div className="flex max-w-md flex-col items-center gap-4 text-center">
        <p className="flex items-center gap-2 text-2xl font-bold tracking-tight" dir="ltr">
          <Logo className="size-9" />
          Arknox
        </p>
        <span className="grid size-16 place-items-center rounded-2xl bg-accent text-primary">
          <HugeiconsIcon icon={Settings02Icon} className="size-8" aria-hidden="true" />
        </span>
        <h1 className="text-[1.75rem] leading-tight font-bold tracking-tight" dir="auto">
          {title || m.maintenance_title()}
        </h1>
        <p className="whitespace-pre-line text-muted-foreground" dir="auto">
          {message || m.maintenance_text()}
        </p>
        <Button variant="outline" className="mt-3" onClick={onRetry}>
          <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
          {m.retry()}
        </Button>
      </div>
    </main>
  )
}
