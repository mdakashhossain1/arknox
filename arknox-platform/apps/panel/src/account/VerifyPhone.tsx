import { CheckmarkBadge01Icon, SmartPhone01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useState, type FormEvent } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, type User } from '../api'
import { FormError } from '../auth/parts'
import { m } from '../paraglide/messages'
import { isolate } from '../format'
import { BotCheck } from '../platform/BotCheck'
import { withBotCheck } from '../platform/botCheckField'
import { usePlatform } from '../platform/status'
import { usePanel } from '../shell/panel'
import { CodeInput } from './CodeInput'

/**
 * Beside the saved phone number: "Verified", or a button that checks it with a texted code.
 * Hidden while SMS is off or the number on screen is not the saved one.
 */
export function VerifyPhone({ saved }: { saved: boolean }) {
  const { user } = usePanel()
  const status = usePlatform()
  const [open, setOpen] = useState(false)
  if (!status?.phone_verification || !user.phone || !saved) return null
  if (user.phone_verified) {
    return (
      <Badge variant="success" className="self-start">
        <HugeiconsIcon icon={CheckmarkBadge01Icon} aria-hidden="true" />
        {m.phone_verified()}
      </Badge>
    )
  }
  return (
    <>
      <Button type="button" variant="outline" size="sm" className="self-start" onClick={() => setOpen(true)}>
        <HugeiconsIcon icon={SmartPhone01Icon} aria-hidden="true" />
        {m.phone_verify()}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogPopup className="max-w-md">{open && <Steps onDone={() => setOpen(false)} />}</DialogPopup>
      </Dialog>
    </>
  )
}

function textFields(form: HTMLFormElement) {
  const fields: Record<string, string> = {}
  for (const [name, value] of new FormData(form)) if (typeof value === 'string') fields[name] = value
  return fields
}

function Steps({ onDone }: { onDone: () => void }) {
  const { setUser } = usePanel()
  const [sentTo, setSentTo] = useState('')
  const [code, setCode] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [codeError, setCodeError] = useState('')
  const [round, setRound] = useState(0)
  const sentId = useId()

  async function send(form: HTMLFormElement | null) {
    const [, headers] = withBotCheck(form ? textFields(form) : {})
    setBusy(true)
    setError('')
    try {
      const sent = await api<{ phone: string }>('/auth/current/phone/code', 'POST', undefined, headers)
      setSentTo(sent.phone)
      setCode('')
      setCodeError('')
    } catch (cause) {
      setError(errorText(cause))
    } finally {
      setBusy(false)
      setRound((last) => last + 1)
    }
  }

  async function confirm(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (code.length !== 6) {
      setCodeError(m.delete_code_missing())
      return
    }
    setBusy(true)
    setError('')
    try {
      setUser(await api<User>('/auth/current/phone/verify', 'POST', { code }))
      onDone()
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'invalid_code') setCodeError(m.phone_code_wrong())
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Form className="contents" onSubmit={confirm}>
      <DialogHeader>
        <DialogTitle>{m.phone_verify_title()}</DialogTitle>
        <DialogDescription>{m.phone_verify_text()}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-4">
        <FormError error={error} />
        <BotCheck round={round} />
        {sentTo && (
          <>
            <p id={sentId} role="status" className="text-sm text-muted-foreground">
              {m.phone_code_sent({ phone: isolate(sentTo) })}
            </p>
            <CodeInput
              label={m.phone_code_label()}
              value={code}
              onChange={(value) => {
                setCode(value)
                setCodeError('')
              }}
              error={codeError}
              disabled={busy}
              describedBy={sentId}
            />
            <Button type="button" variant="link" className="self-start px-0" disabled={busy} onClick={(event) => void send(event.currentTarget.form)}>
              {m.delete_send_again()}
            </Button>
          </>
        )}
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="ghost" />} disabled={busy}>
          {m.cancel()}
        </DialogClose>
        {sentTo ? (
          <Button type="submit" disabled={busy}>
            {busy && <Spinner aria-hidden="true" />}
            {m.phone_verify_confirm()}
          </Button>
        ) : (
          <Button type="button" disabled={busy} onClick={(event) => void send(event.currentTarget.form)}>
            {busy && <Spinner aria-hidden="true" />}
            {m.phone_send_code()}
          </Button>
        )}
      </DialogFooter>
    </Form>
  )
}
