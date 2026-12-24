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

const severity: Record<Severity, { icon: typeof Alert02Icon; label: () => string; tone: string }> = {
  high: { icon: Alert02Icon, label: m.attention_severity_high, tone: 'text-destructive-foreground' },
  medium: { icon: Notification03Icon, label: m.attention_severity_medium, tone: 'text-warning-foreground' },
  low: { icon: InformationCircleIcon, label: m.attention_severity_low, tone: 'text-muted-foreground' },
}

type Row = { item: AttentionItem; described: Described }

export function AttentionStrip() {
  const { current } = usePanel()
  const { status, items } = useAttention()
  const narrow = useMediaQuery('(max-width: 639px)')
  const [open, setOpen] = useState(false)

  if (!current || !canManage(current)) return null
  if (status === 'loading') return <Skeleton aria-hidden="true" className="h-17 rounded-xl motion-reduce:animate-none" />

  const rows = items.flatMap((item): Row[] => {
    const described = describe(item, current.pid)
    return described ? [{ item, described }] : []
  })
  if (!rows.length) return null

  const shown = narrow ? 1 : 2
  const rest = rows.slice(shown)

  return (
    <section aria-labelledby="attention-title" className={`${surface} flex flex-col gap-1 p-3 sm:p-5`}>
      <h2 id="attention-title" className="flex items-center gap-2.5 px-2 pb-1 font-semibold text-muted-foreground">
        {m.attention_title()}
        <Badge variant="secondary">{formatNumber(rows.length)}</Badge>
      </h2>
      <Collapsible open={open} onOpenChange={setOpen}>
        <ul className="flex flex-col">
          {rows.slice(0, shown).map((row) => (
            <li key={row.item.key} className="border-t first:border-t-0">
              <AttentionRow {...row} />
            </li>
          ))}
        </ul>
        {!!rest.length && (
          <CollapsiblePanel>
            <ul className="flex flex-col">
              {rest.map((row) => (
                <li key={row.item.key} className="border-t">
                  <AttentionRow {...row} />
                </li>
              ))}
            </ul>
          </CollapsiblePanel>
        )}
        {!!rest.length && (
          <CollapsibleTrigger render={<Button variant="ghost" size="sm" className="mt-1 max-sm:min-h-11" />}>
            {open ? m.attention_less() : m.attention_more({ count: formatNumber(rest.length) })}
            <HugeiconsIcon
              icon={ArrowDown01Icon}
              className={`transition-transform motion-reduce:transition-none ${open ? 'rotate-180' : ''}`}
              aria-hidden="true"
            />
          </CollapsibleTrigger>
        )}
      </Collapsible>
    </section>
  )
}

function AttentionRow({ item, described }: Row) {
  const { dismiss } = useAttention()
  const [failed, setFailed] = useState(false)
  const [busy, setBusy] = useState(false)
  const { icon, label, tone } = severity[item.severity] ?? severity.low

  const remove = () => {
    setBusy(true)
    setFailed(false)
    dismiss(item.key).catch(() => {
      setFailed(true)
      setBusy(false)
    })
  }

  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2 px-2 py-3">
      <div className="flex min-w-0 flex-1 basis-64 items-start gap-3">
        <HugeiconsIcon icon={icon} className={`mt-0.5 size-5 shrink-0 ${tone}`} aria-hidden="true" />
        <p className="min-w-0 wrap-anywhere">
          <span className="sr-only">{label()}: </span>
          {described.text}
        </p>
      </div>
      <div className="flex items-center gap-1.5 max-sm:w-full">
        <Button
          variant={item.severity === 'high' ? 'default' : 'outline'}
          className="max-sm:min-h-11 max-sm:flex-1"
          aria-label={described.actionName}
          render={<Link to={described.to} />}
        >
          {described.action}
        </Button>
        {item.dismissible && (
          <Button
            variant="ghost"
            size="icon"
            className="max-sm:size-11"
            disabled={busy}
            aria-label={m.attention_dismiss_named({ item: described.text })}
            onClick={remove}
          >
            <HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" />
          </Button>
        )}
      </div>
      {failed && (
        <p role="alert" className="w-full text-sm text-destructive-foreground">
          {m.attention_dismiss_failed()}
        </p>
      )}
    </div>
  )
}
