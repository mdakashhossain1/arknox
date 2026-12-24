import { Alert02Icon, InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useId, useState } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardFooter, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { CodeInput } from '../../components/CodeInput'
import { CopyId } from '../../components/CopyId'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { LoadFailure } from '../../components/states'
import { ApiError, api, type GatewayReversal, type TakeBackPreview } from '../../data'
import { balanceHref } from '../../data/balance'
import { formatDate, formatDateTime, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { reasonGiven, reasonLimit, reasonProblem, reasonToSend } from '../../reason'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { lineSubject } from '../balanceLine'
import { CardRow } from './CardRow'

// Refunds and disputes of money that is still in a client's balance (payments-razorpay.md, wireframe approved on
// 2026-12-24). Nothing leaves the balance by itself: an Owner takes it back or closes the card. Finance only sees it.

const DECIDED_SHOWN = 5

type Decision = { reversal: GatewayReversal; take: boolean; opener: Element }

const money = (reversal: GatewayReversal, value: number) => formatMoney(value, reversal.currency)

const source = (reversal: GatewayReversal) => {
  const names = { amount: money(reversal, reversal.amount), id: reversal.reference, payment: reversal.payment }
  return reversal.kind === 'refund' ? m.reversals_of_refund(names) : m.reversals_of_dispute(names)
}

export function Reversals({ reversals, reload }: { reversals: GatewayReversal[]; reload: () => void }) {
  const [decision, setDecision] = useState<Decision>()
  const [all, setAll] = useState(false)
  const decides = can(useStaff().role, 'adjust_balance')
  const open = reversals.filter((reversal) => reversal.status === 'open' || reversal.status === 'waiting')
  const decided = reversals.filter((reversal) => reversal.status === 'taken' || reversal.status === 'closed')
  if (reversals.length === 0) return null
  const end = () => setDecision(undefined)

  return (
    <section className="flex flex-col gap-3">
      {open.length > 0 && (
        <>
          <div className="flex flex-col gap-1">
            <h2 className="font-semibold text-base">{m.reversals_title()}</h2>
            <p className="text-muted-foreground text-sm">{m.reversals_hint()}</p>
          </div>
          <ul className="grid gap-4 xl:grid-cols-2 xl:[&>li:only-child]:col-span-2">
            {open.map((reversal) => (
              <li key={reversal.pid} className="@container">
                <Reversal reversal={reversal} decides={decides} onDecide={(take, opener) => setDecision({ reversal, take, opener })} />
              </li>
            ))}
          </ul>
        </>
      )}
      {decided.length > 0 && (
        <div className="flex flex-col gap-3">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-semibold text-sm">{m.reversals_decided()}</h2>
            {!all && decided.length > DECIDED_SHOWN && (
              <Button variant="ghost" size="sm" onClick={() => setAll(true)}>
                {m.rate_holds_show_all()}
              </Button>
            )}
          </div>
          <Card>
            <ul className="divide-y">
              {(all ? decided : decided.slice(0, DECIDED_SHOWN)).map((reversal) => (
                <li key={reversal.pid} className="flex flex-col gap-1 p-4 text-sm sm:flex-row sm:items-start sm:justify-between">
                  <span className="flex min-w-0 flex-col gap-0.5">
                    <span>
                      <bdi className="font-medium tabular-nums">{money(reversal, reversal.taken ?? reversal.amount)}</bdi>{' '}
                      <Link to={balanceHref(reversal.client)} className="hover:underline">
                        <bdi>{reversal.client.name}</bdi>
                      </Link>
                    </span>
                    <bdi dir="ltr" className="self-start break-all font-mono text-muted-foreground text-xs">
                      {reversal.reference} · {reversal.payment}
                    </bdi>
                    {reversal.note && (
                      <span dir="auto" className="break-words text-muted-foreground">
                        {reversal.note}
                      </span>
                    )}
                  </span>
                  <span className="flex flex-wrap items-center gap-2 sm:justify-end">
                    <Badge variant={reversal.status === 'taken' ? 'success' : 'outline'}>{reversal.status === 'taken' ? m.reversals_taken() : m.reversals_closed()}</Badge>
                    <span className="text-muted-foreground text-xs">
                      <bdi>{reversal.decidedBy}</bdi> · {reversal.decidedAt && formatDateTime(reversal.decidedAt)}
                    </span>
                  </span>
                </li>
              ))}
            </ul>
          </Card>
        </div>
      )}
      {decision?.take && <TakeBack reversal={decision.reversal} onClose={end} onDone={reload} onInstead={() => setDecision({ ...decision, take: false })} />}
      {decision && !decision.take && <Close reversal={decision.reversal} opener={decision.opener} onClose={end} onDone={reload} />}
    </section>
  )
}

function badge(reversal: GatewayReversal) {
  if (reversal.kind === 'refund') return m.reversals_refund()
  return reversal.status === 'open' ? m.reversals_dispute_open() : m.reversals_dispute_lost()
}

function Reversal({ reversal, decides, onDecide }: { reversal: GatewayReversal; decides: boolean; onDecide: (take: boolean, opener: Element) => void }) {
  const title = useId()
  const waiting = reversal.status === 'waiting'

  return (
    <Card className="h-full">
      <CardPanel className="flex flex-1 flex-col gap-4">
        <div className="flex items-start justify-between gap-2">
          <div id={title} className="flex min-w-0 flex-col gap-0.5">
            <bdi className="self-start font-semibold text-xl tabular-nums">{money(reversal, reversal.amount)}</bdi>
            <Link to={balanceHref(reversal.client)} className="self-start font-medium text-sm hover:underline">
              <bdi>{reversal.client.name}</bdi>
            </Link>
          </div>
          <Badge variant={waiting ? 'warning' : 'outline'}>{badge(reversal)}</Badge>
        </div>
        <dl className="flex flex-col gap-2 @2xl:grid @2xl:grid-cols-2 @2xl:gap-x-8">
          <CardRow label={m.uncredited_payment()}>
            <CopyId id={reversal.payment} />
            {m.reversals_added({ amount: money(reversal, reversal.added), date: formatDate(reversal.addedAt) })}
          </CardRow>
          <CardRow label={reversal.kind === 'refund' ? m.reversals_refund() : m.reversals_dispute()}>
            <CopyId id={reversal.reference} />
            {formatDateTime(reversal.reportedAt)}
          </CardRow>
        </dl>
        {(!waiting || !decides) && (
          <Alert variant="info">
            <Icon icon={InformationCircleIcon} />
            <AlertDescription>{waiting ? m.reversals_owner_decides() : m.reversals_open_hint()}</AlertDescription>
          </Alert>
        )}
      </CardPanel>
      {waiting && decides && (
        <CardFooter className="flex-col gap-2 border-t pt-4 sm:flex-row sm:justify-end">
          <Button variant="outline" className="w-full sm:w-auto" aria-describedby={title} onClick={(event) => onDecide(false, event.currentTarget)}>
            {m.reversals_close_action()}
          </Button>
          <Button className="w-full sm:w-auto" aria-describedby={title} onClick={(event) => onDecide(true, event.currentTarget)}>
            {m.reversals_take_action()}
          </Button>
        </CardFooter>
      )}
    </Card>
  )
}

type DialogProps = { reversal: GatewayReversal; onClose: () => void; onDone: () => void }

const isCode = (error: unknown, ...codes: string[]) => error instanceof ApiError && codes.includes(error.code)

function TakeBack({ reversal, onClose, onDone, onInstead }: DialogProps & { onInstead: () => void }) {
  const preview = useLoad(async () => {
    try {
      return await api.previewTakeBack(reversal.pid)
    } catch (error) {
      // Decided or won since the list was read: show that behind the dialog too.
      if (isCode(error, 'already_decided')) onDone()
      throw error
    }
  }, reversal.pid)
  const [note, setNote] = useState('')
  const [code, setCode] = useState('')
  const { data } = preview
  const possible = data?.after !== undefined

  return (
    <FormDialog
      title={m.reversals_take_title()}
      description={source(reversal)}
      submitLabel={!data || possible ? m.reversals_take_submit({ amount: money(reversal, data?.take ?? reversal.amount) }) : m.reversals_close_action()}
      done={m.reversals_taken()}
      destructive={!data || possible}
      blocked={preview.loading || !data || (possible && code.length < 6)}
      onClose={onClose}
      onSubmit={async () => {
        if (!data || !possible) {
          onInstead()
          return false
        }
        try {
          await api.takeBack(reversal.pid, data, note.trim() || undefined, code)
        } catch (error) {
          // The balance moved after the look: show the new figures, and ask for a new code.
          if (isCode(error, 'changed', 'insufficient_balance')) {
            setCode('')
            preview.reload()
          } else if (isCode(error, 'already_decided')) onDone()
          throw error
        }
        onDone()
      }}
    >
      {preview.error === 'already_decided' ? (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertDescription>{m.error_already_decided()}</AlertDescription>
        </Alert>
      ) : preview.error ? (
        <LoadFailure error={preview.error} onRetry={preview.reload} />
      ) : !data ? (
        <Skeleton className="h-32 rounded-xl" />
      ) : !possible ? (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertDescription>{refusal(reversal, data)}</AlertDescription>
        </Alert>
      ) : (
        <>
          <Figures reversal={reversal} preview={data} />
          <Field name="note">
            <FieldLabel>{m.uncredited_note()}</FieldLabel>
            <Textarea dir="auto" maxLength={reasonLimit} value={note} onChange={(event) => setNote(event.target.value)} />
            <FieldDescription>{m.uncredited_note_hint()}</FieldDescription>
          </Field>
          <CodeInput label={m.your_code()} value={code} onChange={setCode} />
        </>
      )}
    </FormDialog>
  )
}

const staffTook = (reversal: GatewayReversal, took: NonNullable<TakeBackPreview['staffTook']>) => ({ amount: money(reversal, took.amount), date: formatDate(took.at) })

/** Why the balance cannot give the money back. */
function refusal(reversal: GatewayReversal, { take, staffTook: took }: TakeBackPreview) {
  if (take === 0) return m.reversals_nothing_left()
  return took ? m.reversals_staff_took(staffTook(reversal, took)) : m.reversals_not_enough()
}

function Line({ label, value, strong }: { label: string; value: string; strong?: boolean }) {
  return (
    <div className={`flex flex-wrap items-baseline justify-between gap-x-3 ${strong ? 'font-semibold' : ''}`}>
      <dt className={strong ? '' : 'text-muted-foreground'}>{label}</dt>
      <dd className="ms-auto tabular-nums">
        <bdi>{value}</bdi>
      </dd>
    </div>
  )
}

function Figures({ reversal, preview }: { reversal: GatewayReversal; preview: TakeBackPreview }) {
  const { take, balance, after = 0 } = preview
  const owed = preview.bills.filter((bill) => bill.owed)
  const settled = preview.bills.filter((bill) => !bill.owed)
  const signed = (value: number) => formatMoney(value, reversal.currency, { signDisplay: 'exceptZero' })

  const bills = (title: string, items: typeof owed) =>
    items.length > 0 && (
      <div className="flex flex-col gap-1.5">
        <p>{title}</p>
        <ul className="flex flex-col gap-1.5 border-s-2 ps-3">
          {items.map((bill) => (
            <li key={bill.pid} className="flex flex-wrap items-baseline justify-between gap-x-3">
              <span className="flex min-w-0 flex-col">
                <bdi className="break-words font-medium">{lineSubject(bill)}</bdi>
                <span className="text-muted-foreground text-xs">{m.reversals_bill_paid({ date: formatDate(bill.at) })}</span>
              </span>
              <bdi className="ms-auto tabular-nums">{signed(-bill.amount)}</bdi>
            </li>
          ))}
        </ul>
      </div>
    )

  return (
    <>
      <div className="flex flex-col gap-2 rounded-xl border p-3 text-sm">
        <dl className="flex flex-col gap-2">
          <Line label={m.reversals_balance_now({ client: reversal.client.name })} value={money(reversal, balance)} />
        </dl>
        {bills(m.reversals_bills({ count: owed.length }), owed)}
        {bills(m.reversals_bills_not_owed(), settled)}
        <dl className="flex flex-col gap-2">
          <Line label={m.reversals_taken()} value={signed(-take)} />
          <Line label={m.reversals_balance_after()} value={money(reversal, after)} strong />
        </dl>
        {take < reversal.amount && <p className="text-muted-foreground">{m.reversals_capped({ take: money(reversal, take) })}</p>}
      </div>
      {(owed.length > 0 || preview.staffTook) && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertDescription>
            {preview.staffTook && <p>{m.reversals_staff_took_hint(staffTook(reversal, preview.staffTook))}</p>}
            {owed.length > 0 && <p>{m.reversals_bills_warning({ count: owed.length })}</p>}
          </AlertDescription>
        </Alert>
      )}
    </>
  )
}

function Close({ reversal, opener, onClose, onDone }: DialogProps & { opener: Element }) {
  const [reason, setReason] = useState('')
  const [code, setCode] = useState('')

  return (
    <FormDialog
      title={m.reversals_close_title()}
      description={source(reversal)}
      submitLabel={m.reversals_close_title()}
      opener={opener}
      done={m.reversals_closed()}
      blocked={!reasonGiven(reason) || code.length < 6}
      onClose={onClose}
      onSubmit={async () => {
        try {
          await api.closeReversal(reversal.pid, reasonToSend(reason), code)
        } catch (error) {
          if (isCode(error, 'already_decided')) onDone()
          throw error
        }
        onDone()
      }}
    >
      <p className="text-sm">{m.reversals_close_hint()}</p>
      <Field name="reason" validate={reasonProblem}>
        <FieldLabel>{m.reason()}</FieldLabel>
        <Textarea required dir="auto" maxLength={reasonLimit} value={reason} onChange={(event) => setReason(event.target.value)} />
        <FieldError />
        <FieldDescription>{m.uncredited_note_hint()}</FieldDescription>
      </Field>
      <CodeInput label={m.your_code()} value={code} onChange={setCode} />
    </FormDialog>
  )
}
