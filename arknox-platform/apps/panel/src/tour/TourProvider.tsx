import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import { canManage, usePanel } from '../shell/panel'
import { TourContext, type TourReading, type TourState } from './context'
import { newSteps } from './plan'
import { tourSource, type TourChange } from './source'

export function TourProvider({ children }: { children: ReactNode }) {
  const { current } = usePanel()
  const [reading, setReading] = useState<TourReading>({ status: 'loading' })
  const [replayAsked, setReplayAsked] = useState(false)
  const claimed = useRef(false)
  const manages = !!current && canManage(current)

  useEffect(() => {
    let live = true
    tourSource.read().then(
      (progress) => live && setReading({ status: 'ready', progress }),
      () => live && setReading({ status: 'failed' }),
    )
    return () => {
      live = false
    }
  }, [])

  const save = useCallback(async (change: TourChange) => {
    try {
      const progress = await tourSource.save(change)
      setReading({ status: 'ready', progress })
      return progress
    } catch {
      return undefined
    }
  }, [])

  const replay = useCallback(() => setReplayAsked(true), [])
  const takeReplay = useCallback(() => setReplayAsked(false), [])
  const claimStart = useCallback(() => {
    if (claimed.current) return false
    claimed.current = true
    return true
  }, [])

  const isNew = useCallback(
    (stepId: string) =>
      reading.status === 'ready' && newSteps(reading.progress, manages).some((step) => step.id === stepId),
    [reading, manages],
  )

  const state: TourState = { reading, save, replay, replayAsked, takeReplay, claimStart, isNew }
  return <TourContext value={state}>{children}</TourContext>
}
