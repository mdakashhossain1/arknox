import { useId, useRef, useState, type RefObject } from 'react'
import { payThroughGateway } from '../balance/gateway'
import { balanceSource } from '../balance/source'
import { formatMoney, isolate } from '../format'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import { splitPayment, type Part } from '../projects/split'
import { taxOn, totals } from '../projects/totals'
import type { Instalment, Project } from '../projects/types'
import { usePanel } from '../shell/panel'
import { BalanceAmount, InstalmentAmount } from './AmountChoice'
import { PayForm, PayShell } from './PayForm'

export type PayTarget = { instalment?: Instalment }

type Props = {
  target: PayTarget | undefined
  project: Project
  focusAfterSubmit: RefObject<HTMLElement | null>
  onSubmitted: () => void
  /** The project may have changed: a gateway payment is under way or ended, or was refused. */
  onPaid: () => void
  onClose: () => void
}

export function PayDialog({ target, project, focusAfterSubmit, onSubmitted, onPaid, onClose }: Props) {
  const [shown, setShown] = useState(target)
  if (target && target !== shown) setShown(target)

  return (
    <PayShell
      open={!!target}
      focusAfterSubmit={focusAfterSubmit}
      onSubmitted={onSubmitted}
      onClose={onClose}
    >
      {(submitted) =>
        shown && <ProjectPay instalment={shown.instalment} project={project} onSubmitted={submitted} onPaid={onPaid} />
      }
    </PayShell>
  )
}

type PayProps = { instalment?: Instalment; project: Project; onSubmitted: () => void; onPaid: () => void }

function ProjectPay({ instalment, project, onSubmitted, onPaid }: PayProps) {
  const { current, user } = usePanel()
  const { currency } = project
  const [{ dues, payable }] = useState(() => totals(project))
  const full = instalment ? (dues.find((due) => due.pid === instalment.pid)?.open ?? 0) : payable
  const nextDue = dues.find((due) => due.open > 0)?.open
  const [amount, setAmount] = useState<number | undefined>(instalment ? full : (nextDue ?? payable))
  // One request key per amount in this opened dialog, so trying again reopens the same order.
  const request = useRef<{ what: string; key: string } | undefined>(undefined)
  // The same for a reported transfer: sending the same report twice writes one.
  const report = useRef<{ what: string; key: string } | undefined>(undefined)

  // A new key whenever the gateway, amount, currency or instalment changes.
  function keyFor(gateway: string, total: number) {
    const what = `${gateway}:${total}:${currency}:${instalment?.pid ?? ''}`
    if (request.current?.what !== what) request.current = { what, key: crypto.randomUUID() }
    return request.current.key
  }

  function reportKey(what: string) {
    if (report.current?.what !== what) report.current = { what, key: crypto.randomUUID() }
    return report.current.key
  }

  return (
    <PayForm
      title={m.pay_title({ name: isolate(instalment?.title ?? project.name) })}
      dueAmount={full}
      amount={amount}
      terms={project}
      choice={
        instalment ? (
          <InstalmentAmount full={full} currency={currency} onChange={setAmount} />
        ) : (
          <>
            <BalanceAmount amount={amount} max={payable} nextDue={nextDue} currency={currency} onChange={setAmount} />
            {amount !== undefined && <Split parts={splitPayment(dues, amount)} terms={project} />}
          </>
        )
      }
      onSubmitted={onSubmitted}
      transferNote={m.pay_transfer_note()}
      onTransfer={(value, reference, file) =>
        projectsSource.reportTransfer(
          current!.pid,
          project.pid,
          { amount: value, reference, instalment: instalment?.pid, file },
          reportKey(`${value}:${reference}:${file?.name ?? ''}:${file?.size ?? ''}`),
        )
      }
      forProject
      onGateway={(gateway, total, confirming, signal) =>
        payThroughGateway(
          gateway,
          () =>
            projectsSource.openGatewayOrder(
              current!.pid,
              project.pid,
              { gateway, amount: total, currency, instalment: instalment?.pid },
              keyFor(gateway, total),
            ),
          (pid) => balanceSource.gatewayOrder(current!.pid, pid),
          m.panel_title(),
          { confirming, signal, prefill: { name: user.name, email: user.email, ...(user.phone && { contact: user.phone }) } },
        )
      }
      onGatewayDone={onPaid}
    />
  )
}

function Split({ parts, terms }: { parts: Part[]; terms: Pick<Project, 'currency' | 'taxBasisPoints'> }) {
  const id = useId()

  function label({ instalmentPid, title, settles }: Part) {
    if (!instalmentPid) return m.pay_split_balance()
    const named = { title: isolate(title) }
    return settles ? m.pay_split_full(named) : m.pay_split_part(named)
  }

  return (
    <div className="flex flex-col gap-1.5">
      <p id={id} className="text-sm font-semibold">
        {m.pay_split_title()}
      </p>
      <ul aria-labelledby={id} className="flex flex-col gap-1 rounded-lg border bg-muted/30 px-3.5 py-2.5 text-sm tabular-nums">
        {parts.map((part) => (
          <li key={part.instalmentPid ?? 'balance'} className="flex justify-between gap-4">
            <span className="min-w-0 wrap-anywhere">{label(part)}</span>
            <bdi className="shrink-0">
              {formatMoney(
                part.instalmentPid ? part.amount : part.amount + taxOn(part.amount, terms.taxBasisPoints),
                terms.currency,
              )}
            </bdi>
          </li>
        ))}
      </ul>
      <p className="text-sm text-muted-foreground">{m.pay_one_charge()}</p>
    </div>
  )
}
