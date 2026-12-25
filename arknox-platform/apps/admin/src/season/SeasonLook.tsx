import { useEffect, useRef, useState } from 'react'
import { useLocation } from 'react-router'
import type { Look } from './looks'
import { plain } from './plain'
import { todaysLook, useMoving } from './state'

// A dialog or the payment window covers the page, so the look steps aside while one is open.
const COVER = '[data-slot="dialog-popup"], .razorpay-container'

const under = (paths: string[], pathname: string) => paths.some((path) => pathname === path || pathname.startsWith(`${path}/`))

const scenes = {
  winter: () => import('./winter').then((module) => module.winter),
  'new-year': () => import('./new-year').then((module) => module.newYear),
} satisfies Record<Look, unknown>

function useCovered() {
  const [covered, setCovered] = useState(false)
  useEffect(() => {
    const check = () => setCovered(!!document.querySelector(COVER))
    check()
    const watch = new MutationObserver(check)
    watch.observe(document.body, { childList: true, subtree: true })
    return () => watch.disconnect()
  }, [])
  return covered
}

export function SeasonLook() {
  const { pathname } = useLocation()
  const look = todaysLook()
  const moving = useMoving()
  const covered = useCovered()
  const canvas = useRef<HTMLCanvasElement>(null)
  const stage = useRef<{ setMoving(on: boolean): void; close(): void }>(undefined)
  const movingNow = useRef(moving)
  useEffect(() => {
    movingNow.current = moving
  })
  const shown = !!look && !covered && !under(plain, pathname)

  useEffect(() => {
    if (!shown || !look || !canvas.current) return
    const element = canvas.current
    let gone = false
    void Promise.all([scenes[look](), import('./stage')]).then(([scene, { openStage }]) => {
      if (gone) return
      stage.current = openStage(element, scene)
      stage.current?.setMoving(movingNow.current)
    })
    return () => {
      gone = true
      stage.current?.close()
      stage.current = undefined
    }
  }, [shown, look])

  useEffect(() => stage.current?.setMoving(moving), [moving])

  if (!shown) return null
  return (
    <div
      aria-hidden="true"
      data-season-look={look}
      data-state={moving ? 'moving' : 'paused'}
      className="pointer-events-none fixed inset-0 -z-10 print:hidden"
    >
      <canvas ref={canvas} className="size-full" />
    </div>
  )
}
