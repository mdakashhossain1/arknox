import { Alert02Icon, ArrowDown01Icon, Cancel01Icon, InformationCircleIcon, Notification03Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from '@/components/ui/collapsible'
import { Skeleton } from '@/components/ui/skeleton'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { surface } from '../shell/Page'
import { canManage, usePanel } from '../shell/panel'
import { useMediaQuery } from '../useMediaQuery'
import { useAttention } from './context'
import { describe, type Described } from './describe'
import type { AttentionItem, Severity } from './types'

const severity: Record<Severity, { icon: typeof Alert02Icon; label: () => string; iconWrap: string; badge: 'error' | 'warning' | 'secondary' }> = {
  high: {
    icon: Alert02Icon,
    label: m.attention_severity_high,
    iconWrap: 'bg-destructive/10 text-destructive-foreground',
    badge: 'error',
  },
  medium: {
    icon: Notification03Icon,
    label: m.attention_severity_medium,
    iconWrap: 'bg-warning/12 text-warning-foreground',
    badge: 'warning',
  },
  low: {
    icon: InformationCircleIcon,
    label: m.attention_severity_low,
    iconWrap: 'bg-muted text-muted-foreground',
    badge: 'secondary',
  },
}

type Row = { item: AttentionItem; described: Described }

export function AttentionStrip() {
  const { current } = usePanel()
  const { status, items } = useAttention()
  const narrow = useMediaQuery('(max-width: 639px)')
  const [open, setOpen] = useState(false)

  if (!current || !canManage(current)) return null
  if (status === 'loading') return <Skeleton aria-hidden="true" className="h-14 rounded-xl motion-reduce:animate-none" />

  const rows = items.flatMap((item): Row[] => {
    const described = describe(item, current.pid)
    return described ? [{ item, described }] : []
  })
  if (!rows.length) return null

  const shown = narrow ? 1 : 2
  const rest = rows.slice(shown)

  return (
    <section aria-labelledby="attention-title" className={`${surface} overflow-hidden`}>
      <div className="flex items-center justify-between gap-2 border-b bg-muted/30 px-4 py-2.5 sm:px-5">
        <h2 id="attention-title" className="flex items-center gap-2 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {m.attention_title()}
          <Badge variant="secondary" size="sm">
            {formatNumber(rows.length)}
          </Badge>
        </h2>
        {!!rest.length && (
          <Collapsible open={open} onOpenChange={setOpen}>
            <CollapsibleTrigger render={<Button variant="ghost" size="xs" />}>
              {open ? m.attention_less() : m.attention_more({ count: formatNumber(rest.length) })}
              <HugeiconsIcon
                icon={ArrowDown01Icon}
                className={`size-3.5 transition-transform motion-reduce:transition-none ${open ? 'rotate-180' : ''}`}
                aria-hidden="true"
              />
            </CollapsibleTrigger>
          </Collapsible>
        )}
      </div>
      <Collapsible open={open} onOpenChange={setOpen}>
        <ul className="divide-y">
          {rows.slice(0, shown).map((row) => (
            <li key={row.item.key}>
              <AttentionRow {...row} />
            </li>
          ))}
        </ul>
        {!!rest.length && (
          <CollapsiblePanel>
            <ul className="divide-y border-t">
              {rest.map((row) => (
                <li key={row.item.key}>
                  <AttentionRow {...row} />
                </li>
              ))}
            </ul>
          </CollapsiblePanel>
        )}
      </Collapsible>
    </section>
  )
}

function AttentionRow({ item, described }: Row) {
  const { dismiss } = useAttention()
  const { notify } = usePanel()
  const [busy, setBusy] = useState(false)
  const { icon, label, iconWrap, badge } = severity[item.severity] ?? severity.low

  const remove = () => {
    setBusy(true)
    dismiss(item.key).catch(() => {
      notify(m.attention_dismiss_failed(), 'error')
      setBusy(false)
    })
  }

  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 sm:px-5">
      <div className="flex min-w-0 flex-1 basis-60 items-center gap-3">
        <span className={`grid size-8 shrink-0 place-items-center rounded-full ${iconWrap}`}>
          <HugeiconsIcon icon={icon} className="size-4" aria-hidden="true" />
        </span>
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <p className="min-w-0 text-sm font-medium wrap-anywhere">
            <span className="sr-only">{label()}: </span>
            {described.text}
          </p>
          {item.kind === 'instalment_overdue' && (
            <Badge variant={badge} size="sm">
              {m.home_overdue_tag()}
            </Badge>
          )}
          {item.kind === 'payment_due' && (
            <Badge variant={badge} size="sm">
              {m.home_due_soon_tag()}
            </Badge>
          )}
        </div>
      </div>
      <div className="flex items-center gap-1.5 max-sm:w-full">
        <Button
          variant={item.severity === 'high' ? 'default' : 'outline'}
          size="sm"
          className="max-sm:flex-1"
          aria-label={described.actionName}
          render={<Link to={described.to} />}
        >
          {described.action}
        </Button>
        {item.dismissible && (
          <Button
            variant="ghost"
            size="icon-sm"
            disabled={busy}
            aria-label={m.attention_dismiss_named({ item: described.text })}
            onClick={remove}
          >
            <HugeiconsIcon icon={Cancel01Icon} className="size-4" aria-hidden="true" />
          </Button>
        )}
      </div>
    </div>
  )
}
