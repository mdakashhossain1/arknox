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
    <div
      role="region"
      aria-label={m.identity_notice_title()}
      className="flex flex-wrap items-center gap-3.5 rounded-xl border border-warning/35 border-s-4 border-s-warning bg-warning/7 px-4 py-3.5 sm:px-5 dark:border-warning/30 dark:border-s-warning dark:bg-warning/8"
    >
      <span className="flex size-10 shrink-0 items-center justify-center rounded-lg bg-warning/15 text-warning-foreground">
        <HugeiconsIcon icon={UserIdVerificationIcon} className="size-5.5" aria-hidden="true" />
      </span>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <div className="flex flex-wrap items-center gap-2">
          <p className="text-sm font-bold text-foreground sm:text-base">{m.identity_notice_title()}</p>
          <Badge variant="warning" size="sm">
            {m.home_mandatory_badge()}
          </Badge>
        </div>
        <p className="text-xs text-muted-foreground sm:text-sm">{m.identity_notice_text()}</p>
      </div>
      <Button size="sm" className="font-semibold max-sm:w-full" render={<Link to={`/o/${current.pid}/identity`} />}>
        {m.identity_notice_action()}
        <HugeiconsIcon icon={ArrowRight01Icon} className="rtl:-scale-x-100" aria-hidden="true" />
      </Button>
    </div>
  )
}
