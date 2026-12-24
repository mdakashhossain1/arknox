import { Badge } from '@/components/ui/badge'
import type { ActivityActor } from '../../data'
import { formatCountry } from '../../format'
import { m } from '../../paraglide/messages'

/** The name is read from the account when the list is read; a deleted account has none. */
export function Who({ actor }: { actor: ActivityActor }) {
  return (
    <span className="flex flex-wrap items-center gap-2">
      <span className={actor.gone ? 'text-muted-foreground' : 'font-semibold'} dir="auto">
        {actor.gone ? m.log_account_gone() : (actor.name ?? '-')}
      </span>
      <Badge variant="outline" size="sm">
        {actor.kind === 'staff' ? m.log_actor_staff() : m.log_actor_customer()}
      </Badge>
    </span>
  )
}

export function Country({ code }: { code: string }) {
  return (
    <span className="flex flex-wrap items-center gap-x-1.5">
      {formatCountry(code)}
      <bdi dir="ltr" className="font-mono text-muted-foreground text-xs">
        {code}
      </bdi>
    </span>
  )
}
