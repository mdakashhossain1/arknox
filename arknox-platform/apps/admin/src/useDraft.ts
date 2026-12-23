import { useState } from 'react'

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

/** An emptied text and one that was never there are the same to the server. */
const same = (a: unknown, b: unknown): boolean =>
  isRecord(a) && isRecord(b) ? Object.keys({ ...a, ...b }).every((key) => same(a[key], b[key])) : JSON.stringify(a ?? '') === JSON.stringify(b ?? '')

/** `next` with what was changed from `saved` in `draft` kept, field by field and language by language. */
function merge<T>(saved: T, draft: T, next: T): T {
  if (!isRecord(saved) || !isRecord(draft) || !isRecord(next)) return same(draft, saved) ? next : draft
  const keys = Object.keys({ ...saved, ...draft, ...next })
  return Object.fromEntries(keys.map((key) => [key, merge(saved[key], draft[key], next[key])])) as T
}

export function useDraft<T extends object>(initial: T) {
  const [saved, setSaved] = useState(initial)
  const [draft, setDraft] = useState(initial)

  return {
    saved,
    draft,
    dirty: !same(draft, saved),
    set: (changes: Partial<T>) => setDraft((current) => ({ ...current, ...changes })),
    /** `next` was saved from the draft `sent`; what was typed since then stays as a change. */
    commit: (next: T, sent: T) => {
      setSaved(next)
      setDraft((current) => (current === sent ? next : current))
    },
    /**
     * Takes what the server holds now: untouched fields follow it, so the next save does not
     * put back what someone else changed. Answers the new draft.
     */
    rebase: (next: T) => {
      const merged = merge(saved, draft, next)
      setSaved(next)
      setDraft(merged)
      return merged
    },
  }
}
