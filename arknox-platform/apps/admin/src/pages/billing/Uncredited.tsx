import { Alert02Icon, Copy01Icon } from '@hugeicons/core-free-icons'
import { type ReactNode, useId, useState } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardFooter, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { CodeInput } from '../../components/CodeInput'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { TextField } from '../../components/TextField'
import { copyText } from '../../copyText'
import { ApiError, api, type UncreditedPayment } from '../../data'
import { balanceHref } from '../../data/balance'
import { formatDate, formatDateTime, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'

// Money Razorpay took that no balance shows (payments-razorpay.md, wireframe approved on 2026-12-24). Owner and
// Finance end each one with an authenticator code: into the balance, or as refunded in Razorpay.

const DECIDED_SHOWN = 5
const NOTE_LIMIT = 500

type Decision = { payment: UncreditedPayment; add: boolean }

/** What is not refunded yet: all that can still be added to the balance. */
const left = (payment: UncreditedPayment) => Math.max(0, payment.amount - payment.refunded)

export function Uncredited({ payments, reload }: { payments: UncreditedPayment[]; reload: () => void }) {
  const [decision, setDecision] = useState<Decision>()
  const [all, setAll] = useState(false)
  const waiting = payments.filter((payment) => payment.status === 'waiting')
  const decided = payments.filter((payment) => payment.status !== 'waiting')
  if (payments.length === 0) return null

  return (
    <section className="flex flex-col gap-3">
      {waiting.length > 0 && (
        <>
          <div className="flex flex-col gap-1">
            <h2 className="font-semibold text-base">{m.uncredited_title()}</h2>
            <p className="text-muted-foreground text-sm">{m.uncredited_hint()}</p>
          </div>
          <ul className="grid gap-4 xl:grid-cols-2">
            {waiting.map((payment) => (
              <li key={payment.pid}>
                <Waiting payment={payment} onDecide={(add) => setDecision({ payment, add })} />
              </li>
            ))}
          </ul>
        </>
      )}
      {decided.length > 0 && (
        <div className="flex flex-col gap-3">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-semibold text-sm">{m.uncredited_decided()}</h2>
            {!all && decided.length > DECIDED_SHOWN && (
              <Button variant="ghost" size="sm" onClick={() => setAll(true)}>
                {m.rate_holds_show_all()}
              </Button>
            )}
          </div>
          <Card>
            <ul className="divide-y">
              {(all ? decided : decided.slice(0, DECIDED_SHOWN)).map((payment) => (
                <li key={payment.pid} className="flex flex-col gap-1 p-4 text-sm sm:flex-row sm:items-start sm:justify-between">
                  <span className="flex min-w-0 flex-col gap-0.5">
                    <span>
                      <bdi className="font-medium tabular-nums">{formatMoney(payment.credited ?? payment.amount, payment.currency)}</bdi>{' '}
                      <Link to={balanceHref(payment.client)} className="hover:underline">
                        <bdi>{payment.client.name}</bdi>
                      </Link>
                    </span>
                    <bdi dir="ltr" className="self-start break-all font-mono text-muted-foreground text-xs">
                      {payment.payment}
                      {payment.status === 'refunded' && payment.refund && ` · ${payment.refund}`}
                    </bdi>
                    {payment.note && (
                      <span dir="auto" className="text-muted-foreground">
                        {payment.note}
                      </span>
                    )}
                  </span>
                  <span className="flex flex-wrap items-center gap-2 sm:justify-end">
                    <Badge variant={payment.status === 'credited' ? 'success' : 'outline'}>
                      {payment.status === 'credited' ? m.uncredited_credited() : m.uncredited_refunded()}
                    </Badge>
                    <span className="text-muted-foreground text-xs">
                      <bdi>{payment.decidedBy}</bdi> · {payment.decidedAt && formatDateTime(payment.decidedAt)}
                    </span>
                  </span>
                </li>
              ))}
            </ul>
          </Card>
        </div>
      )}
      {decision && (decision.add ? <Add payment={decision.payment} onClose={() => setDecision(undefined)} onDone={reload} /> : <Refunded payment={decision.payment} onClose={() => setDecision(undefined)} onDone={reload} />)}
    </section>
  )
}

function why(payment: UncreditedPayment) {
  if (payment.why === 'order_paid') return m.uncredited_order_paid()
  return payment.currency === payment.askedCurrency ? m.uncredited_amount_differs() : m.uncredited_currency_differs()
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5 sm:flex-row sm:gap-3">
      <dt className="shrink-0 text-muted-foreground text-sm sm:w-28">{label}</dt>
      <dd className="min-w-0 text-sm tabular-nums">{children}</dd>
    </div>
  )
}

