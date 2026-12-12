import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useRef, useState, type FormEvent, type RefObject } from 'react'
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
import { projectsSource } from '../projects/sample'
import { offeredGateways } from '../projects/gateways'
import { splitPayment, type Part } from '../projects/split'
import { taxOn, totals } from '../projects/totals'
import type { Instalment, PaymentMethod, Project } from '../projects/types'
import { usePanel } from '../shell/panel'
import { BalanceAmount, InstalmentAmount, option } from './AmountChoice'
import { MethodName } from './MethodName'

export type PayTarget = { instalment?: Instalment }

type Props = {
  target: PayTarget | undefined
  project: Project
  focusAfterSubmit: RefObject<HTMLElement | null>
  onSubmitted: () => void
  onClose: () => void
}

export function PayDialog({ target, project, focusAfterSubmit, onSubmitted, onClose }: Props) {
  const [shown, setShown] = useState(target)
  const submitted = useRef(false)
  if (target && target !== shown) setShown(target)

  function finalFocus() {
    return submitted.current ? focusAfterSubmit.current : true
  }

  return (
    <Dialog
      open={!!target}
      onOpenChange={(open) => {
        if (open) return
        submitted.current = false
        onClose()
      }}
    >
      <DialogPopup finalFocus={finalFocus} className={shown?.instalment ? '' : 'sm:max-w-3xl'}>
        {shown && (
          <PayForm
            instalment={shown.instalment}
            project={project}
            onSubmitted={() => {
              submitted.current = true
              onSubmitted()
              onClose()
            }}
          />
        )}
      </DialogPopup>
    </Dialog>
  )
}


type FormProps = { instalment?: Instalment; project: Project; onSubmitted: () => void }

function PayForm({ instalment, project, onSubmitted }: FormProps) {
  const { current } = usePanel()
  const { currency } = project
  const methods: PaymentMethod[] = [...offeredGateways(project.gateways, project), 'bankTransfer']
  const [{ dues, payable }] = useState(() => totals(project))
  const full = instalment ? (dues.find((due) => due.pid === instalment.pid)?.open ?? 0) : payable
  const nextDue = dues.find((due) => due.open > 0)?.open
  const [amount, setAmount] = useState<number | undefined>(instalment ? full : (nextDue ?? payable))
  const [method, setMethod] = useState(methods[0])
  const [reference, setReference] = useState('')
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState(false)
  const id = useId()

  const tax = amount === undefined ? undefined : taxOn(amount, project.taxBasisPoints)
  const due = amount === undefined ? undefined : amount + tax!
  const money = (value: number | undefined) => (value === undefined ? '—' : formatMoney(value, currency))
  const byTransfer = method === 'bankTransfer'

  async function submit(event: FormEvent) {
    event.preventDefault()
    if (!byTransfer || amount === undefined || !reference.trim()) return
    setBusy(true)
    setFailed(false)
    try {
      await projectsSource.submitTransfer(current!.pid, project.pid, {
        amount,
        reference: reference.trim(),
        instalmentPid: instalment?.pid,
      })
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
        <DialogTitle className="wrap-anywhere">
          {instalment ? m.pay_title({ name: instalment.title }) : m.pay_title({ name: project.name })}
        </DialogTitle>
        <DialogDescription>{m.pay_due_amount({ amount: formatMoney(full, currency) })}</DialogDescription>
      </DialogHeader>
      <DialogPanel className={instalment ? 'flex flex-col gap-4' : 'grid items-start gap-6 md:grid-cols-2'}>
        <div className="flex min-w-0 flex-col gap-4">
        {instalment ? (
          <InstalmentAmount full={full} currency={currency} onChange={setAmount} />
        ) : (
          <>
            <BalanceAmount
              amount={amount}
              max={payable}
              nextDue={nextDue}
              currency={currency}
              onChange={setAmount}
            />
            {amount !== undefined && <Split parts={splitPayment(dues, amount)} currency={currency} />}
          </>
        )}
        </div>
        <div className="flex min-w-0 flex-col gap-4">
        <dl className="grid grid-cols-[1fr_auto] gap-y-1 tabular-nums">
          <dt className="pe-4 text-muted-foreground">{m.pay_breakdown_amount()}</dt>
          <dd className="justify-self-end">
            <bdi>{money(amount)}</bdi>
          </dd>
          <dt className="pe-4 text-muted-foreground">
            {m.pay_breakdown_tax({ rate: formatPercent(project.taxBasisPoints / 10_000) })}
          </dt>
          <dd className="justify-self-end">
            <bdi>{money(tax)}</bdi>
          </dd>
          <dt className="border-t pt-1 font-bold">{m.pay_breakdown_total()}</dt>
          <dd className="justify-self-stretch border-t pt-1 text-end font-bold">
            <bdi>{money(due)}</bdi>
          </dd>
        </dl>
        <div className="flex flex-col gap-2">
          <p id={`${id}-method`} className="text-sm font-semibold">
            {m.pay_method()}
          </p>
          <RadioGroup
            value={method}
            onValueChange={(value) => setMethod(value as PaymentMethod)}
            aria-labelledby={`${id}-method`}
          >
            {methods.map((value, index) => (
              <label key={value} className={option}>
                <Radio value={value} />
                <MethodName method={value} />
                {index === 0 && value !== 'bankTransfer' && (
                  <Badge variant="info" className="ms-auto">
                    {m.pay_suggested()}
                  </Badge>
                )}
              </label>
            ))}
          </RadioGroup>
        </div>
        {byTransfer ? (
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
        ) : (
          <p className="text-sm text-muted-foreground">{m.pay_local_currency()}</p>
        )}
        <Alert>
          <HugeiconsIcon icon={InformationCircleIcon} aria-hidden="true" />
          <AlertDescription id={`${id}-note`} className="text-foreground">
            {byTransfer ? m.pay_reference_sample() : m.pay_coming()}
          </AlertDescription>
        </Alert>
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
          <Button type="submit" disabled={busy || amount === undefined || !reference.trim()}>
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

function Split({ parts, currency }: { parts: Part[]; currency: string }) {
  const id = useId()

  function label({ instalmentPid, title, settles }: Part) {
    if (!instalmentPid) return m.pay_split_advance()
    return settles ? m.pay_split_full({ title }) : m.pay_split_part({ title })
  }

  return (
    <div className="flex flex-col gap-1.5">
      <p id={id} className="text-sm font-semibold">
        {m.pay_split_title()}
      </p>
      <ul aria-labelledby={id} className="flex flex-col gap-1 rounded-lg bg-stage px-3 py-2 text-sm tabular-nums">
        {parts.map((part) => (
          <li key={part.instalmentPid ?? 'advance'} className="flex justify-between gap-4">
            <span className="min-w-0 wrap-anywhere">{label(part)}</span>
            <bdi className="shrink-0">{formatMoney(part.amount, currency)}</bdi>
          </li>
        ))}
      </ul>
      <p className="text-sm text-muted-foreground">{m.pay_one_charge()}</p>
    </div>
  )
}
