import { useState } from 'react'

export function useDraft<T extends object>(initial: T) {
  const [saved, setSaved] = useState(initial)
  const [draft, setDraft] = useState(initial)

  return {
    saved,
    draft,
    dirty: JSON.stringify(draft) !== JSON.stringify(saved),
    set: (changes: Partial<T>) => setDraft((current) => ({ ...current, ...changes })),
    commit: (next: T) => {
      setSaved(next)
      setDraft(next)
    },
  }
}
