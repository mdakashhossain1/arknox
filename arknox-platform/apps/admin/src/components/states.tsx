import { Alert02Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty'
import { cn } from '@/lib/utils'
import type { ErrorCode } from '../data'
import { errorText } from '../labels'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

type Props = {
  icon: IconSvgElement
  title: string
  description?: string
  action?: ReactNode
  className?: string
  children?: ReactNode
}

const dots =
  'bg-[radial-gradient(color-mix(in_oklab,var(--foreground)_16%,transparent)_1px,transparent_1px)] bg-size-[18px_18px] mask-[radial-gradient(ellipse_at_center,black_15%,transparent_72%)]'

export function EmptyState({ icon, title, description, action, className, children }: Props) {
  return (
    <Empty className={cn('relative isolate gap-5 overflow-hidden py-14 md:py-20', className)}>
      <div aria-hidden="true" className={cn('pointer-events-none absolute inset-0 -z-10', dots)} />
      <EmptyHeader className="gap-1">
        <div className="relative mb-7 grid size-36 place-items-center">
          <span aria-hidden="true" className="absolute size-36 rounded-full border border-primary/10" />
          <span aria-hidden="true" className="absolute size-24 rounded-full border border-primary/15" />
          <span className="relative grid size-16 place-items-center rounded-2xl border border-primary/20 bg-accent text-primary shadow-sm">
            <Icon icon={icon} className="size-8" />
          </span>
        </div>
        <EmptyTitle className="text-lg">{title}</EmptyTitle>
        {description && <EmptyDescription>{description}</EmptyDescription>}
      </EmptyHeader>
      {(action || children) && (
        <EmptyContent>
          {action}
          {children}
        </EmptyContent>
      )}
    </Empty>
  )
}

/** Under a client picker whose list did not load, so it does not look as if there were no clients. */
export function ClientsFailure({ onRetry }: { onRetry: () => void }) {
  return (
    <p role="alert" className="flex flex-wrap items-center gap-x-2 text-destructive-foreground text-xs">
      {m.clients_load_failed()}
      <Button type="button" variant="link" size="xs" onClick={onRetry}>
        {m.retry()}
      </Button>
    </p>
  )
}

export function LoadFailure({ error, onRetry, className }: { error: ErrorCode; onRetry: () => void; className?: string }) {
  return (
    <div role="alert">
      <EmptyState icon={Alert02Icon} title={m.load_failed()} description={errorText[error]()} className={className}>
        <Button variant="outline" onClick={onRetry}>
          <Icon icon={RefreshIcon} />
          {m.retry()}
        </Button>
      </EmptyState>
    </div>
  )
}
