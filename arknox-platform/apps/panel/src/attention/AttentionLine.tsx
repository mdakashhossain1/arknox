import { Alert02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Link, useLocation } from 'react-router'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'
import { canManage, usePanel } from '../shell/panel'
import { useAttention } from './context'
import { describe } from './describe'

const seriousKinds = ['instalment_overdue']

/** Where the money is paid or counted already, so the line would only repeat the page. */
function onPaymentPage(path: string, base: string) {
  return path === `${base}/balance` || path.startsWith(`${base}/payments`) || path.startsWith(`${base}/projects/`)
}

/** One line under the top bar, on every page but Home and the payment pages, for what cannot wait. */
export function AttentionLine() {
  const { current } = usePanel()
  const { items } = useAttention()
  const { pathname } = useLocation()
  if (!current || !canManage(current)) return null

  const base = `/o/${current.pid}`
  if (pathname.replace(/\/$/, '') === base || onPaymentPage(pathname, base)) return null

  const described = items
    .filter((item) => seriousKinds.includes(item.kind))
    .map((item) => describe(item, current.pid))
    .find((found) => found)
  if (!described) return null

  return (
    <div role="region" aria-label={m.attention_line_label()} className="border-b bg-background px-4 sm:px-6 lg:px-8">
      <div className="mx-auto flex min-h-10 w-full max-w-7xl flex-wrap items-center gap-x-4 gap-y-1 py-1.5">
        <HugeiconsIcon icon={Alert02Icon} className="size-4.5 shrink-0 text-destructive-foreground" aria-hidden="true" />
        <p className="min-w-0 flex-1 basis-64 text-sm font-semibold wrap-anywhere">{described.text}</p>
        <Button size="sm" variant="outline" className="max-sm:min-h-11" aria-label={described.actionName} render={<Link to={described.to} />}>
          {described.action}
        </Button>
      </div>
    </div>
  )
}
