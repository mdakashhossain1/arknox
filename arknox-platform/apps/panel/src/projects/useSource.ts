import { useCallback, useEffect, useState } from 'react'

type State<T> = { key: string; data?: T; failed?: boolean; cause?: unknown }

/**
 * Reads `load(key)`, again on `reload`; data already read stays until newer data comes, so an
 * open dialog survives a failed read. `load` must keep its identity between renders.
 */
export function useSource<T>(key: string | undefined, load: (key: string) => Promise<T>) {
  const [state, setState] = useState<State<T>>()
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    if (!key) return
    let live = true
    load(key).then(
      (data) => live && setState({ key, data }),
      (cause) =>
        live && setState((last) => ({ key, data: last?.key === key ? last.data : undefined, failed: true, cause })),
    )
    return () => {
      live = false
    }
  }, [key, load, attempt])

  const reload = useCallback(() => {
    setState((last) => {
      if (!last?.failed) return last
      return last.data === undefined ? undefined : { key: last.key, data: last.data }
    })
    setAttempt((count) => count + 1)
  }, [])

  /** Shows data an action answered, ahead of the next load. */
  const replace = useCallback((data: T) => key && setState({ key, data }), [key])

  const mine = state && state.key === key ? state : undefined
  return { data: mine?.data, failed: !!mine?.failed, cause: mine?.cause, reload, replace }
}
