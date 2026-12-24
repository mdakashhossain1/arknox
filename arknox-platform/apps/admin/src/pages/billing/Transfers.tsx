import { CheckmarkCircle02Icon, Image01Icon, InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardFooter, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { CodeInput } from '../../components/CodeInput'
import { FormDialog } from '../../components/FormDialog'
import { MoneyField } from '../../components/MoneyField'
import { Icon } from '../../components/Icon'
import { MethodName } from '../../components/MethodName'
import { EmptyState } from '../../components/states'
import { errorMessage } from '../../errorMessage'
import { formatDateTime, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { reasonToSend } from '../../reason'
import { useStaff } from '../../session'

export type TransferItem = {
  pid: string
  total: number
  currency: string
  title: string
  href: string
  detail: string
  client: string
  reference: string
  submittedAt: string
  status: 'pending' | 'approved' | 'rejected'
  reason?: string
  decidedBy?: string
  decidedAt?: string
  received?: number
  duplicate?: boolean
  /** Approving credits only the client's balance, so it always asks for the authenticator code. */
  codeAlways?: boolean
  /** Opens the screenshot or PDF the client sent; missing when none was sent. */
  openFile?: () => Promise<string>
  approveHint?: (amount: string) => string
  decide: (decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string) => Promise<void>
}

type Decision = { transfer: TransferItem; decision: 'approved' | 'rejected' }

export function Transfers({ transfers, reload }: { transfers: TransferItem[]; reload: () => void }) {
  const [decision, setDecision] = useState<Decision>()
  const pending = transfers.filter((item) => item.status === 'pending')
  const decided = transfers.filter((item) => item.status !== 'pending')

  return (
    <div className="flex flex-col gap-8">
      <section className="flex flex-col gap-3">
        <p className="text-muted-foreground text-sm">{m.transfers_hint()}</p>
        {pending.length === 0 ? (
          <Card>
            <EmptyState icon={CheckmarkCircle02Icon} title={m.transfers_empty()} description={m.transfers_empty_hint()} />
          </Card>
        ) : (
          <ul className="grid gap-4 xl:grid-cols-2">
            {pending.map((transfer) => (
              <li key={transfer.pid}>
                <Card className="h-full">
                  <CardPanel className="flex flex-col gap-4 sm:flex-row">
                    <Proof transfer={transfer} />
                    <Summary transfer={transfer} />
                  </CardPanel>
                  <CardFooter className="justify-end gap-2 border-t pt-4">
                    <Button variant="destructive-outline" onClick={() => setDecision({ transfer, decision: 'rejected' })}>
                      {m.transfer_reject()}
                    </Button>
                    <Button onClick={() => setDecision({ transfer, decision: 'approved' })}>{m.transfer_approve()}</Button>
                  </CardFooter>
                </Card>
              </li>
            ))}
          </ul>
        )}
      </section>
      {decided.length > 0 && (
        <section className="flex flex-col gap-3">
          <h2 className="font-semibold text-base">{m.transfers_decided()}</h2>
          <Card>
            <ul className="divide-y">
              {decided.map((transfer) => (
                <li key={transfer.pid} className="flex flex-col gap-2 p-4 sm:flex-row sm:items-start sm:justify-between">
                  <Summary transfer={transfer} />
                  <div className="flex flex-col gap-1 sm:max-w-xs sm:items-end sm:text-end">
                    <Badge variant={transfer.status === 'approved' ? 'success' : 'error'} className="self-start sm:self-end">
                      {transfer.status === 'approved' ? m.transfer_approved() : m.transfer_rejected()}
                    </Badge>
                    <span className="text-muted-foreground text-xs">
                      <bdi>{transfer.decidedBy}</bdi> · {transfer.decidedAt && formatDateTime(transfer.decidedAt)}
                    </span>
                    {transfer.reason && (
                      <span dir="auto" className="text-sm">
                        {transfer.reason}
                      </span>
                    )}
                  </div>
                </li>
              ))}
            </ul>
          </Card>
        </section>
      )}
      {decision && <Decide {...decision} onClose={() => setDecision(undefined)} onDone={reload} />}
    </div>
  )
}

/** The client's screenshot or PDF, opened in a new tab on request; a placeholder when none was sent. */
function Proof({ transfer }: { transfer: TransferItem }) {
  const [failed, setFailed] = useState<string>()
  const box =
    'flex h-32 shrink-0 flex-col items-center justify-center gap-2 rounded-lg border border-dashed bg-muted/40 p-3 text-center text-muted-foreground text-xs sm:w-32'
  if (!transfer.openFile) {
    return (
      <div className={box}>
        <Icon icon={Image01Icon} className="size-6" />
        {m.transfer_no_screenshot()}
      </div>
    )
  }
  const open = transfer.openFile
  return (
    <div className={box}>
      <Icon icon={Image01Icon} className="size-6" />
      <Button
        size="sm"
        variant="outline"
        onClick={async () => {
          // Opened before the download, so the browser does not block it as a pop-up.
          const tab = window.open('', '_blank')
          if (tab) tab.opener = null
          try {
            const url = await open()
            setFailed(undefined)
            if (tab) tab.location.href = url
            else window.location.assign(url)
          } catch (error) {
            tab?.close()
            setFailed(errorMessage(error))
          }
        }}
      >
        {m.transfer_view_screenshot()}
      </Button>
      {failed && <span className="text-destructive-foreground">{failed}</span>}
    </div>
  )
}

function Summary({ transfer }: { transfer: TransferItem }) {
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-1">
      <bdi className="self-start font-semibold text-xl tabular-nums">{formatMoney(transfer.total, transfer.currency)}</bdi>
      {transfer.received !== undefined && (
        <span className="font-medium text-sm tabular-nums">{m.transfer_received_value({ amount: formatMoney(transfer.received, transfer.currency) })}</span>
      )}
      {transfer.duplicate && (
        <Badge variant="error" className="self-start">
          {m.transfer_reference_used()}
        </Badge>
      )}
      <span className="text-sm">
        <Link to={transfer.href} className="font-medium hover:underline">
          <bdi>{transfer.title}</bdi>
        </Link>
        <span className="text-muted-foreground"> · {transfer.detail}</span>
      </span>
      <span className="text-muted-foreground text-sm">{transfer.client}</span>
      <span className="text-sm">
        <MethodName method="bank_transfer" />
      </span>
      <span className="text-muted-foreground text-xs">
        {m.payment_reference()} <bdi dir="ltr">{transfer.reference}</bdi> · {formatDateTime(transfer.submittedAt)}
      </span>
    </div>
  )
}

function Decide({ transfer, decision, onClose, onDone }: Decision & { onClose: () => void; onDone: () => void }) {
  const { role } = useStaff()
  const [reason, setReason] = useState('')
  const [entered, setEntered] = useState<number | null>(null)
  const [code, setCode] = useState('')
  const rejecting = decision === 'rejected'
  const above = !rejecting && !!entered && entered > transfer.total
  const forbidden = above && role !== 'owner'
  const needsCode = !rejecting && (above || !!transfer.codeAlways)
  const money = (value: number) => formatMoney(value, transfer.currency)
  const hint = () => {
    if (!entered) return m.transfer_received_hint()
    return transfer.approveHint?.(money(entered)) ?? m.transfer_approve_hint({ amount: money(entered), project: transfer.title })
  }

  return (
    <FormDialog
      title={rejecting ? m.transfer_reject() : m.transfer_approve()}
      description={rejecting ? m.transfer_reject_hint({ client: transfer.client }) : hint()}
      submitLabel={rejecting ? m.transfer_reject() : m.transfer_approve()}
      done={rejecting ? m.transfer_rejected() : m.transfer_approved()}
      destructive={rejecting}
      blocked={rejecting ? reason.trim().length < 3 : !entered || forbidden || (needsCode && code.length < 6)}
      onClose={onClose}
      onSubmit={async () => {
        await transfer.decide(decision, reasonToSend(reason) || undefined, rejecting ? undefined : entered!, needsCode ? code : undefined)
        onDone()
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border px-3 py-2 text-sm">
        <span className="text-muted-foreground">{m.amount_claimed()}</span>
        <bdi className="font-semibold tabular-nums">{money(transfer.total)}</bdi>
      </div>
      {!rejecting && transfer.duplicate && (
        <Alert variant="error">
          <Icon icon={InformationCircleIcon} />
          <AlertTitle>{m.transfer_reference_used()}</AlertTitle>
          <AlertDescription>{m.transfer_reference_used_hint()}</AlertDescription>
        </Alert>
      )}
      {!rejecting && (
        <MoneyField
          name="received"
          label={m.hosting_amount_received()}
          currency={transfer.currency}
          value={entered}
          onValueChange={setEntered}
          error={forbidden ? m.error_owner_only() : undefined}
        />
      )}
      {needsCode && !above && <p className="text-muted-foreground text-sm">{m.transfer_code_hint()}</p>}
      {needsCode && !forbidden && <CodeInput label={m.your_code()} value={code} onChange={setCode} />}
      {rejecting && (
        <Field name="reason">
          <FieldLabel>{m.reason()}</FieldLabel>
          <Textarea required dir="auto" maxLength={500} value={reason} onChange={(event) => setReason(event.target.value)} />
          <FieldDescription>{m.transfer_reason_hint()}</FieldDescription>
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
        </Field>
      )}
    </FormDialog>
  )
}
