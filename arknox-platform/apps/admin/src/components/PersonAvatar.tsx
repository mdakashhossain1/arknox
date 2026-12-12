import { Avatar, AvatarFallback } from '@/components/ui/avatar'
import { cn } from '@/lib/utils'
import { initials } from '../format'

export function PersonAvatar({ name, className }: { name: string; className?: string }) {
  return (
    <Avatar className={cn('size-8 shrink-0', className)}>
      <AvatarFallback className="bg-muted font-semibold text-foreground text-xs">{initials(name)}</AvatarFallback>
    </Avatar>
  )
}
