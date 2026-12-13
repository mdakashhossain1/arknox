import { useId, useState, type RefObject } from 'react'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/sample'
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
  onClose: () => void
}

export function PayDialog({ target, project, focusAfterSubmit, onSubmitted, onClose }: Props) {
  const [shown, setShown] = useState(target)
  if (target && target !== shown) setShown(target)

  return (
    <PayShell
      open={!!target}
      focusAfterSubmit={focusAfterSubmit}
      onSubmitted={onSubmitted}
      onClose={onClose}
    >
      {(submitted) => shown && <ProjectPay instalment={shown.instalment} project={project} onSubmitted={submitted} />}
    </PayShell>
  )
}

type PayProps = { instalment?: Instalment; project: Project; onSubmitted: () => void }

function ProjectPay({ instalment, project, onSubmitted }: PayProps) {
  const { current } = usePanel()
  const { currency } = project
  const [{ dues, payable }] = useState(() => totals(project))
  const full = instalment ? (dues.find((due) => due.pid === instalment.pid)?.open ?? 0) : payable
  const nextDue = dues.find((due) => due.open > 0)?.open
  const [amount, setAmount] = useState<number | undefined>(instalment ? full : (nextDue ?? payable))

  return (
    <PayForm
      title={m.pay_title({ name: instalment?.title ?? project.name })}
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
      onTransfer={(value, reference) =>
        projectsSource.submitTransfer(current!.pid, project.pid, {
          amount: value,
          reference,
          instalmentPid: instalment?.pid,
        })
      }
      onSubmitted={onSubmitted}
    />
  )
}

function Split({ parts, terms }: { parts: Part[]; terms: Pick<Project, 'currency' | 'taxBasisPoints'> }) {
  const id = useId()

  function label({ instalmentPid, title, settles }: Part) {
    if (!instalmentPid) return m.pay_split_balance()
    return settles ? m.pay_split_full({ title }) : m.pay_split_part({ title })
  }

  return (
    <div className="flex flex-col gap-1.5">
      <p id={id} className="text-sm font-semibold">
        {m.pay_split_title()}
      </p>
      <ul aria-labelledby={id} className="flex flex-col gap-1 rounded-lg bg-stage px-3 py-2 text-sm tabular-nums">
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
