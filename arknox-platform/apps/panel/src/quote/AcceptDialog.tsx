import { useCallback, useEffect, useId, useRef, useState, type RefObject, type SubmitEvent } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import {
  Dialog,
  DialogClose,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from '@/components/ui/dialog'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { OTPField, OTPFieldInput, OTPFieldSeparator } from '@/components/ui/otp-field'
import { Spinner } from '@/components/ui/spinner'
import { ApiError, errorText } from '../api'
import { quoteApi } from '../data/mockSales'
import type { PublicQuote } from '../data/sales'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'

type Props = {
  token: string
  quote: PublicQuote
  open: boolean
  onOpenChange: (open: boolean) => void
  onAccepted: (quote: PublicQuote) => void
  onStale: () => void
  finalFocus: () => RefObject<HTMLElement | null>['current'] | true
}

export function AcceptDialog({ open, onOpenChange, finalFocus, ...props }: Props) {
  const [busy, setBusy] = useState(false)
  return (
    <Dialog open={open} onOpenChange={(next) => !busy && onOpenChange(next)}>
      <DialogPopup className="max-w-2xl" showCloseButton={!busy} finalFocus={finalFocus}>
        <AcceptForm {...props} busy={busy} setBusy={setBusy} close={() => onOpenChange(false)} />
      </DialogPopup>
    </Dialog>
  )
}

const resendSeconds = 30

function AcceptForm({
  token,
  quote,
  onAccepted,
  onStale,
  busy,
  setBusy,
  close,
}: Pick<Props, 'token' | 'quote' | 'onAccepted' | 'onStale'> & {
  busy: boolean
  setBusy: (busy: boolean) => void
  close: () => void
}) {
  const [name, setName] = useState('')
  const [designation, setDesignation] = useState('')
  const [code, setCode] = useState('')
  const [agreed, setAgreed] = useState(false)
  const [tried, setTried] = useState(false)
  const [wrongCode, setWrongCode] = useState(false)
  const [blocked, setBlocked] = useState(false)
  const [failure, setFailure] = useState<string>()
  const [sending, setSending] = useState<'busy' | 'sent' | 'failed'>('busy')
  const [wait, setWait] = useState(0)
  const requested = useRef(false)
  const id = useId()

  const refused = useCallback(
    (cause: unknown) => {
      const reason = cause instanceof ApiError ? cause.code : undefined
      if (reason === 'invalid_code') setWrongCode(true)
      else if (reason === 'too_many_attempts') setBlocked(true)
      else if (reason) {
        close()
        onStale()
      } else setFailure(errorText(cause))
    },
    [close, onStale],
  )

  const send = useCallback(() => {
    setSending('busy')
    setFailure(undefined)
    quoteApi.sendCode(token, quote.version).then(
      () => {
        setSending('sent')
        setWait(resendSeconds)
      },
      (cause) => {
        setSending('failed')
        refused(cause)
      },
    )
  }, [token, quote.version, refused])

  useEffect(() => {
    if (requested.current) return
    requested.current = true
    send()
  }, [send])

  useEffect(() => {
    if (!wait) return
    const timer = setTimeout(() => setWait(wait - 1), 1000)
    return () => clearTimeout(timer)
  }, [wait])

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()
    setTried(true)
    setFailure(undefined)
    if (!name.trim() || !designation.trim() || code.length < 6 || !agreed) return
    setBusy(true)
    try {
      const accepted = await quoteApi.accept(token, {
        version: quote.version,
        name: name.trim(),
        designation: designation.trim(),
        code,
      })
      onAccepted(accepted)
      close()
    } catch (cause) {
      refused(cause)
    } finally {
      setBusy(false)
    }
  }

  const nameError = tried && !name.trim()
  const designationError = tried && !designation.trim()
  const codeError = wrongCode ? m.quote_code_wrong() : tried && code.length < 6 ? m.quote_code_required() : undefined
  const agreeError = tried && !agreed

  return (
    <form className="flex min-h-0 flex-col" noValidate onSubmit={submit}>
      <DialogHeader>
        <DialogTitle>{m.quote_accept_title({ number: quote.number, version: formatNumber(quote.version) })}</DialogTitle>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-4">
        {blocked && (
          <Alert variant="error">
            <AlertDescription>{m.quote_too_many()}</AlertDescription>
          </Alert>
        )}
        {failure && (
          <Alert variant="error">
            <AlertDescription>{failure}</AlertDescription>
          </Alert>
        )}
        <div className="grid gap-5 sm:grid-cols-2">
          <div className="flex flex-col gap-4">
            <Field invalid={nameError}>
              <FieldLabel>{m.quote_your_name()}</FieldLabel>
              <Input autoComplete="name" maxLength={120} value={name} onChange={(event) => setName(event.target.value)} />
              {nameError && <FieldError match>{m.quote_name_required()}</FieldError>}
            </Field>
            <Field invalid={designationError}>
              <FieldLabel>{m.quote_designation()}</FieldLabel>
              <Input
                autoComplete="organization-title"
                maxLength={120}
                value={designation}
                onChange={(event) => setDesignation(event.target.value)}
              />
              {designationError && <FieldError match>{m.quote_designation_required()}</FieldError>}
            </Field>
          </div>
          <div className="flex flex-col gap-2">
            <p id={`${id}-sent`} className="text-muted-foreground text-sm" role="status">
              {sending === 'busy'
                ? m.quote_code_sending({ email: quote.emailHint })
                : sending === 'sent'
                  ? m.quote_code_sent({ email: quote.emailHint })
                  : m.quote_code_not_sent()}
            </p>
            <Label htmlFor={`${id}-code`}>{m.quote_code()}</Label>
            <OTPField
              id={`${id}-code`}
              className="gap-1.5"
              length={6}
              value={code}
              onValueChange={(value) => {
                setCode(value)
                setWrongCode(false)
              }}
              dir="ltr"
              size="lg"
            >
              {Array.from({ length: 6 }, (_, index) => (
                <span key={index} className="contents">
                  {index === 3 && <OTPFieldSeparator />}
                  <OTPFieldInput
                    aria-invalid={codeError ? true : undefined}
                    aria-describedby={codeError ? `${id}-error` : `${id}-sent`}
                    aria-label={m.digit_of({ digit: String(index + 1) })}
                  />
                </span>
              ))}
            </OTPField>
            {codeError && (
              <p id={`${id}-error`} className="text-destructive-foreground text-xs" role="alert">
                {codeError}
              </p>
            )}
            <Button
              type="button"
              variant="link"
              className="self-start px-0"
              disabled={sending === 'busy' || wait > 0 || blocked}
              onClick={send}
            >
              {wait > 0 ? m.quote_send_again_in({ seconds: formatNumber(wait) }) : m.quote_send_again()}
            </Button>
          </div>
        </div>
        <div className="flex flex-col gap-1">
          <Label className="items-start gap-2 leading-snug">
            <Checkbox checked={agreed} onCheckedChange={setAgreed} aria-invalid={agreeError || undefined} />
            {m.quote_agree()}
          </Label>
          {agreeError && (
            <p className="text-destructive-foreground text-xs" role="alert">
              {m.quote_agree_required()}
            </p>
          )}
        </div>
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="ghost" />} disabled={busy}>
          {m.cancel()}
        </DialogClose>
        <Button type="submit" disabled={busy || blocked}>
          {busy && <Spinner aria-hidden="true" />}
          {m.quote_accept()}
        </Button>
      </DialogFooter>
    </form>
  )
}
