import { Badge } from '@/components/ui/badge'
import { cn } from '@/lib/utils'
import { SeasonLogo } from '@/season/SeasonLogo'
import { m } from '../paraglide/messages'

export function StaffBadge({ className }: { className?: string }) {
  return (
    <Badge
      size="sm"
      variant="outline"
      className={cn('border-primary/50 bg-primary/10 font-bold text-primary uppercase tracking-widest dark:bg-primary/15', className)}
    >
      {m.staff_badge()}
    </Badge>
  )
}

export function Mark({ className }: { className?: string }) {
  return (
    <span className={cn('grid size-8 shrink-0 place-items-center', className)}>
      <SeasonLogo className="size-full" />
    </span>
  )
}
