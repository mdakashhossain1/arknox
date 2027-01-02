import { ArrowRight01Icon, UserIdVerificationIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { usePanel } from '../shell/panel'
import { identitySource } from './source'

export function IdentityNotice() {
  const { current } = usePanel()
  const load = useCallback((pid: string) => identitySource.status(pid), [])
  const { data } = useSource(current?.pid, load)
  if (!current || !data?.available || data.proof?.status === 'verified') return null

  return (
    <div className="flex flex-wrap items-center gap-3.5 rounded-xl border bg-card px-4 py-3.5 sm:px-5">
      <span className="flex size-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
        <HugeiconsIcon icon={UserIdVerificationIcon} className="size-5.5" aria-hidden="true" />
      </span>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <div className="flex flex-wrap items-center gap-2">
          <p className="text-sm font-semibold sm:text-[0.9375rem]">{m.identity_notice_title()}</p>
          <Badge variant="warning" size="sm">
            {m.home_mandatory_badge()}
          </Badge>
        </div>
        <p className="text-xs text-muted-foreground sm:text-sm">{m.identity_notice_text()}</p>
      </div>
      <Button variant="outline" size="sm" className="max-sm:w-full" render={<Link to={`/o/${current.pid}/identity`} />}>
        {m.identity_notice_action()}
        <HugeiconsIcon icon={ArrowRight01Icon} className="rtl:-scale-x-100" aria-hidden="true" />
      </Button>
    </div>
  )
}
