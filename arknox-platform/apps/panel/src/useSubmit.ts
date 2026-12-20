import { useState, type FormEvent } from 'react'
import { errorText } from './api'

/** A person's, organization's or key's name as it is stored: inner runs of spaces made one, ends trimmed. */
export const normalizeName = (name: string) => name.replace(/\s+/g, ' ').trim()

/**
 * Runs a form action, tracking the busy state and the error to show. Every name field in the
 * panel is called `name`, so its value is normalized here once, before any form sends it.
 */
export function useSubmit(action: (fields: Record<string, string>) => Promise<void>, { reset = true } = {}) {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    const fields = Object.fromEntries(new FormData(form)) as Record<string, string>
    if (typeof fields.name === 'string') fields.name = normalizeName(fields.name)
    setBusy(true)
    setError('')
    try {
      await action(fields)
      if (reset) form.reset()
    } catch (cause) {
      setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return { busy, error, onSubmit, clearError: () => setError('') }
}
