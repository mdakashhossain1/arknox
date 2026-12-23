import { useEffect, useRef } from 'react'
import { useSearchParams } from 'react-router'

export function useParamsUpdate() {
  const [params, setParams] = useSearchParams()

  function update(changes: Record<string, string | undefined>) {
    setParams(
      (current) => {
        const next = new URLSearchParams(current)
        for (const [key, value] of Object.entries({ page: undefined, ...changes })) {
          if (value) next.set(key, value)
          else next.delete(key)
        }
        return next
      },
      { replace: true },
    )
  }

  return { params, update, page: Math.max(1, Math.floor(Number(params.get('page'))) || 1) }
}

/** Moves a page past the end (an old link, rows that went) to the last one. `total` is undefined while loading. */
export function useLastPage({ page, pageSize, total }: { page: number; pageSize: number; total?: number }, move: (page: number) => void) {
  const last = total === undefined ? page : Math.max(1, Math.ceil(total / pageSize))
  const latest = useRef(move)
  useEffect(() => {
    latest.current = move
  })
  useEffect(() => {
    if (page > last) latest.current(last)
  }, [page, last])
}
