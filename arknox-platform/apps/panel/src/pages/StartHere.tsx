import { Tick02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { surface } from '../shell/Page'
import { canManage, usePanel } from '../shell/panel'
import { ResendVerification } from './ResendVerification'

type State = 'done' | 'current' | 'later'
type Step = { id: string; state: State; body: ReactNode }

export function StartHere() {
  const { user, current, keys, reloadKeys } = usePanel()
  if (!current) return null

  const manages = canManage(current)
  if (!manages && user.email_verified) return null

  if (manages && !keys?.data) {
    if (keys?.error) {
      return (
        <div role="alert" className={`${surface} flex flex-wrap items-center justify-between gap-3 px-5 py-4`}>
          <p className="text-sm">{keys.error}</p>
          <Button variant="outline" size="sm" onClick={() => void reloadKeys()}>
            {m.retry()}
          </Button>
        </div>
      )
    }
    return <Skeleton className="h-18 rounded-xl motion-reduce:animate-none" />
  }

  const created = !!keys?.data?.length
  const used = !!keys?.data?.some((key) => key.last_used_at)
  if (user.email_verified && created && used) return null

  const keysPath = `/o/${current.pid}/keys`
  const steps: Step[] = [
    {
      id: 'email',
      state: user.email_verified ? 'done' : 'current',
      body: user.email_verified ? (
        <Label>{m.step_email_done()}</Label>
      ) : (
        <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1">
          <Label>{m.step_email()}</Label>
          <ResendVerification />
        </div>
      ),
    },
  ]
  if (manages) {
    steps.push(
      {
        id: 'create',
        state: created ? 'done' : user.email_verified ? 'current' : 'later',
        body: created ? (
          <Label>{m.step_key_done()}</Label>
        ) : user.email_verified ? (
          <div className="flex flex-wrap items-center gap-2">
            <Label>{m.keys_create()}</Label>
            <Button size="xs" variant="outline" render={<Link to={keysPath} state={{ create: true }} />}>
              {m.keys_create()}
            </Button>
          </div>
        ) : (
          <Label muted>{m.step_key_needs_email()}</Label>
        ),
      },
      {
        id: 'use',
        state: used ? 'done' : created ? 'current' : 'later',
        body: used ? (
          <Label>{m.step_use_done()}</Label>
        ) : created ? (
          <div className="flex flex-wrap items-center gap-2">
            <Label>{m.step_use()}</Label>
            <Button size="xs" variant="outline" render={<Link to={keysPath} />}>
              {m.step_use_action()}
            </Button>
          </div>
        ) : (
          <Label muted>{m.step_use()}</Label>
        ),
      },
    )
  }

  const doneCount = steps.filter((step) => step.state === 'done').length
  const pct = Math.round((doneCount / steps.length) * 100)
  const active = steps.find((step) => step.state === 'current')

  return (
    <section aria-labelledby="start-here" className={`${surface} flex flex-col gap-3 px-4 py-3.5 sm:px-5 lg:flex-row lg:items-center lg:gap-6`}>
      <div className="flex shrink-0 flex-col gap-1.5 lg:w-52">
        <div className="flex items-center justify-between gap-2 text-xs font-semibold">
          <h2 id="start-here" className="text-foreground">
            {m.start_here()}
          </h2>
          <span className="text-muted-foreground tabular-nums">
            {m.home_step_progress({ done: formatNumber(doneCount), total: formatNumber(steps.length) })}
          </span>
        </div>
        <div className="h-1.5 w-full overflow-hidden rounded-full bg-muted" aria-hidden="true">
          <div className="h-full rounded-full bg-primary transition-[width] duration-300" style={{ width: `${pct}%` }} />
        </div>
      </div>
      <ol className="flex flex-1 flex-col gap-2.5 lg:flex-row lg:items-center lg:gap-5">
        {steps.map((step, index) => (
          <li
            key={step.id}
            aria-current={step === active ? 'step' : undefined}
            className="flex min-w-0 items-center gap-2.5 lg:not-last:border-e lg:not-last:pe-5"
          >
            <Marker state={step.state} number={index + 1} />
            <div className="min-w-0 text-sm">{step.body}</div>
          </li>
        ))}
      </ol>
    </section>
  )
}

function Label({ muted, children }: { muted?: boolean; children: ReactNode }) {
  return <span className={`font-medium ${muted ? 'text-muted-foreground' : 'text-foreground'}`}>{children}</span>
}

const markers: Record<State, string> = {
  done: 'border-success bg-success text-white',
  current: 'border-primary bg-accent text-primary',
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
