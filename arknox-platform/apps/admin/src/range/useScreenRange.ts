import { useEffect, useState } from 'react'
import { useRange, type RangeState, type UseRangeOptions } from './useRange'

type Clock = { timeZone: string; fiscalStartMonth: number }

const FALLBACK: Clock = { timeZone: 'UTC', fiscalStartMonth: 1 }

let known: Clock | undefined
let pending: Promise<Clock | undefined> | undefined

async function readClock(): Promise<Clock | undefined> {
  try {
    const response = await fetch('/api/v1/platform', { cache: 'no-cache' })
    if (!response.ok) return undefined
    const data: unknown = await response.json()
    const status = data as { time_zone?: unknown; fiscal_year_start_month?: unknown }
    const month = status.fiscal_year_start_month
    if (typeof status.time_zone !== 'string' || typeof month !== 'number' || month < 1 || month > 12) return undefined
    return { timeZone: status.time_zone, fiscalStartMonth: month }
  } catch {
    return undefined
  }
}

/** Forgets the platform time zone and financial year, after an Owner changed them. */
export function forgetClock() {
  known = undefined
  pending = undefined
}

function useClock() {
  const [settled, setSettled] = useState(known !== undefined)

  useEffect(() => {
    if (known) return
    let live = true
    pending ??= readClock().then((clock) => {
      known = clock
      pending = undefined
      return clock
    })
    void pending.then(() => live && setSettled(true))
    return () => {
      live = false
    }
  }, [])

  return { clock: known ?? FALLBACK, ready: settled || known !== undefined }
}

/** The range of one screen, read in the platform time zone and financial year; `ready` is false until both are known. */
export function useScreenRange(options: Omit<UseRangeOptions, 'timeZone' | 'fiscalStartMonth'>): RangeState & { ready: boolean } {
  const { clock, ready } = useClock()
  const state = useRange({ ...options, ...clock })
  return { ...state, ready }
}
