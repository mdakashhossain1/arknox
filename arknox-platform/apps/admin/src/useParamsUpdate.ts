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

  return { params, update, page: Math.max(1, Number(params.get('page')) || 1) }
}
