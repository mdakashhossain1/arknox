import { useEffect, useRef } from 'react'
import { cn } from '@/lib/utils'
import { dressLogo, undressLogo } from './logoDress'
import { todaysLogoLook, useMoving } from './state'

/** The logo; on a look day a drawing lies over it and moves unless the person paused it. */
export function SeasonLogo({ className }: { className?: string }) {
  const look = todaysLogoLook()
  const moving = useMoving()
  const host = useRef<HTMLSpanElement>(null)

  useEffect(() => {
    if (look) document.documentElement.dataset.motion = moving ? 'on' : 'off'
  }, [look, moving])

  useEffect(() => {
    const element = host.current
    if (!look || !element) return
    let gone = false
    void dressLogo(element, look).then(() => {
      if (gone) undressLogo(element)
    })
    return () => {
      gone = true
      undressLogo(element)
    }
  }, [look])

  return (
    <span ref={host} className={cn('relative inline-flex shrink-0', className)}>
      <img src="/logo-orange.svg" alt="" className="size-full" />
    </span>
  )
}
