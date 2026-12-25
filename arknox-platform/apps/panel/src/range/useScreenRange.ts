import { usePlatform } from '../platform/status'
import { useRange, type RangeState, type UseRangeOptions } from './useRange'

/** The range of one screen, read in the platform time zone and financial year. */
export function useScreenRange(options: Omit<UseRangeOptions, 'timeZone' | 'fiscalStartMonth'>): RangeState {
  const platform = usePlatform()
  return useRange({ ...options, timeZone: platform?.time_zone ?? 'UTC', fiscalStartMonth: platform?.fiscal_year_start_month ?? 1 })
}
