import { useState, type FormEvent } from 'react'
import { errorText } from './api'

/** Runs a form action, tracking the busy state and the error to show. */
export function useSubmit(action: (fields: Record<string, string>) => Promise<void>, { reset = true } = {}) {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    const fields = Object.fromEntries(new FormData(form)) as Record<string, string>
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
