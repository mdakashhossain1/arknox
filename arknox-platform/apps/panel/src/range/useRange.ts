import { useCallback, useMemo } from 'react'
import { useSearchParams } from 'react-router'
import {
  clearRange,
  parseRange,
  RANGE_PRESETS,
  type RangeErrorCode,
  resolveCustom,
  resolvePreset,
  type RangePreset,
  type ResolvedRange,
  todayIn,
  writeRange,
} from './resolveRange'

const MEMORY_PREFIX = 'range:'

const DEFAULT_ALLOWED = RANGE_PRESETS.filter((preset) => preset !== 'all_time')

export type UseRangeOptions = {
  /** Names the screen for the per-session memory of the chosen preset. */
  screen: string
  /** Work lists pass `all_time`; flow numbers and summary tiles keep `this_year`. */
  defaultPreset?: RangePreset
  /** Presets the screen offers; `all_time` is left out unless listed. */
  allowed?: readonly RangePreset[]
  /** The platform time zone, `billing_settings.time_zone`. */
  timeZone: string
  /** `billing_settings.fiscal_year_start_month`, 1 to 12. */
  fiscalStartMonth?: number
  now?: () => Date
}

export type RangeState = {
  range: ResolvedRange
  /** Set when the URL held a range that failed validation and the default is shown instead. */
  error: RangeErrorCode | null
  timeZone: string
  fiscalStartMonth: number
  allowed: readonly RangePreset[]
  today: string
  setPreset: (preset: RangePreset) => void
  /** Returns the error code and leaves the URL alone when the dates are not a valid range. */
  setCustom: (from: string, to: string) => RangeErrorCode | null
  dismissError: () => void
}

const memoryKey = (screen: string) => `${MEMORY_PREFIX}${screen}`

function readMemory(screen: string, allowed: readonly RangePreset[]) {
  try {
    const stored = window.sessionStorage.getItem(memoryKey(screen))
    return allowed.find((preset) => preset === stored) ?? null
  } catch {
    return null
  }
}

function writeMemory(screen: string, preset: RangePreset) {
  try {
    window.sessionStorage.setItem(memoryKey(screen), preset)
  } catch {
    return
  }
}

export function clearRangeMemory() {
  try {
    for (const key of Object.keys(window.sessionStorage)) {
      if (key.startsWith(MEMORY_PREFIX)) window.sessionStorage.removeItem(key)
    }
  } catch {
    return
  }
}

export function useRange({
  screen,
  defaultPreset = 'this_year',
  allowed = DEFAULT_ALLOWED,
  timeZone,
  fiscalStartMonth = 1,
  now = () => new Date(),
}: UseRangeOptions): RangeState {
  const [params, setParams] = useSearchParams()
  const today = todayIn(now(), timeZone)
  const query = params.toString()

  const { range, error } = useMemo(() => {
    const context = { today, fiscalStartMonth }
    const parsed = parseRange(new URLSearchParams(query), context, { allowed })
    if (parsed?.ok) return { range: parsed.range, error: null }
    const remembered = parsed ? null : readMemory(screen, allowed)
    return {
      range: resolvePreset(remembered ?? defaultPreset, context),
      error: parsed ? parsed.code : null,
    }
  }, [query, today, fiscalStartMonth, allowed, screen, defaultPreset])

  const setPreset = useCallback(
    (preset: RangePreset) => {
      writeMemory(screen, preset)
      setParams((current) => writeRange(current, { preset }))
    },
    [screen, setParams],
  )

  const setCustom = useCallback(
    (from: string, to: string) => {
      const result = resolveCustom(from, to, { today, fiscalStartMonth })
      if (!result.ok) return result.code
      setParams((current) => writeRange(current, { from: result.range.from!, to: result.range.to }))
      return null
    },
    [today, fiscalStartMonth, setParams],
  )

  const dismissError = useCallback(() => setParams((current) => clearRange(current), { replace: true }), [setParams])

  return { range, error, timeZone, fiscalStartMonth, allowed, today, setPreset, setCustom, dismissError }
}