function Waiting({ payment, onDecide }: { payment: UncreditedPayment; onDecide: (add: boolean) => void }) {
  const title = useId()
  return (
    <Card className="h-full">
      <CardPanel className="flex flex-1 flex-col gap-4">
        <div className="flex items-start justify-between gap-2">
          <div id={title} className="flex min-w-0 flex-col gap-0.5">
            <bdi className="self-start font-semibold text-xl tabular-nums">{formatMoney(payment.amount, payment.currency)}</bdi>
            <Link to={balanceHref(payment.client)} className="self-start font-medium text-sm hover:underline">
              <bdi>{payment.client.name}</bdi>
            </Link>
          </div>
          <Badge variant="warning">{m.uncredited_waiting()}</Badge>
        </div>
        <dl className="flex flex-col gap-2">
          <Row label={m.uncredited_why()}>
            {why(payment)}
            {payment.why === 'order_paid' && payment.paidBy && (
              <>
                {' '}
                <bdi dir="ltr" className="break-all font-mono text-muted-foreground text-xs">
                  {payment.paidBy}
                </bdi>
              </>
            )}
          </Row>
          <Row label={m.uncredited_asked()}>
            <bdi>{formatMoney(payment.asked, payment.askedCurrency)}</bdi>
          </Row>
          <Row label={m.uncredited_payment()}>
            <span className="flex flex-wrap items-center gap-1">
              <bdi dir="ltr" className="break-all font-mono text-xs">
                {payment.payment}
              </bdi>
              <Button variant="ghost" size="icon-xs" aria-label={m.copy()} onClick={() => void copyText(payment.payment)}>
                <Icon icon={Copy01Icon} />
              </Button>
            </span>
          </Row>
          <Row label={m.uncredited_arrived()}>{formatDateTime(payment.arrivedAt)}</Row>
        </dl>
        {(payment.refunded > 0 || payment.disputed) && (
          <Alert variant="warning">
            <Icon icon={Alert02Icon} />
            <AlertDescription>
              {payment.refunded > 0 && payment.refundedAt && (
                <p>{m.uncredited_refund_part({ amount: formatMoney(payment.refunded, payment.currency), date: formatDate(payment.refundedAt) })}</p>
              )}
              {payment.disputed && <p>{m.uncredited_disputed()}</p>}
            </AlertDescription>
          </Alert>
        )}
      </CardPanel>
      <CardFooter className="flex-col gap-2 border-t pt-4 sm:flex-row sm:justify-end">
        <Button variant="outline" className="w-full sm:w-auto" aria-describedby={title} onClick={() => onDecide(false)}>
          {m.uncredited_refunded_action()}
        </Button>
        {left(payment) > 0 && (
          <Button className="w-full sm:w-auto" aria-describedby={title} onClick={() => onDecide(true)}>
            {m.uncredited_add_action()}
          </Button>
        )}
      </CardFooter>
    </Card>
  )
}

type DialogProps = { payment: UncreditedPayment; onClose: () => void; onDone: () => void }

/** Runs a decision; when the card is out of date the list behind the dialog is read again too. */
async function decide(call: Promise<void>, onDone: () => void) {
  try {
    await call
  } catch (error) {
    if (error instanceof ApiError && (error.code === 'already_decided' || error.code === 'payment_refunded')) onDone()
    throw error
  }
  onDone()
}

function Add({ payment, onClose, onDone }: DialogProps) {
  const [note, setNote] = useState('')
  const [code, setCode] = useState('')
  const amount = left(payment)
  const money = (value: number) => formatMoney(value, payment.currency)

  return (
    <FormDialog
      title={m.uncredited_add_title()}
      description={m.uncredited_add_from({ amount: money(payment.amount), payment: payment.payment })}
      submitLabel={m.uncredited_add_title()}
      done={m.uncredited_credited()}
      blocked={code.length < 6}
      onClose={onClose}
      onSubmit={() => decide(api.creditPayment(payment.pid, note.trim() || undefined, code), onDone)}
    >
      <div className="flex flex-col gap-2 rounded-xl border px-3 py-2 text-sm">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-muted-foreground">{m.uncredited_balance_of({ client: payment.client.name })}</span>
          <span className="font-semibold tabular-nums">
            <bdi>{money(payment.balance ?? 0)}</bdi> <span className="inline-block text-muted-foreground rtl:rotate-180">→</span> <bdi>{money((payment.balance ?? 0) + amount)}</bdi>
          </span>
        </div>
        {payment.refunded > 0 && <p>{m.uncredited_add_less({ refunded: money(payment.refunded) })}</p>}
        <p className="text-muted-foreground">{m.uncredited_auto_pay()}</p>
      </div>
      {payment.disputed && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertDescription>{m.uncredited_disputed()}</AlertDescription>
        </Alert>
      )}
      <Field name="note">
        <FieldLabel>{m.uncredited_note()}</FieldLabel>
        <Textarea dir="auto" maxLength={NOTE_LIMIT} value={note} onChange={(event) => setNote(event.target.value)} />
        <FieldDescription>{m.uncredited_note_hint()}</FieldDescription>
      </Field>
      <CodeInput label={m.your_code()} value={code} onChange={setCode} />
    </FormDialog>
  )
}

function Refunded({ payment, onClose, onDone }: DialogProps) {
  // Marking it ends the whole payment, so a refund of a part is no reason to.
  const unfinished = payment.refunded > 0 && left(payment) > 0
  // Razorpay may have told us the refund already.
  const [refund, setRefund] = useState(unfinished ? '' : (payment.refund ?? ''))
  const [code, setCode] = useState('')

  return (
    <FormDialog
      title={m.uncredited_refund_title()}
      description={m.uncredited_refund_hint({ payment: payment.payment })}
      submitLabel={m.uncredited_refund_submit()}
      done={m.uncredited_refund_done()}
      blocked={unfinished || code.length < 6 || !refund.trim()}
      onClose={onClose}
      onSubmit={() => decide(api.markPaymentRefunded(payment.pid, refund.trim(), code), onDone)}
    >
      {unfinished && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertDescription>
            {m.uncredited_refund_unfinished({
              refunded: formatMoney(payment.refunded, payment.currency),
              amount: formatMoney(payment.amount, payment.currency),
            })}
          </AlertDescription>
        </Alert>
      )}
      <TextField name="refund" label={m.uncredited_refund_id()} required dir="ltr" autoComplete="off" spellCheck={false} placeholder="rfnd_" maxLength={64} value={refund} onValueChange={setRefund} />
      <CodeInput label={m.your_code()} value={code} onChange={setCode} />
    </FormDialog>
  )
}
