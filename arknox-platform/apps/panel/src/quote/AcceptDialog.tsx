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
import type { PublicQuote } from '../data/sales'
import { codeDigits } from '../digits'
import { formatNumber } from '../format'
import { normalizeName } from '../useSubmit'
import { m } from '../paraglide/messages'
import { quoteSource } from './source'

/** The last code mailed in this visit: where it went, when, for which version, and the ticket
 * that lets this browser try it. */
export type SentCode = { email: string; at: number; version: number; ticket: string }

type Props = {
  token: string
  quote: PublicQuote
  open: boolean
  onOpenChange: (open: boolean) => void
  sent: SentCode | undefined
  onSent: (sent: SentCode) => void
  /** The signer's name, once the server has accepted. */
  onAccepted: (name: string) => void
  /** The server refused the quotation itself; the page reads it again and says why. */
  onRefused: () => void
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

/** The server mails at most one code a minute, and a code works for ten minutes. */
const resendSeconds = 60
const codeLife = 10 * 60_000
const nameLimit = 100

const secondsSince = (at: number) => Math.floor((Date.now() - at) / 1000)
const fresh = (sent: SentCode | undefined, version: number): sent is SentCode =>
  !!sent && sent.version === version && Date.now() - sent.at < codeLife

function AcceptForm({
  token,
  quote,
  sent,
  onSent,
  onAccepted,
  onRefused,
  busy,
  setBusy,
  close,
}: Pick<Props, 'token' | 'quote' | 'sent' | 'onSent' | 'onAccepted' | 'onRefused'> & {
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
  const [wrongName, setWrongName] = useState(false)
  const [blocked, setBlocked] = useState(false)
  const [failure, setFailure] = useState<string>()
  // A code mailed earlier in this visit still works, so reopening the form does not mail another.
  const live = fresh(sent, quote.version) ? sent : undefined
  const [sending, setSending] = useState<'busy' | 'sent' | 'failed' | 'limited'>(live ? 'sent' : 'busy')
  const [email, setEmail] = useState(live?.email ?? '')
  const [ticket, setTicket] = useState(live?.ticket ?? '')
  const [wait, setWait] = useState(live ? Math.max(0, resendSeconds - secondsSince(live.at)) : 0)
  const requested = useRef(!!live)
  const id = useId()

  const refused = useCallback(
    (cause: unknown) => {
      const reason = cause instanceof ApiError ? cause.code : undefined
      if (reason === 'invalid_code') setWrongCode(true)
      else if (reason === 'invalid_name') setWrongName(true)
      else if (reason === 'too_many_attempts') setBlocked(true)
      else if (reason === 'invalid_request' || !reason) setFailure(errorText(cause))
      else {
        // Expired, accepted, withdrawn, a newer version or not open to this client now: the
        // page reloads and shows which.
        close()
        onRefused()
      }
    },
    [close, onRefused],
  )

  const send = useCallback(() => {
    setSending('busy')
    setFailure(undefined)
    quoteSource.sendCode(token).then(
      (answer) => {
        setSending('sent')
        setEmail(answer.email)
        setTicket(answer.ticket)
        setWait(resendSeconds)
        onSent({ email: answer.email, at: Date.now(), version: quote.version, ticket: answer.ticket })
      },
      (cause) => {
        if (cause instanceof ApiError && cause.code === 'too_many_attempts') {
          setSending('limited')
          return
        }
        setSending('failed')
        refused(cause)
      },
    )
  }, [token, refused, onSent, quote.version])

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
    if (nameProblem(name) || designationProblem(designation) || code.length < 6 || !agreed) return
    setBusy(true)
    try {
      await quoteSource.accept(token, {
        version: quote.version,
        name: normalizeName(name),
        designation: normalizeName(designation),
        code,
        ticket,
      })
      onAccepted(normalizeName(name))
      close()
    } catch (cause) {
      refused(cause)
    } finally {
      setBusy(false)
    }
  }

  const nameError = wrongName ? m.quote_name_invalid() : tried ? nameProblem(name) : undefined
  const designationError = tried ? designationProblem(designation) : undefined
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
            <Field invalid={!!nameError}>
              <FieldLabel>{m.quote_your_name()}</FieldLabel>
              <Input
                autoComplete="name"
                maxLength={nameLimit}
                value={name}
                onChange={(event) => {
                  setName(event.target.value)
                  setWrongName(false)
                }}
              />
              {nameError && <FieldError match>{nameError}</FieldError>}
            </Field>
            <Field invalid={!!designationError}>
              <FieldLabel>{m.quote_designation()}</FieldLabel>
              <Input
                autoComplete="organization-title"
                maxLength={nameLimit}
                value={designation}
                onChange={(event) => setDesignation(event.target.value)}
              />
              {designationError && <FieldError match>{designationError}</FieldError>}
            </Field>
          </div>
          <div className="flex flex-col gap-2">
            <p id={`${id}-sent`} className="text-muted-foreground text-sm" role="status">
              {sending === 'busy' ? (
                m.quote_code_sending()
              ) : sending === 'sent' ? (
                m.quote_code_sent({ email })
              ) : sending === 'limited' ? (
                m.quote_code_limit()
              ) : (
                m.quote_code_not_sent()
              )}
            </p>
            <Label id={`${id}-code-label`} htmlFor={`${id}-code`}>
              {m.quote_code()}
            </Label>
            {/* The OTP field ignores aria-label on its first input, so digit 1 is named through a hidden span. */}
            <span id={`${id}-digit-1`} className="sr-only">
              {m.digit_of({ digit: formatNumber(1) })}
            </span>
            <OTPField
              id={`${id}-code`}
              className="gap-1.5"
              length={6}
              {...codeDigits}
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
                    aria-label={index ? m.digit_of({ digit: formatNumber(index + 1) }) : undefined}
                    aria-labelledby={index ? undefined : `${id}-code-label ${id}-digit-1`}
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
              disabled={sending === 'busy' || sending === 'limited' || wait > 0 || blocked}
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

function nameProblem(name: string) {
  const value = name.trim()
  if (!value) return m.quote_name_required()
  if ([...value].length < 2) return m.quote_name_invalid()
}

function designationProblem(designation: string) {
  const value = designation.trim()
  if (!value) return m.quote_designation_required()
  // The server refuses angle brackets in a designation.
  if (/[<>]/.test(value)) return m.quote_designation_invalid()
}
