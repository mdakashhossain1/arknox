import { createContext, useContext } from 'react'
import type { Session, Staff } from './data'

export const SessionContext = createContext<{ session: Session; setSession: (session: Session) => void } | null>(null)

export const useSession = () => useContext(SessionContext)!

export function useStaff(): Staff {
  const { session } = useSession()
  if (session.step !== 'ready') throw new Error('No staff session')
  return session.staff
}
