import { ArrowRight01Icon, MoneyExchange02Icon } from '@hugeicons/core-free-icons'
import { type ReactNode, useId, useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardFooter, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { CodeInput } from '../../components/CodeInput'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { ApiError, api, type RateHold } from '../../data'
import { minorUnits } from '../../data/projectMath'
import { formatDateTime, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { can } from '../../permissions'
import { useStaff } from '../../session'

// Held exchange rates (billing-backend.md, decision 13, wireframe approved on 2026-12-19). Confirming or rejecting lets
// client money convert again, so both need an Owner and the authenticator code.

/** The provider's terms ask for this link wherever its rates are shown. */
const RATE_PROVIDER = 'https://www.exchangerate-api.com'
const sources: Record<string, string> = { 'exchangerate-api': 'ExchangeRate-API' }
const DECIDED_SHOWN = 5
/** A USD 100.00 bill, in cents, for the example in the confirm dialog. */
const EXAMPLE_BILL = 10_000

const formatPerUsd = (micros: number) =>
  new Intl.NumberFormat(getLocale(), { minimumFractionDigits: 6, maximumFractionDigits: 6 }).format(micros / 1_000_000)

const formatChange = (bp: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 2, signDisplay: 'exceptZero' }).format(bp / 10_000)

const currencyName = (code: string) => new Intl.DisplayNames(getLocale(), { type: 'currency' }).of(code) ?? code

/** What the example USD bill costs in `currency` at `micros` units per dollar, in minor units. */
const exampleCost = (currency: string, micros: number) => Math.round((EXAMPLE_BILL / 100) * (micros / 1_000_000) * minorUnits(currency))

type Decision = { hold: RateHold; confirm: boolean }

export function RateHolds({ holds, reload }: { holds: RateHold[]; reload: () => void }) {
  const staff = useStaff()
  const decides = can(staff.role, 'adjust_balance')
  const [decision, setDecision] = useState<Decision>()
  const [all, setAll] = useState(false)
  const pending = holds.filter((hold) => hold.status === 'pending')
  const decided = holds.filter((hold) => hold.status !== 'pending')
  if (holds.length === 0) return null

  return (
    <section className="flex flex-col gap-3">
      {pending.length > 0 && (
        <>
          <div className="flex flex-col gap-1">
            <h2 className="font-semibold text-base">
              {m.rate_holds_title()}
            </h2>
            <p className="text-muted-foreground text-sm">{m.rate_holds_hint()}</p>
            {!decides && <p className="text-muted-foreground text-sm">{m.rate_holds_owner_only()}</p>}
          </div>
          <ul className="grid gap-4 xl:grid-cols-2">
            {pending.map((hold) => (
              <li key={hold.pid}>
                <Pending hold={hold} decides={decides} onDecide={(confirm) => setDecision({ hold, confirm })} />
              </li>
            ))}
          </ul>
        </>
      )}
      {decided.length > 0 && (
        <div className="flex flex-col gap-3">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-semibold text-sm">{m.rate_holds_decided()}</h2>
            {!all && decided.length > DECIDED_SHOWN && (
              <Button variant="ghost" size="sm" onClick={() => setAll(true)}>
                {m.rate_holds_show_all()}
              </Button>
            )}
          </div>
          <Card>
            <ul className="divide-y">
              {(all ? decided : decided.slice(0, DECIDED_SHOWN)).map((hold) => (
                <li key={hold.pid} className="flex flex-col gap-1 p-4 text-sm sm:flex-row sm:items-center sm:justify-between">
                  <span className="tabular-nums">
                    <bdi dir="ltr" className="font-medium">
                      {hold.currency}
                    </bdi>{' '}
                    {hold.previousRateMicros !== undefined && (
                      <>
                        <bdi>{formatPerUsd(hold.previousRateMicros)}</bdi>{' '}
                        <Icon icon={ArrowRight01Icon} className="inline size-3.5 align-middle text-muted-foreground rtl:rotate-180" />{' '}
                      </>
                    )}
                    <bdi>{formatPerUsd(hold.rateMicros)}</bdi>
                    {hold.changeBp !== undefined && <span className="text-muted-foreground"> · {formatChange(hold.changeBp)}</span>}
                  </span>
                  <span className="flex flex-wrap items-center gap-2 sm:justify-end">
                    <Badge variant={hold.status === 'confirmed' ? 'success' : hold.status === 'rejected' ? 'error' : 'outline'}>
                      {hold.status === 'confirmed' ? m.rate_hold_confirmed() : hold.status === 'rejected' ? m.rate_hold_rejected() : m.rate_hold_superseded()}
                    </Badge>
                    {hold.decidedAt && <span className="text-muted-foreground text-xs">{formatDateTime(hold.decidedAt)}</span>}
                    {hold.reason && (
                      <span dir="auto" className="text-muted-foreground">
                        {hold.reason}
                      </span>
                    )}
                  </span>
                </li>
              ))}
            </ul>
          </Card>
        </div>
      )}
      <p className="text-muted-foreground text-xs">
        <a href={RATE_PROVIDER} target="_blank" rel="noopener noreferrer" className="underline underline-offset-4 hover:text-foreground">
          {m.rate_credit()}
        </a>
      </p>
      {decision && <Decide {...decision} onClose={() => setDecision(undefined)} onDone={reload} />}
    </section>
  )
}

function Pending({ hold, decides, onDecide }: { hold: RateHold; decides: boolean; onDecide: (confirm: boolean) => void }) {
  const title = useId()
  return (
    <Card className="h-full">
      <CardPanel className="flex flex-col gap-4">
        <div className="flex items-start justify-between gap-2">
          <div id={title} className="flex items-center gap-2">
            <Icon icon={MoneyExchange02Icon} className="size-5 text-muted-foreground" />
            <span className="font-semibold">
              <bdi dir="ltr">{hold.currency}</bdi> <span className="font-normal text-muted-foreground">({currencyName(hold.currency)})</span>
            </span>
          </div>
          <Badge variant="warning">{m.rate_hold_waiting()}</Badge>
        </div>
        <Details hold={hold} />
      </CardPanel>
      {decides && (
        <CardFooter className="justify-end gap-2 border-t pt-4">
          <Button variant="destructive-outline" aria-describedby={title} onClick={() => onDecide(false)}>
            {m.rate_hold_reject()}
          </Button>
          <Button aria-describedby={title} onClick={() => onDecide(true)}>
            {m.rate_hold_confirm()}
          </Button>
        </CardFooter>
      )}
    </Card>
  )
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5 sm:flex-row sm:gap-3">
      <dt className="shrink-0 text-muted-foreground text-sm sm:w-28">{label}</dt>
      <dd className="text-sm tabular-nums">{children}</dd>
    </div>
  )
}

