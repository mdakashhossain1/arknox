import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useState, type FormEvent, type ReactNode, type RefObject } from 'react'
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
import { formatMoney, formatPercent } from '../format'
import { m } from '../paraglide/messages'
import { offeredGateways } from '../projects/gateways'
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
  onTransfer: (amount: number, reference: string) => Promise<void>
  onSubmitted: () => void
  /** Where the bank details come from; hosting still passes its sample account. */
  bankAccount?: (orgPid: string) => Promise<BankAccount>
}

export function PayForm(props: Props) {
  const { title, amount, terms, choice, currencyNote, source, fixedTax, untaxed, onTransfer, onSubmitted } = props
  const { bankAccount = projectsSource.bankAccount } = props
  const { dueAmount = 0, description = m.pay_due_amount({ amount: formatMoney(dueAmount, terms.currency) }) } = props
  const { current } = usePanel()
  const { currency, taxBasisPoints } = terms
  const bank = useSource(current?.pid, bankAccount)
  const methods: PaymentMethod[] = offeredGateways(terms.gateways, terms)
  if (bank.data?.on !== false) methods.push('bank_transfer')
  const [chosen, setMethod] = useState(methods[0])
  const method = methods.includes(chosen) ? chosen : methods[0]
  const [reference, setReference] = useState('')
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState(false)
  const id = useId()

  const tax = amount === undefined ? undefined : (fixedTax ?? taxOn(amount, taxBasisPoints))
  const due = amount === undefined ? undefined : amount + tax!
  const money = (value: number | undefined) => (value === undefined ? '—' : formatMoney(value, currency))
  const byTransfer = method === 'bank_transfer'

  async function submit(event: FormEvent) {
    event.preventDefault()
    if (!byTransfer || !bank.data || amount === undefined || !reference.trim()) return
    setBusy(true)
    setFailed(false)
    try {
      await onTransfer(amount, reference.trim())
      onSubmitted()
    } catch {
      setFailed(true)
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
          <Alert>
            <HugeiconsIcon icon={InformationCircleIcon} aria-hidden="true" />
            <AlertDescription id={`${id}-note`} className="text-foreground">
              {byTransfer ? m.pay_reference_sample() : m.pay_coming()}
            </AlertDescription>
          </Alert>
        </div>
        <div className="flex min-w-0 flex-col gap-3">
          <div className="flex flex-col gap-2">
            <p id={`${id}-method`} className="text-sm font-semibold">
              {m.pay_method()}
            </p>
            <RadioGroup
              className="grid gap-2 sm:grid-cols-2"
              value={method}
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
          {byTransfer ? (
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
                  onChange={(event) => setReference(event.target.value)}
                  aria-describedby={`${id}-reference-hint ${id}-note`}
                />
                <p id={`${id}-reference-hint`} className="text-sm text-muted-foreground">
                  {m.pay_reference_hint()}
                </p>
              </div>
            </>
          ) : (
            <p className="text-sm text-muted-foreground">{currencyNote ?? m.pay_local_currency()}</p>
          )}
          {failed && (
            <p role="alert" className="text-sm text-destructive-foreground">
              {m.error_generic()}
            </p>
          )}
        </div>
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button variant="ghost" />}>{m.close()}</DialogClose>
        {byTransfer ? (
          <Button type="submit" disabled={busy || !bank.data || amount === undefined || !reference.trim()}>
            {busy && <Spinner aria-hidden="true" />}
            {m.pay_submit_approval()}
          </Button>
        ) : (
          <Button disabled aria-describedby={`${id}-note`}>
            {due === undefined ? m.pay() : m.pay_amount({ amount: formatMoney(due, currency) })}
          </Button>
        )}
      </DialogFooter>
    </form>
  )
}
