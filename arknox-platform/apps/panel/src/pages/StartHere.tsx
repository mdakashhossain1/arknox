import { ArrowRight01Icon, Tick02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { cn } from '@/lib/utils'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { canManage, usePanel } from '../shell/panel'
import { ResendVerification } from './ResendVerification'

type State = 'done' | 'current' | 'later'
type Step = {
  id: string
  state: State
  title: string
  action?: ReactNode
}

export function StartHere() {
  const { user, current, keys, reloadKeys } = usePanel()
  if (!current) return null

  const manages = canManage(current)
  if (!manages && user.email_verified) return null

  if (manages && !keys?.data) {
    if (keys?.error) {
      return (
        <Card role="alert" className="flex flex-row flex-wrap items-center justify-between gap-3 px-5 py-4">
          <p className="text-sm">{keys.error}</p>
          <Button variant="outline" size="sm" onClick={() => void reloadKeys()}>
            {m.retry()}
          </Button>
        </Card>
      )
    }
    return <Skeleton className="h-32 rounded-xl motion-reduce:animate-none" />
  }

  const created = !!keys?.data?.length
  const used = !!keys?.data?.some((key) => key.last_used_at)
  if (user.email_verified && created && used) return null

  const keysPath = `/o/${current.pid}/keys`
  const steps: Step[] = [
    {
      id: 'email',
      state: user.email_verified ? 'done' : 'current',
      title: user.email_verified ? m.step_email_done() : m.step_email(),
      action: user.email_verified ? undefined : <ResendVerification />,
    },
  ]

  if (manages) {
    steps.push(
      {
        id: 'create',
        state: created ? 'done' : user.email_verified ? 'current' : 'later',
        title: created ? m.step_key_done() : user.email_verified ? m.keys_create() : m.step_key_needs_email(),
        action:
          !created && user.email_verified ? (
            <Button size="sm" render={<Link to={keysPath} state={{ create: true }} />}>
              {m.keys_create()}
              <HugeiconsIcon icon={ArrowRight01Icon} className="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
            </Button>
          ) : undefined,
      },
      {
        id: 'use',
        state: used ? 'done' : created ? 'current' : 'later',
        title: used ? m.step_use_done() : m.step_use(),
        action:
          !used && created ? (
            <Button size="sm" variant="outline" render={<Link to={keysPath} />}>
              {m.step_use_action()}
              <HugeiconsIcon icon={ArrowRight01Icon} className="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
            </Button>
          ) : undefined,
      },
    )
  }

  const doneCount = steps.filter((step) => step.state === 'done').length
  const pct = Math.round((doneCount / steps.length) * 100)
  const active = steps.find((step) => step.state === 'current')

  return (
    <Card className="overflow-hidden">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b bg-muted/25 px-5 py-3.5">
        <div className="flex items-center gap-2.5">
          <h2 id="start-here" className="text-sm font-semibold text-foreground">
            {m.start_here()}
          </h2>
          <Badge variant="secondary" size="sm" className="tabular-nums">
            {m.home_step_progress({ done: formatNumber(doneCount), total: formatNumber(steps.length) })}
          </Badge>
        </div>
        <div className="flex items-center gap-2.5">
          <div className="h-1.5 w-28 overflow-hidden rounded-full bg-border/80 sm:w-40" aria-hidden="true">
            <div className="h-full rounded-full bg-primary transition-[width] duration-300" style={{ width: `${pct}%` }} />
          </div>
          <span className="text-xs font-medium text-muted-foreground tabular-nums">{pct}%</span>
        </div>
      </div>

      <ol
        aria-labelledby="start-here"
        className={cn('grid gap-3 p-4 sm:p-5', steps.length > 1 ? 'md:grid-cols-3' : 'grid-cols-1')}
      >
        {steps.map((step, index) => (
          <li
            key={step.id}
            aria-current={step === active ? 'step' : undefined}
            className={cn(
              'flex flex-col justify-between gap-3 rounded-xl border p-4 transition-colors',
              step.state === 'done' && 'border-success/25 bg-success/5',
              step.state === 'current' && 'border-primary/35 bg-accent/30',
              step.state === 'later' && 'border-border/80 bg-muted/20',
            )}
          >
            <div className="flex items-start gap-3">
              <Marker state={step.state} number={index + 1} />
              <div className="flex min-w-0 flex-1 flex-col gap-0.5 pt-0.5">
                <span
                  className={cn(
                    'text-sm leading-snug font-semibold',
                    step.state === 'later' && 'font-medium text-muted-foreground',
                  )}
                >
                  {step.title}
                </span>
                {step.state === 'done' && (
                  <span className="text-xs font-medium text-success-foreground">{m.step_done()}</span>
                )}
              </div>
            </div>
            {step.action && <div className="ps-9">{step.action}</div>}
          </li>
        ))}
      </ol>
    </Card>
  )
}

const markers: Record<State, string> = {
  done: 'border-success bg-success text-white',
  current: 'border-primary bg-primary text-primary-foreground',
  later: 'border-border bg-background text-muted-foreground',
}

function Marker({ state, number }: { state: State; number: number }) {
  return (
    <span className={`grid size-6 shrink-0 place-items-center rounded-full border text-xs font-bold ${markers[state]}`}>
      {state === 'done' ? (
        <>
          <HugeiconsIcon icon={Tick02Icon} className="size-3.5" strokeWidth={2.5} aria-hidden="true" />
          <span className="sr-only">{m.step_done()}</span>
        </>
      ) : (
        formatNumber(number)
      )}
    </span>
  )
}
