import { useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Label } from '@/components/ui/label'
import { CodeInput } from '../../components/CodeInput'
import { CurrencyField } from '../../components/CurrencyField'
import { DateField } from '../../components/DateField'
import { Column, FormDialog } from '../../components/FormDialog'
import { MethodName } from '../../components/MethodName'
import { MoneyField } from '../../components/MoneyField'
import { SelectField } from '../../components/SelectField'
import { TextField } from '../../components/TextField'
import { supportedCurrencies } from '../../data/rates'
import { api, recordableMethods, referencedMethods, type Payment, type PaymentMethod, type Project } from '../../data'
import { ledger, minorUnits, paymentNumber, taxOf, type InstalmentLine } from '../../data/projectMath'
import { errorMessage } from '../../errorMessage'
import { billTitle, formatDueDate, formatExchange, formatMoney, formatRate, projectName } from '../../format'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'

export type PaymentTask =
  | { kind: 'record'; line?: InstalmentLine }
  | { kind: 'instalment'; line?: InstalmentLine }
  | { kind: 'split'; line: InstalmentLine }
  | { kind: 'remove'; line: InstalmentLine }
  | { kind: 'receipt'; payment: Payment }

type Props = { project: Project; onClose: () => void; onDone: () => void }

export function PaymentDialog({ task, ...props }: Props & { task: PaymentTask }) {
  if (task.kind === 'record') return <RecordPayment line={task.line} {...props} />
  if (task.kind === 'instalment') return <EditInstalment line={task.line} {...props} />
  if (task.kind === 'split') return <SplitInstalment line={task.line} {...props} />
  if (task.kind === 'remove') return <RemoveInstalment line={task.line} {...props} />
  return <Receipt payment={task.payment} {...props} />
}

function Lines({ rows }: { rows: [label: string, value: ReactNode][] }) {
  return (
    <dl className="divide-y rounded-xl border text-sm">
      {rows.map(([label, value]) => (
        <div key={label} className="flex items-center justify-between gap-4 px-3 py-2">
          <dt className="text-muted-foreground">{label}</dt>
          <dd className="font-medium tabular-nums">
            <bdi>{value}</bdi>
          </dd>
        </div>
      ))}
    </dl>
  )
}

