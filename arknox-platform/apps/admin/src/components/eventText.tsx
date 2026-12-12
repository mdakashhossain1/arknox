import { Badge } from '@/components/ui/badge'
import type { AuditEvent } from '../data'
import { m } from '../paraglide/messages'

export function ActorKind({ kind }: { kind: AuditEvent['actor']['kind'] }) {
  return (
    <Badge size="sm" variant={kind === 'staff' ? 'outline' : 'secondary'}>
      {kind === 'staff' ? m.actor_staff() : m.actor_customer()}
    </Badge>
  )
}
