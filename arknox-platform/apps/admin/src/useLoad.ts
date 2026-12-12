import { useCallback, useEffect, useRef, useState } from 'react'
import { ApiError, type ErrorCode } from './data'

type State<T> = { token?: string; data?: T; error?: ErrorCode }

export const errorCode = (error: unknown): ErrorCode => (error instanceof ApiError ? error.code : 'network')

export function useLoad<T>(load: () => Promise<T>, key: string) {
  const [attempt, setAttempt] = useState(0)
  const [state, setState] = useState<State<T>>({})
  const token = `${attempt}:${key}`
  const latest = useRef(load)
  useEffect(() => {
    latest.current = load
  })

  useEffect(() => {
    let stale = false
    latest.current().then(
      (data) => !stale && setState({ token, data }),
      (error) => !stale && setState({ token, error: errorCode(error) }),
    )
    return () => {
      stale = true
    }
  }, [token])

  const reload = useCallback(() => setAttempt((value) => value + 1), [])
  const loading = state.token !== token

  return { data: state.data, error: loading ? undefined : state.error, loading, reload }
}
