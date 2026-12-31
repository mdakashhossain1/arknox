import { CheckmarkCircle02Icon, Delete02Icon, FileUploadIcon, InformationCircleIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useId, useRef, useState, type FormEvent, type ReactNode, type RefObject } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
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
import { Input } from '@/components/ui/input'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { Spinner } from '@/components/ui/spinner'
import { asciiDigits } from '../digits'
import { formatMoney, formatPercent } from '../format'
import { m } from '../paraglide/messages'
import { ApiError } from '../api'
import { Abandoned, hasCheckout, type GatewayOutcome } from '../balance/gateway'
import { gateways, offeredGateways } from '../projects/gateways'
import { projectsSource } from '../projects/source'
import { taxOn } from '../projects/totals'
import type { BankAccount, PaymentMethod } from '../projects/types'
import { useSource } from '../projects/useSource'
import { usePanel } from '../shell/panel'
import { option } from './AmountChoice'
import { BankDetails } from './BankDetails'
import { MethodName } from './MethodName'

type ShellProps = {
  open: boolean
  focusAfterSubmit: RefObject<HTMLElement | null>
  onSubmitted: () => void
  onClose: () => void
  children: (submitted: () => void) => ReactNode
}

export function PayShell({ open, focusAfterSubmit, onSubmitted, onClose, children }: ShellProps) {
  const [submitted, setSubmitted] = useState(false)

  function finalFocus() {
    return submitted ? focusAfterSubmit.current : true
  }

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (next) return
        setSubmitted(false)
        onClose()
      }}
    >
      <DialogPopup finalFocus={finalFocus} className="md:max-w-3xl lg:max-w-5xl">
        {children(() => {
          setSubmitted(true)
          onSubmitted()
          onClose()
        })}
      </DialogPopup>
    </Dialog>
  )
}

type Props = {
  title: string
  dueAmount?: number
  description?: string
  untaxed?: boolean
  amount: number | undefined
  terms: { currency: string; taxBasisPoints: number; gateways: string[]; international: boolean }
  choice?: ReactNode
  currencyNote?: string
  source?: ReactNode
  fixedTax?: number
  /**
   * Sends a bank transfer's reference, and an optional screenshot or PDF, for staff to
   * approve. Without it, or while staff do not take reports, bank transfer only shows the
   * account, for a client to pay into; staff add the payment once it arrives.
   */
  onTransfer?: (amount: number, reference: string, file?: File) => Promise<void>
  /** What the client is told about a reported transfer; the sample hosting pages leave it out. */
  transferNote?: string
  onSubmitted: () => void
  /** Where the bank details come from; hosting still passes its sample account. */
  bankAccount?: (orgPid: string) => Promise<BankAccount>
  /**
   * Pays `total` (tax included) through the chosen gateway in the gateway's own window.
   * Without it a gateway is shown as coming soon and nothing can be paid through it.
   */
  onGateway?: (gateway: string, total: number, confirming: () => void, signal: AbortSignal) => Promise<GatewayOutcome>
  /**
   * What is owed may have changed: a gateway payment is under way or ended, or the server
   * refused one because the bill changed meanwhile. The page reads it again, even after the
   * dialog closed.
   */
  onGatewayDone?: () => void
  /** The money pays a project first: the gateway texts say so instead of naming the balance. */
  forProject?: boolean
}

const footerNote = 'text-sm sm:order-first sm:basis-full'

type Online = 'form' | 'opening' | 'confirming' | 'paid' | 'slow'

/** The largest file the server takes with a transfer. */
const MAX_FILE = 10 * 1024 * 1024

function transferProblem(cause: unknown) {
  if (!(cause instanceof ApiError)) return m.error_generic()
  switch (cause.code) {
    case 'transfer_pending':
      return m.pay_transfer_pending()
    case 'transfers_off':
      return m.pay_transfer_off()
    case 'bank_transfer_unavailable':
      return m.pay_transfer_unavailable()
    case 'project_closed':
      return m.pay_transfer_closed()
    case 'file_type':
      return m.pay_transfer_file_type()
    case 'file_too_large':
      return m.pay_transfer_file_large()
    case 'invalid_amount':
    case 'already_paid':
      return m.pay_transfer_amount()
    case 'reference_required':
      return m.pay_transfer_reference()
  }
  return cause.status === 0 ? cause.message : cause.status === 429 ? m.error_try_later() : m.error_generic()
}

