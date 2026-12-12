import { useState, type FormEvent } from 'react'
import type { ErrorCode } from '../data'
import { errorCode } from '../useLoad'

export function useSubmit(action: () => Promise<void>) {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<ErrorCode>()

  async function submit(event?: FormEvent) {
    event?.preventDefault()
    setBusy(true)
    setError(undefined)
    try {
      await action()
    } catch (failed) {
      setError(errorCode(failed))
    }
    setBusy(false)
  }

  return { busy, error, submit, clear: () => setError(undefined) }
}
