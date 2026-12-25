import { api } from '../data'
import { rangeKey, rangeParams } from '../range/describeRange'
import { RANGE_PRESETS } from '../range/resolveRange'
import { useScreenRange } from '../range/useScreenRange'
import { useLoad } from '../useLoad'

export function useBalanceLoad(pid: string) {
  const range = useScreenRange({ screen: 'balance', defaultPreset: 'all_time', allowed: RANGE_PRESETS })
  const load = useLoad(() => api.clientBalance(pid, rangeParams(range.range)), `${pid}:${rangeKey(range.range)}`)
  return { range, load }
}
