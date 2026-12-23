import { useState, type FormEvent } from 'react'
import { errorMessage } from '../errorMessage'
import { errorCode } from '../useLoad'

export function useSubmit(action: () => Promise<void>) {
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState<unknown>()

  async function submit(event?: FormEvent) {
    event?.preventDefault()
    setBusy(true)
    setFailure(undefined)
    try {
      await action()
    } catch (failed) {
      setFailure(failed)
    }
    setBusy(false)
  }

  return {
    busy,
    error: failure === undefined ? undefined : errorCode(failure),
    message: failure === undefined ? undefined : errorMessage(failure),
    submit,
    clear: () => setFailure(undefined),
  }
}
