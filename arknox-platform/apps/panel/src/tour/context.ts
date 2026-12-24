import { createContext, useContext } from 'react'
import type { TourChange, TourProgress } from './source'

export type TourReading = { status: 'loading' } | { status: 'failed' } | { status: 'ready'; progress: TourProgress }

export type TourState = {
  reading: TourReading
  /** Saves a change; the answer is the new record, or nothing when the save failed. */
  save: (change: TourChange) => Promise<TourProgress | undefined>
  /** Asks for the whole tour again; the record of what was seen does not change. */
  replay: () => void
  replayAsked: boolean
  takeReplay: () => void
  /** True once per sign-in: the tour that starts by itself is never offered twice. */
  claimStart: () => boolean
  isNew: (stepId: string) => boolean
}

export const TourContext = createContext<TourState | null>(null)

export function useTour() {
  return useContext(TourContext)!
}