function RecordPayment({ project, line, onClose, onDone }: Props & { line?: InstalmentLine }) {
  const books = ledger(project)
  const open = books.lines.filter((item) => item.remaining > 0)
  const start = open.find((item) => item.pid === line?.pid) ?? open[0]
  const [target, setTarget] = useState(start?.pid ?? 'unscheduled')
  const [amount, setAmount] = useState<number | null>(start?.remaining ?? books.unscheduled)
  const [date, setDate] = useState<string | undefined>(project.billingDay)
  const [method, setMethod] = useState<PaymentMethod>('bank_transfer')
  const [reference, setReference] = useState('')
  const [foreign, setForeign] = useState(false)
  const [chargedCurrency, setChargedCurrency] = useState(project.currency === 'USD' ? 'EUR' : 'USD')
  const [charged, setCharged] = useState<number | null>(null)
  const [code, setCode] = useState('')
  const [key] = useState(() => crypto.randomUUID())
  const [otherCurrencies] = useState(() => supportedCurrencies.filter((code) => code !== project.currency))
  const chosen = open.find((item) => item.pid === target)
  const money = (value: number) => formatMoney(value, project.currency)
  const tax = taxOf(amount ?? 0, project.taxRate)
  // Without a chosen instalment the server fills the oldest unpaid ones first, then the part not scheduled yet.
  const unchosen = open.reduce((left, item) => left + item.remaining, books.unscheduled)
  const owed = chosen ? chosen.remaining : unchosen
  const extra = (amount ?? 0) + tax - owed - taxOf(owed, project.taxRate)
  // Money beyond what is owed goes to the client's balance, which needs the staff member's code.
  const credits = (amount ?? 0) > owed
  const needsReference = referencedMethods.includes(method)

  return (
    <FormDialog
      wide
      title={m.payment_record()}
      description={m.payment_record_hint()}
      submitLabel={m.payment_record()}
      done={m.payment_recorded()}
      blocked={!amount || !date || (foreign && !charged) || (needsReference && !reference.trim()) || (credits && code.length < 6)}
      onClose={onClose}
      onSubmit={async () => {
        await api.recordPayment(
          project.pid,
          {
            amount: amount!,
            date: date!,
            method,
            reference: reference.trim() || undefined,
            instalmentPid: chosen?.pid,
            title: m.payment_unscheduled(),
            charged: foreign ? { amount: charged!, currency: chargedCurrency } : undefined,
            code: credits ? code : undefined,
          },
          key,
        )
        onDone()
      }}
    >
      <Column>
        <SelectField
          name="instalment"
          label={m.payment_for()}
          value={target}
          onValueChange={(value) => {
            setTarget(value)
            const next = open.find((item) => item.pid === value)
            setAmount(next ? next.remaining : unchosen)
          }}
          items={[
            ...open.map((item) => ({ value: item.pid, label: `${billTitle(item.title, item.period)} · ${money(item.remaining)}` })),
            open.length > 0
              ? { value: 'unscheduled', label: `${m.payment_oldest_first()} · ${money(unchosen)}` }
              : { value: 'unscheduled', label: `${m.payment_unscheduled()} · ${money(books.unscheduled)}` },
          ]}
        />
        <MoneyField
          name="amount"
          label={m.amount_before_tax()}
          currency={project.currency}
          value={amount}
          onValueChange={setAmount}
          hint={extra > 0 ? m.balance_extra_hint({ amount: money(extra) }) : m.payment_part_hint()}
        />
        <Lines
          rows={[
            [m.tax_at({ rate: formatRate(project.taxRate) }), money(tax)],
            [m.payment_total_received(), money((amount ?? 0) + tax)],
          ]}
        />
      </Column>
      <Column>
        <Label className="flex items-center gap-2">
          <Checkbox checked={foreign} onCheckedChange={setForeign} />
          {m.payment_other_currency()}
        </Label>
        {foreign && (
          <div className="flex flex-col gap-2">
            <div className="grid gap-4 sm:grid-cols-2">
              <CurrencyField name="charged_currency" label={m.payment_charged_currency()} value={chargedCurrency} onValueChange={setChargedCurrency} codes={otherCurrencies} />
              <MoneyField name="charged" label={m.payment_charged()} currency={chargedCurrency} value={charged} onValueChange={setCharged} />
            </div>
            {!!charged && !!amount && (
              <p className="text-muted-foreground text-xs" aria-live="polite">
                {formatExchange((amount + tax) / minorUnits(project.currency) / (charged / minorUnits(chargedCurrency)), chargedCurrency, project.currency)}
              </p>
            )}
          </div>
        )}
        <div className="grid gap-4 sm:grid-cols-2">
          <DateField label={m.column_date()} required value={date} onValueChange={setDate} max={project.billingDay} />
          <SelectField
            name="method"
            label={m.payment_method()}
            value={method}
            onValueChange={setMethod}
            items={recordableMethods.map((value) => ({ value, label: <MethodName method={value} /> }))}
          />
        </div>
        <TextField
          name="reference"
          label={m.payment_reference()}
          autoComplete="off"
          dir="ltr"
          required={needsReference}
          hint={m.payment_reference_hint()}
          value={reference}
          onValueChange={setReference}
        />
        {credits && (
          <div className="flex flex-col gap-2">
            <p className="text-muted-foreground text-sm">{m.payment_code_hint({ amount: money(Math.max(0, extra)) })}</p>
            <CodeInput label={m.your_code()} value={code} onChange={setCode} />
          </div>
        )}
      </Column>
    </FormDialog>
  )
}

function EditInstalment({ project, line, onClose, onDone }: Props & { line?: InstalmentLine }) {
  const { unscheduled } = ledger(project)
  const [title, setTitle] = useState(line?.title ?? '')
  const [amount, setAmount] = useState<number | null>(line?.amount ?? unscheduled)
  const [due, setDue] = useState(line?.due)
  const [key] = useState(() => crypto.randomUUID())
  const max = unscheduled + (line?.amount ?? 0)
  const error = !amount ? undefined : amount > max ? m.error_over_unscheduled() : amount < (line?.paid ?? 0) ? m.error_below_paid() : undefined

  return (
    <FormDialog
      title={line ? m.instalment_edit() : m.instalment_add()}
      submitLabel={line ? m.save() : m.instalment_add()}
      done={m.saved()}
      blocked={!amount || !!error}
      onClose={onClose}
      onSubmit={async () => {
        await api.saveInstalment(project.pid, { pid: line?.pid, title: title.trim(), amount: amount!, due }, key)
        onDone()
      }}
    >
      <TextField name="title" label={m.instalment_title()} required pattern=".*\S.*" autoComplete="off" value={title} onValueChange={setTitle} />
      <MoneyField
        name="amount"
        label={m.amount_before_tax()}
        currency={project.currency}
        value={amount}
        onValueChange={setAmount}
        error={error}
        hint={m.instalment_limit({ amount: formatMoney(max, project.currency) })}
      />
      <DateField label={m.column_due()} value={due} onValueChange={setDue} />
    </FormDialog>
  )
}