function Details({ hold }: { hold: RateHold }) {
  return (
    <dl className="flex flex-col gap-2">
      <Row label={m.rate_hold_stored()}>
        {hold.storedRateMicros !== undefined ? (
          <>
            <bdi>{m.rate_per_usd({ rate: formatPerUsd(hold.storedRateMicros) })}</bdi>
            {hold.storedRatedAt && <span className="text-muted-foreground"> · {m.rate_published({ date: formatDateTime(hold.storedRatedAt) })}</span>}
          </>
        ) : (
          m.rate_hold_first()
        )}
      </Row>
      <Row label={m.rate_hold_new()}>
        <bdi className="font-medium">{m.rate_per_usd({ rate: formatPerUsd(hold.rateMicros) })}</bdi>
        <span className="text-muted-foreground"> · {m.rate_published({ date: formatDateTime(hold.ratedAt) })}</span>
      </Row>
      {hold.changeBp !== undefined && (
        <Row label={m.rate_hold_change()}>
          {hold.previousRateMicros !== undefined && hold.previousRateMicros !== hold.storedRateMicros
            ? m.rate_hold_change_from({ change: formatChange(hold.changeBp), rate: formatPerUsd(hold.previousRateMicros) })
            : formatChange(hold.changeBp)}
        </Row>
      )}
      <Row label={m.rate_hold_source()}>
        <bdi>{sources[hold.source] ?? hold.source}</bdi>
      </Row>
      <Row label={m.rate_hold_held_at()}>{formatDateTime(hold.heldAt)}</Row>
    </dl>
  )
}

function Decide({ hold, confirm, onClose, onDone }: Decision & { onClose: () => void; onDone: () => void }) {
  const [reason, setReason] = useState('')
  const [code, setCode] = useState('')
  const trimmed = reason.trim()
  const money = (micros: number) => formatMoney(exampleCost(hold.currency, micros), hold.currency)
  const bill = formatMoney(EXAMPLE_BILL, 'USD')
  const description = confirm
    ? m.rate_hold_confirm_hint({ rate: formatPerUsd(hold.rateMicros), currency: hold.currency })
    : hold.storedRateMicros !== undefined
      ? m.rate_hold_reject_hint({ rate: formatPerUsd(hold.storedRateMicros) })
      : m.rate_hold_reject_hint_none({ currency: hold.currency })

  return (
    <FormDialog
      title={confirm ? m.rate_hold_confirm() : m.rate_hold_reject()}
      description={description}
      submitLabel={confirm ? m.rate_hold_confirm() : m.rate_hold_reject()}
      done={confirm ? m.rate_hold_confirm_done() : m.rate_hold_reject_done()}
      destructive={!confirm}
      blocked={code.length < 6 || (!confirm && trimmed.length < 3)}
      onClose={onClose}
      onSubmit={async () => {
        try {
          if (confirm) await api.confirmRateHold(hold.pid, code)
          else await api.rejectRateHold(hold.pid, trimmed, code)
        } catch (error) {
          // Someone else decided first: show the outcome behind the dialog as well as the message.
          if (error instanceof ApiError && error.code === 'already_decided') onDone()
          throw error
        }
        onDone()
      }}
    >
      {confirm && (
        <p className="rounded-xl border px-3 py-2 text-sm">
          {hold.storedRateMicros !== undefined
            ? m.rate_hold_example_was({ bill, amount: money(hold.rateMicros), was: money(hold.storedRateMicros) })
            : m.rate_hold_example({ bill, amount: money(hold.rateMicros) })}
        </p>
      )}
      {!confirm && (
        <Field name="reason">
          <FieldLabel>{m.reason()}</FieldLabel>
          <Textarea required dir="auto" maxLength={500} value={reason} onChange={(event) => setReason(event.target.value)} />
          <FieldDescription>{m.rate_hold_reason_hint()}</FieldDescription>
        </Field>
      )}
      <CodeInput label={m.your_code()} value={code} onChange={setCode} />
    </FormDialog>
  )
}
