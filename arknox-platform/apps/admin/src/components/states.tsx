import { Alert02Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty'
import { cn } from '@/lib/utils'
import type { ErrorCode } from '../data'
import { errorText } from '../labels'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

type Props = { icon: IconSvgElement; title: string; description?: string; className?: string; children?: ReactNode }

export function EmptyState({ icon, title, description, className, children }: Props) {
  return (
    <Empty className={cn('gap-4 py-12 md:py-14', className)}>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Icon icon={icon} />
        </EmptyMedia>
        <EmptyTitle className="text-lg">{title}</EmptyTitle>
        {description && <EmptyDescription>{description}</EmptyDescription>}
      </EmptyHeader>
      {children && <EmptyContent>{children}</EmptyContent>}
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
