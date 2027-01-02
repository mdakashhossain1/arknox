import { useEffect, useState } from 'react'
import { usePanel } from '../shell/panel'
import { identitySource } from './source'

/** Whether a verified document fixes the person's name, birthday and checked phone. */
export function useIdentityLocked() {
  const { current } = usePanel()
  const orgPid = current?.pid
  const [locked, setLocked] = useState(false)
  useEffect(() => {
    if (!orgPid) return
    let live = true
    identitySource.status(orgPid).then(
      (state) => live && setLocked(state.proof?.status === 'verified'),
      () => undefined,
    )
    return () => {
      live = false
    }
  }, [orgPid])
  return locked
}
