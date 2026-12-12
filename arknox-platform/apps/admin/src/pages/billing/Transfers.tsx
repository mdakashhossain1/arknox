import { CheckmarkCircle02Icon, Image01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardFooter, CardPanel } from '@/components/ui/card'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { MethodName } from '../../components/MethodName'
import { EmptyState } from '../../components/states'
import { api, type Transfer } from '../../data'
import { formatDateTime, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'

type Decision = { transfer: Transfer; decision: 'approved' | 'rejected' }

export function Transfers({ transfers, reload }: { transfers: Transfer[]; reload: () => void }) {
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
                    <div className="flex h-32 shrink-0 flex-col items-center justify-center gap-2 rounded-lg border border-dashed bg-muted/40 p-3 text-center text-muted-foreground text-xs sm:w-32">
                      <Icon icon={Image01Icon} className="size-6" />
                      {m.transfer_screenshot()}
                    </div>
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
                    <Badge variant={transfer.status === 'approved' ? 'success' : 'error'}>
                      {transfer.status === 'approved' ? m.transfer_approved() : m.transfer_rejected()}
                    </Badge>
                    <span className="text-muted-foreground text-xs">
                      {transfer.decidedBy} · {transfer.decidedAt && formatDateTime(transfer.decidedAt)}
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

function Summary({ transfer }: { transfer: Transfer }) {
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-1">
      <bdi className="self-start font-semibold text-xl tabular-nums">{formatMoney(transfer.amount + transfer.tax, transfer.currency)}</bdi>
      <span className="text-sm">
        <Link to={`/projects/${transfer.projectPid}`} className="font-medium hover:underline">
          {transfer.project}
        </Link>
        <span className="text-muted-foreground"> · {transfer.instalment}</span>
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
  const [reason, setReason] = useState('')
  const rejecting = decision === 'rejected'
  const amount = formatMoney(transfer.amount + transfer.tax, transfer.currency)

  return (
    <FormDialog
      title={rejecting ? m.transfer_reject() : m.transfer_approve()}
      description={
        rejecting
          ? m.transfer_reject_hint({ client: transfer.client })
          : m.transfer_approve_hint({ amount, project: transfer.project })
      }
      submitLabel={rejecting ? m.transfer_reject() : m.transfer_approve()}
      done={rejecting ? m.transfer_rejected() : m.transfer_approved()}
      destructive={rejecting}
      blocked={rejecting && !reason.trim()}
      onClose={onClose}
      onSubmit={async () => {
        await api.decideTransfer(transfer.pid, decision, reason.trim() || undefined)
        onDone()
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border px-3 py-2 text-sm">
        <MethodName method="bank_transfer" />
        <bdi className="font-semibold tabular-nums">{amount}</bdi>
      </div>
      {rejecting && (
        <Field name="reason">
          <FieldLabel>{m.reason()}</FieldLabel>
          <Textarea required dir="auto" value={reason} onChange={(event) => setReason(event.target.value)} />
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
        </Field>
      )}
    </FormDialog>
  )
}
