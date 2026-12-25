import { Clock01Icon, FileSearchIcon, FolderOpenIcon, SecurityLockIcon, UserGroupIcon, UserShield01Icon, Wallet01Icon } from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import { Badge } from '@/components/ui/badge'
import { Progress } from '@/components/ui/progress'
import { Icon } from '../components/Icon'
import { formatMoney, formatNumber } from '../format'
import { m } from '../paraglide/messages'

function Stat({ icon, label, value }: { icon: IconSvgElement; label: string; value: string }) {
  return (
    <div className="flex min-w-0 flex-col gap-1.5 rounded-lg border bg-background p-3">
      <span className="flex items-center gap-1.5 text-muted-foreground text-xs">
        <Icon icon={icon} className="size-4 shrink-0" />
        <span className="truncate">{label}</span>
      </span>
      <span className="truncate font-semibold text-lg tabular-nums">{value}</span>
    </div>
  )
}

export function SamplePreview() {
  return (
    <div className="flex max-w-xl flex-col gap-6">
      <figure className="flex flex-col gap-3" aria-label={m.authside_preview_label()}>
        <div className="overflow-hidden rounded-xl border bg-card shadow-sm">
          <div className="flex items-center gap-3 border-b bg-muted px-4 py-2.5">
            <span className="flex gap-1.5" aria-hidden="true">
              <span className="size-2.5 rounded-full bg-muted-foreground/30" />
              <span className="size-2.5 rounded-full bg-muted-foreground/30" />
              <span className="size-2.5 rounded-full bg-muted-foreground/30" />
            </span>
            <Badge size="sm" variant="outline" className="ms-auto">
              {m.authside_sample()}
            </Badge>
          </div>
          <div className="flex flex-col gap-4 p-4">
            <div className="grid grid-cols-3 gap-3">
              <Stat icon={UserGroupIcon} label={m.authside_clients()} value={formatNumber(128)} />
              <Stat icon={FolderOpenIcon} label={m.authside_projects()} value={formatNumber(42)} />
              <Stat icon={Wallet01Icon} label={m.authside_billing()} value={formatMoney(1248000, 'USD', { maximumFractionDigits: 0 })} />
            </div>
            <div className="flex flex-col gap-2 rounded-lg border bg-background p-3">
              <div className="flex items-center justify-between gap-3 text-sm">
                <span className="font-medium">{m.authside_approvals()}</span>
                <span className="text-muted-foreground text-xs">{m.authside_waiting({ count: formatNumber(3) })}</span>
              </div>
              <Progress value={60} aria-label={m.authside_approvals()} />
            </div>
            <div className="flex items-center justify-between gap-3 rounded-lg border bg-background p-3 text-sm">
              <span className="flex items-center gap-2 font-medium">
                <Icon icon={Clock01Icon} className="size-4 text-muted-foreground" />
                {m.authside_jobs()}
              </span>
              <Badge size="sm" variant="success">
                {m.authside_jobs_ok()}
              </Badge>
            </div>
          </div>
        </div>
        <figcaption className="text-muted-foreground text-xs">{m.authside_caption()}</figcaption>
      </figure>
      <ul className="grid grid-cols-3 gap-4 text-sm">
        {[
          { icon: SecurityLockIcon, label: m.authside_trust_code() },
          { icon: FileSearchIcon, label: m.authside_trust_log() },
          { icon: UserShield01Icon, label: m.authside_trust_roles() },
        ].map(({ icon, label }) => (
          <li key={label} className="flex flex-col items-start gap-2">
            <span className="grid size-9 place-items-center rounded-lg bg-primary/10 text-primary dark:bg-primary/15">
              <Icon icon={icon} className="size-5" />
            </span>
            <span className="font-medium">{label}</span>
          </li>
        ))}
      </ul>
    </div>
  )
}
