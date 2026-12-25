import type { IconSvgElement } from '@hugeicons/react'
import { HugeiconsIcon } from '@hugeicons/react'
import type { ReactNode } from 'react'
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty'
import { cn } from '@/lib/utils'

type Props = { icon: IconSvgElement; title: string; description?: string; className?: string; children?: ReactNode }

const dots =
  'bg-[radial-gradient(color-mix(in_oklab,var(--foreground)_16%,transparent)_1px,transparent_1px)] bg-size-[18px_18px] mask-[radial-gradient(ellipse_at_center,black_15%,transparent_72%)]'

export function EmptyState({ icon, title, description, className, children }: Props) {
  return (
    <Empty className={cn('relative isolate gap-5 overflow-hidden py-14 md:py-20', className)}>
      <div aria-hidden="true" className={cn('pointer-events-none absolute inset-0 -z-10', dots)} />
      <EmptyHeader className="gap-1">
        <div className="relative mb-7 grid size-36 place-items-center">
          <span aria-hidden="true" className="absolute size-36 rounded-full border border-primary/10" />
          <span aria-hidden="true" className="absolute size-24 rounded-full border border-primary/15" />
          <span className="relative grid size-16 place-items-center rounded-2xl border border-primary/20 bg-accent text-primary shadow-sm">
            <HugeiconsIcon icon={icon} strokeWidth={1.8} className="size-8" aria-hidden="true" />
          </span>
        </div>
        <EmptyTitle className="text-lg">{title}</EmptyTitle>
        {description && <EmptyDescription>{description}</EmptyDescription>}
      </EmptyHeader>
      {children && <EmptyContent>{children}</EmptyContent>}
    </Empty>
  )
}
