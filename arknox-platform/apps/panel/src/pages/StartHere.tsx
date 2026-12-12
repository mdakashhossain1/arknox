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
        <div role="alert" className={`${surface} flex flex-wrap items-center justify-between gap-3 p-5 sm:p-7`}>
          <p>{keys.error}</p>
          <Button variant="outline" onClick={() => void reloadKeys()}>
            {m.retry()}
          </Button>
        </div>
      )
    }
    return <Skeleton className="h-37.5 rounded-xl motion-reduce:animate-none" />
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
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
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
          <Button size="lg" className="font-semibold" render={<Link to={keysPath} state={{ create: true }} />}>
            {m.keys_create()}
          </Button>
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
          <Button size="lg" className="font-semibold" render={<Link to={keysPath} />}>
            {m.step_use_action()}
          </Button>
        ) : (
          <Label muted>{m.step_use()}</Label>
        ),
      },
    )
  }
  const active = steps.find((step) => step.state === 'current')

  return (
    <section aria-labelledby="start-here" className={`${surface} p-5 sm:p-7`}>
      <h2 id="start-here" className="font-semibold text-muted-foreground">
        {m.start_here()}
      </h2>
      <ol className="mt-4 flex flex-col md:mt-6 md:flex-row md:items-center">
        {steps.map((step, index) => (
          <li
            key={step.id}
            aria-current={step === active ? 'step' : undefined}
            className="flex flex-col md:flex-row md:items-center md:not-last:flex-1"
          >
            <div className="flex min-h-9 items-center gap-3.5">
              <Marker state={step.state} number={index + 1} />
              {step.body}
            </div>
            {index < steps.length - 1 && (
              <span aria-hidden="true" className="ms-4.25 h-4 w-px bg-border md:mx-4.5 md:h-px md:w-auto md:min-w-6 md:flex-1" />
            )}
          </li>
        ))}
      </ol>
    </section>
  )
}

function Label({ muted, children }: { muted?: boolean; children: ReactNode }) {
  return <span className={`font-semibold ${muted ? 'text-muted-foreground' : ''}`}>{children}</span>
}

const markers: Record<State, string> = {
  done: 'border-primary bg-accent text-primary',
  current: 'bg-window',
  later: 'bg-stage text-muted-foreground',
}

function Marker({ state, number }: { state: State; number: number }) {
  return (
    <span className={`grid size-9 shrink-0 place-items-center rounded-full border-2 font-bold ${markers[state]}`}>
      {state === 'done' ? (
        <>
          <HugeiconsIcon icon={Tick02Icon} className="size-4.5" strokeWidth={2.5} aria-hidden="true" />
          <span className="sr-only">{m.step_done()}</span>
        </>
      ) : (
        formatNumber(number)
      )}
    </span>
  )
}
