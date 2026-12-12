import { useCallback, useEffect, useState } from 'react'

type State<T> = { key: string; data?: T; failed?: boolean }

export function useSource<T>(key: string | undefined, load: (key: string) => Promise<T>) {
  const [state, setState] = useState<State<T>>()
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    if (!key) return
    let live = true
    load(key).then(
      (data) => live && setState({ key, data }),
      () => live && setState((last) => ({ key, data: last?.key === key ? last.data : undefined, failed: true })),
    )
    return () => {
      live = false
    }
  }, [key, load, attempt])

  const reload = useCallback(() => {
    setState((last) => (last?.failed ? undefined : last))
    setAttempt((count) => count + 1)
  }, [])

  const mine = state && state.key === key ? state : undefined
  return { data: mine?.data, failed: !!mine?.failed, reload }
}
