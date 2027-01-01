import { ArrowRight01Icon, SecurityCheckIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback } from 'react'
import { Link } from 'react-router'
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
    <div className="flex flex-wrap items-center gap-4 rounded-xl border bg-window px-5 py-4">
      <HugeiconsIcon icon={SecurityCheckIcon} className="size-6 shrink-0" aria-hidden="true" />
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <p className="font-semibold">{m.identity_notice_title()}</p>
        <p className="text-sm text-muted-foreground">{m.identity_notice_text()}</p>
      </div>
      <Button variant="outline" render={<Link to={`/o/${current.pid}/identity`} />}>
        {m.identity_notice_action()}
        <HugeiconsIcon icon={ArrowRight01Icon} className="rtl:-scale-x-100" aria-hidden="true" />
      </Button>
    </div>
  )
}
