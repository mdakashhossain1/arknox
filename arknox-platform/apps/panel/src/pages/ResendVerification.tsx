import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { api, errorText } from '../api'
import { m } from '../paraglide/messages'

export function ResendVerification() {
  const [state, setState] = useState<{ busy?: boolean; sent?: boolean; error?: string }>({})

  async function send() {
    setState({ busy: true })
    try {
      await api('/auth/verification', 'POST')
      setState({ sent: true })
    } catch (cause) {
      setState({ error: errorText(cause) })
    }
  }

  return (
    <>
      {!state.sent && (
        <Button
          variant="outline"
          size="sm"
          className="h-auto min-h-8 py-1 whitespace-normal sm:h-auto sm:min-h-7"
          disabled={state.busy}
          onClick={send}
        >
          {m.step_email_resend()}
        </Button>
      )}
      <span role="status" className={`text-sm ${state.error ? 'text-destructive-foreground' : 'text-muted-foreground'}`}>
        {state.sent ? m.status_sent() : state.error}
      </span>
    </>
  )
}