function gatewayProblem(cause: unknown, name: string) {
  if (!(cause instanceof ApiError)) return m.pay_gateway_unavailable({ gateway: name })
  switch (cause.code) {
    case 'invalid_amount':
      return m.pay_gateway_amount({ gateway: name })
    case 'idempotency_mismatch':
      return m.pay_gateway_changed()
    case 'project_closed':
      return m.pay_project_closed()
    case 'transfer_pending':
      return m.pay_gateway_reserved()
    case 'already_paid':
      return m.pay_already_paid()
    case 'organization_suspended':
      return m.error_suspended()
    case 'too_many_attempts':
      return m.error_try_later()
    case 'too_many_open_orders':
      return m.error_too_many_open_orders()
  }
  if (cause.status === 429) return m.error_try_later()
  return cause.status === 503 ? m.pay_gateway_unavailable({ gateway: name }) : m.error_generic()
}

export function PayForm(props: Props) {
  const { title, amount, terms, choice, currencyNote, source, fixedTax, untaxed, onTransfer, onSubmitted, transferNote } = props
  const { onGateway, onGatewayDone, forProject } = props
  const { bankAccount = projectsSource.bankAccount } = props
  const { dueAmount = 0, description = m.pay_due_amount({ amount: formatMoney(dueAmount, terms.currency) }) } = props
  const { current } = usePanel()
  const { currency, taxBasisPoints } = terms
  const bank = useSource(current?.pid, bankAccount)
  const methods: PaymentMethod[] = offeredGateways(terms.gateways, terms)
  // Only once the server has said the account is shown; not while it loads or after a failure.
  if (bank.data?.on === true) methods.push('bank_transfer')
  const [chosen, setMethod] = useState(methods[0])
  const method = methods.includes(chosen) ? chosen : methods[0]
  const [reference, setReference] = useState('')
  const [file, setFile] = useState<File>()
  const fileInput = useRef<HTMLInputElement>(null)
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState<string>()
  const [online, setOnline] = useState<Online>('form')
  // What went wrong with a gateway payment, and for which method and amount; it shows only
  // while those are still chosen.
  const [problem, setProblem] = useState<{ for: string; text: string; closed: boolean }>()
  const running = useRef<AbortController | undefined>(undefined)
  // Set once the client has paid and the server is being asked to confirm it.
  const confirming = useRef<(() => void) | undefined>(undefined)
  useEffect(
    () => () => {
      running.current?.abort()
      // Closed meanwhile: the page shows what is known now, and once more when the wait ends.
      confirming.current?.()
    },
    [],
  )
  const id = useId()

  const tax = amount === undefined ? undefined : (fixedTax ?? taxOn(amount, taxBasisPoints))
  const due = amount === undefined ? undefined : amount + tax!
  const money = (value: number | undefined) => (value === undefined ? '—' : formatMoney(value, currency))
  const byTransfer = method === 'bank_transfer'
  // Without a way to send a reference, or while staff take no reports, bank transfer only
  // shows where to pay.
  const detailsOnly = byTransfer && (!onTransfer || bank.data?.transfers !== true)
  const tooLarge = !!file && file.size > MAX_FILE
  const gateway = !byTransfer && onGateway && hasCheckout(method) ? gateways[method] : undefined
  const picked = `${method}:${amount}`
  const shown = problem?.for === picked ? problem : undefined


  async function payOnline() {
    if (!gateway || !onGateway || due === undefined) return
    const controller = new AbortController()
    running.current = controller
    setOnline('opening')
    setProblem(undefined)
    try {
      const outcome = await onGateway(
        method,
        due,
        () => {
          confirming.current = onGatewayDone
          setOnline('confirming')
          // The dialog closed while the gateway's window was open: the page still shows it.
          if (controller.signal.aborted) onGatewayDone?.()
        },
        controller.signal,
      )
      confirming.current = undefined
      if (outcome === 'closed') {
        setProblem({ for: picked, text: m.pay_gateway_closed(), closed: true })
        setOnline('form')
        return
      }
      setOnline(outcome)
      onGatewayDone?.()
    } catch (cause) {
      if (cause instanceof Abandoned || controller.signal.aborted) return
      setProblem({ for: picked, text: gatewayProblem(cause, gateway.name), closed: false })
      setOnline('form')
      if (cause instanceof ApiError && cause.status === 409) onGatewayDone?.()
    }
  }

  if (gateway && online !== 'form' && online !== 'opening') {
    const waiting = online === 'confirming'
    return (
      <>
        <DialogHeader>
          <DialogTitle className="wrap-anywhere">{title}</DialogTitle>
        </DialogHeader>
        <DialogPanel>
          <p role="status" className="flex items-center gap-2 text-lg font-semibold">
            {waiting ? (
              <Spinner aria-hidden="true" />
            ) : (
              online === 'paid' && <HugeiconsIcon icon={CheckmarkCircle02Icon} className="size-6 shrink-0 text-success-foreground" aria-hidden="true" />
            )}
            {waiting && m.pay_gateway_waiting()}
            {online === 'paid' &&
              (forProject ? m.pay_project_paid({ amount: money(due) }) : m.pay_gateway_paid({ amount: money(due) }))}
            {online === 'slow' &&
              (forProject ? m.pay_project_slow({ gateway: gateway.name }) : m.pay_gateway_slow({ gateway: gateway.name }))}
          </p>
        </DialogPanel>
        <DialogFooter>
          <DialogClose render={<Button variant={online === 'paid' ? 'default' : 'ghost'} />}>
            {online === 'paid' ? m.done() : m.close()}
          </DialogClose>
        </DialogFooter>
      </>
    )
  }

  async function submit(event: FormEvent) {
    event.preventDefault()
    if (!byTransfer || !onTransfer || !bank.data || amount === undefined || !reference.trim() || tooLarge) return
    setBusy(true)
    setFailed(undefined)
    try {
      await onTransfer(amount, reference.trim(), file)
      onSubmitted()
    } catch (cause) {
      setFailed(transferProblem(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <form className="contents" onSubmit={submit}>
      <DialogHeader>
        <DialogTitle className="wrap-anywhere">{title}</DialogTitle>
        <DialogDescription>{description}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="grid items-start gap-4 md:grid-cols-2 md:gap-8">
        <div className="flex min-w-0 flex-col gap-4">
          {choice}
          {source}
          <dl className="grid grid-cols-[1fr_auto] gap-y-1 tabular-nums">
            {!untaxed && (
              <>
            <dt className="pe-4 text-muted-foreground">{m.pay_breakdown_amount()}</dt>
            <dd className="justify-self-end">
              <bdi>{money(amount)}</bdi>
            </dd>
            <dt className="pe-4 text-muted-foreground">
              {m.pay_breakdown_tax({ rate: formatPercent(taxBasisPoints / 10_000) })}
            </dt>
            <dd className="justify-self-end">
              <bdi>{money(tax)}</bdi>
            </dd>
              </>
            )}
            <dt className="border-t pt-1 font-bold">{m.pay_breakdown_total()}</dt>
            <dd className="justify-self-stretch border-t pt-1 text-end font-bold">
              <bdi>{money(due)}</bdi>
            </dd>
          </dl>
          {!detailsOnly && (
            <Alert>
              <HugeiconsIcon icon={InformationCircleIcon} aria-hidden="true" />
              <AlertDescription id={`${id}-note`} className="text-foreground">
                {byTransfer ? (transferNote ?? m.pay_reference_sample()) : gateway ? m.pay_gateway_opens({ gateway: gateway.name }) : m.pay_coming()}
              </AlertDescription>
            </Alert>
          )}
        </div>
        <div className="flex min-w-0 flex-col gap-3">
          <div className="flex flex-col gap-2">
            <p id={`${id}-method`} className="text-sm font-semibold">
              {m.pay_method()}
            </p>
            <RadioGroup
              className="grid gap-2 sm:grid-cols-2"
              value={method ?? null}
              onValueChange={(value) => setMethod(value as PaymentMethod)}
              aria-labelledby={`${id}-method`}
            >
              {methods.map((value, index) => (
                <label key={value} className={option}>
                  <Radio value={value} />
                  <MethodName method={value} />
                  {index === 0 && value !== 'bank_transfer' && (
                    <Badge variant="info" className="ms-auto">
                      {m.pay_suggested()}
                    </Badge>
                  )}
                </label>
              ))}
            </RadioGroup>
          </div>
          {detailsOnly ? (
            <>
              <BankDetails {...bank} />
              <Alert>
                <HugeiconsIcon icon={InformationCircleIcon} aria-hidden="true" />
                <AlertDescription className="text-foreground">{m.pay_transfer_reaches_us()}</AlertDescription>
              </Alert>
            </>
          ) : byTransfer ? (
            <>
              <BankDetails {...bank} />
              <div className="flex flex-col gap-1.5">
                <label htmlFor={`${id}-reference`} className="text-sm font-semibold">
                  {m.pay_reference()}
                </label>
                <Input
                  id={`${id}-reference`}
                  dir="ltr"
                  maxLength={64}
                  autoComplete="off"
                  value={reference}
                  onChange={(event) => setReference(asciiDigits(event.target.value))}
                  aria-describedby={`${id}-reference-hint ${id}-note`}
                />
                <p id={`${id}-reference-hint`} className="text-sm text-muted-foreground">
                  {m.pay_reference_hint()}
                </p>
              </div>
              {transferNote && (
                <div className="relative flex flex-col gap-1.5">
                  <label id={`${id}-file-label`} htmlFor={`${id}-file`} className="text-sm font-semibold">
                    {m.pay_transfer_file()}
                  </label>
                  <input
                    ref={fileInput}
                    id={`${id}-file`}
                    type="file"
                    accept="image/png,image/jpeg,application/pdf"
                    className="sr-only"
                    tabIndex={-1}
                    // The browser words this control in its own language; the button below opens it.
                    aria-hidden="true"
                    onChange={(event) => {
                      const next = event.target.files?.[0]
                      if (next) setFile(next)
                      // So that the same file can be chosen again after it was removed.
                      event.target.value = ''
                    }}
                  />
                  <div className="flex flex-wrap items-center gap-2">
                    <Button
                      variant="outline"
                      aria-describedby={`${id}-file-label ${id}-file-hint`}
                      onClick={() => fileInput.current?.click()}
                    >
                      <HugeiconsIcon icon={FileUploadIcon} aria-hidden="true" />
                      {m.pay_transfer_file_choose()}
                    </Button>
                    {file && (
                      <Button variant="ghost" onClick={() => setFile(undefined)}>
                        <HugeiconsIcon icon={Delete02Icon} aria-hidden="true" />
                        {m.pay_transfer_file_remove()}
                      </Button>
                    )}
                  </div>
                  <p role="status" className="text-sm wrap-anywhere empty:hidden">
                    {file && <bdi>{file.name}</bdi>}
                  </p>
                  <p
                    id={`${id}-file-hint`}
                    className={`text-sm ${tooLarge ? 'text-destructive-foreground' : 'text-muted-foreground'}`}
                  >
                    {tooLarge ? m.pay_transfer_file_large() : m.pay_transfer_file_hint()}
                  </p>
                </div>
              )}
            </>
          ) : gateway ? (
            <p className="text-sm text-muted-foreground">
              {forProject ? m.pay_project_gateway_note() : m.pay_gateway_note({ gateway: gateway.name })}
            </p>
          ) : (
            <p className="text-sm text-muted-foreground">{currencyNote ?? m.pay_local_currency()}</p>
          )}
        </div>
      </DialogPanel>
      {/* Errors sit in the footer, next to the button that caused them: on a phone the panel
          scrolls under the sticky footer, and a message at the panel's end would be hidden. */}
      <DialogFooter className="sm:flex-wrap">
        <DialogClose render={<Button variant={detailsOnly ? 'default' : 'ghost'} />}>{m.close()}</DialogClose>
        {detailsOnly ? null : byTransfer ? (
          <Button type="submit" disabled={busy || !bank.data || amount === undefined || !reference.trim() || tooLarge}>
            {busy && <Spinner aria-hidden="true" />}
            {m.pay_submit_approval()}
          </Button>
        ) : gateway ? (
          <Button type="button" disabled={online === 'opening' || amount === undefined} onClick={payOnline}>
            {online === 'opening' && <Spinner aria-hidden="true" />}
            {shown?.closed
              ? m.retry()
              : due === undefined
                ? m.pay()
                : m.pay_with_gateway({ amount: formatMoney(due, currency), gateway: gateway.name })}
          </Button>
        ) : (
          <Button disabled aria-describedby={`${id}-note`}>
            {due === undefined ? m.pay() : m.pay_amount({ amount: formatMoney(due, currency) })}
          </Button>
        )}
        {/* Last in the DOM so the reversed column on a phone puts it above the buttons. */}
        {gateway && shown && (
          <p role="alert" className={`${footerNote} ${shown.closed ? 'font-semibold' : 'text-destructive-foreground'}`}>
            {shown.text}
          </p>
        )}
        {failed && byTransfer && (
          <p role="alert" className={`${footerNote} text-destructive-foreground`}>
            {failed}
          </p>
        )}
      </DialogFooter>
    </form>
  )
}
