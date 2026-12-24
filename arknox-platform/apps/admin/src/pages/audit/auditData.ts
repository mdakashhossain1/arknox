import { createContext, useContext } from 'react'
import type { ActivityHealth, ActivityMonth } from '../../data'
import type { useLoad } from '../../useLoad'

export type AuditData = {
  months: ReturnType<typeof useLoad<ActivityMonth[]>>
  /** `undefined` while it loads, `null` when it could not be read. */
  health: ActivityHealth | null | undefined
  now: number
}

export const AuditDataContext = createContext<AuditData | undefined>(undefined)

export function useAuditData() {
  const data = useContext(AuditDataContext)
  if (!data) throw new Error('useAuditData needs the Audit page around it')
  return data
}