function SplitInstalment({ project, line, onClose, onDone }: Props & { line: InstalmentLine }) {
  const [title, setTitle] = useState<string>(m.instalment_split_title({ title: line.title }))
  const [amount, setAmount] = useState<number | null>(Math.floor(line.remaining / 2))
  const [due, setDue] = useState<string>()
  const [key] = useState(() => crypto.randomUUID())
  const money = (value: number) => formatMoney(value, project.currency)
  const left = line.amount - (amount ?? 0)
  const error = !amount ? undefined : left <= 0 || left < line.paid ? m.error_split_too_large() : undefined

  return (
    <FormDialog
      title={m.instalment_split()}
      description={m.instalment_split_hint({ title: billTitle(line.title, line.period), amount: money(line.amount) })}
      submitLabel={m.instalment_split()}
      done={m.saved()}
      blocked={!amount || !!error}
      onClose={onClose}
      onSubmit={async () => {
        await api.splitInstalment(project.pid, line.pid, { title: title.trim(), amount: amount!, due }, key)
        onDone()
      }}
    >
      <MoneyField name="amount" label={m.instalment_new_amount()} currency={project.currency} value={amount} onValueChange={setAmount} error={error} />
      <TextField name="title" label={m.instalment_new_title()} required pattern=".*\S.*" autoComplete="off" value={title} onValueChange={setTitle} />
      <DateField label={m.column_due()} value={due} onValueChange={setDue} />
      <Lines
        rows={[
          [billTitle(line.title, line.period), money(Math.max(0, left))],
          [title, money(amount ?? 0)],
        ]}
      />
    </FormDialog>
  )
}

function RemoveInstalment({ project, line, onClose, onDone }: Props & { line: InstalmentLine }) {
  return (
    <FormDialog
      title={m.instalment_remove()}
      description={m.instalment_remove_hint({ title: billTitle(line.title, line.period), amount: formatMoney(line.amount, project.currency) })}
      submitLabel={m.instalment_remove()}
      done={m.saved()}
      destructive
      onClose={onClose}
      onSubmit={async () => {
        await api.removeInstalment(project.pid, line.pid)
        onDone()
      }}
    />
  )
}

function Receipt({ project, payment, onClose }: Props & { payment: Payment }) {
  const money = (value: number) => formatMoney(value, project.currency)
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState<string>()

  // The receipt in the staff member's language, saved under its number.
  async function download(number: string) {
    setBusy(true)
    setFailed(undefined)
    try {
      const url = await api.receiptPdf(project.pid, payment.pid, getLocale())
      const link = document.createElement('a')
      link.href = url
      link.download = `${number}.pdf`
      link.click()
      setTimeout(() => URL.revokeObjectURL(url), 1000)
    } catch (error) {
      setFailed(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-md">
        <DialogHeader>
          <DialogTitle>
            {m.payment_receipt()} <bdi dir="ltr">{payment.receipt ?? payment.number}</bdi>
          </DialogTitle>
          <DialogDescription>
            {project.client.name} · {projectName(project)}
          </DialogDescription>
        </DialogHeader>
        <DialogPanel className="flex flex-col gap-4">
          <Lines
            rows={[
              [m.column_date(), formatDueDate(payment.date)],
              [m.payment_method(), <MethodName key="method" method={payment.method} />],
              ...(payment.reference ? ([[m.payment_reference(), payment.reference]] as [string, string][]) : []),
              ...(payment.reverses ? ([[m.column_receipt(), m.payment_reversal_of({ number: paymentNumber(project, payment.reverses) })]] as [string, string][]) : []),
              ...(payment.reversedBy ? ([[m.column_receipt(), m.payment_reversed_by({ number: paymentNumber(project, payment.reversedBy) })]] as [string, string][]) : []),
              ...(payment.reason ? ([[m.reason(), payment.reason]] as [string, string][]) : []),
              [m.amount_before_tax(), money(payment.amount)],
              [m.tax_at({ rate: formatRate(payment.taxRate) }), money(payment.tax)],
              ...(payment.extra ? ([[m.balance_title(), formatMoney(payment.extra.amount, payment.extra.currency)]] as [string, string][]) : []),
              [m.payment_total_received(), money(payment.amount + payment.tax + (payment.extra?.currency === project.currency ? payment.extra.amount : 0))],
              ...(payment.charged
                ? ([
                    [m.payment_charged(), formatMoney(payment.charged.amount, payment.charged.currency)],
                    [m.payment_rate(), formatExchange(payment.charged.rate, payment.charged.currency, project.currency)],
                  ] as [string, string][])
                : []),
            ]}
          />
          {payment.by && <p className="text-muted-foreground text-xs">{m.payment_recorded_by({ name: payment.by })}</p>}
        </DialogPanel>
        <DialogFooter>
          {failed && <p className="me-auto self-center text-destructive-foreground text-sm">{failed}</p>}
          <DialogClose render={<Button variant="outline" />}>{m.close()}</DialogClose>
          {payment.receipt && (
            <Button loading={busy} onClick={() => void download(payment.receipt!)}>
              {m.receipt_download()}
            </Button>
          )}
        </DialogFooter>
      </DialogPopup>
    </Dialog>
  )
}
