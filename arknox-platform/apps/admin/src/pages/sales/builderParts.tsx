import { Add01Icon, ArrowDown01Icon, ArrowUp01Icon, Copy01Icon, Delete02Icon, MoreHorizontalIcon } from '@hugeicons/core-free-icons'
import { useId, useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Card, CardAction, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from '@/components/ui/collapsible'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Menu, MenuItem, MenuPopup, MenuSeparator, MenuTrigger } from '@/components/ui/menu'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { DateField } from '../../components/DateField'
import { Icon } from '../../components/Icon'
import { MoneyField } from '../../components/MoneyField'
import { RichTextEditor } from '../../components/RichTextEditor'
import { SelectField } from '../../components/SelectField'
import { TextField } from '../../components/TextField'
import { dueKinds, quoteUnits, type QuoteLine, type QuoteSection, type QuoteStage } from '../../data'
import {
  lineAmount,
  maxDetailsLines,
  maxDetailsText,
  maxQuantity,
  stageAmounts,
  type DetailsProblem,
  type NumberProblem,
  type QuoteProblems,
} from '../../data/salesMath'
import { formatMoney, formatNumber, formatRate } from '../../format'
import { dueKindLabel, unitLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { Money } from './shared'

const newPid = () => crypto.randomUUID()

export const blankLine = (): QuoteLine => ({ pid: newPid(), name: '', sac: '', quantity: 1, unit: 'fixed', rate: 0, details: '' })

const replace = <T extends { pid: string }>(list: T[], pid: string, changes: Partial<T>) =>
  list.map((item) => (item.pid === pid ? { ...item, ...changes } : item))

function move<T>(list: T[], index: number, step: -1 | 1) {
  const next = [...list]
  next.splice(index + step, 0, ...next.splice(index, 1))
  return next
}

export function BuilderCard({ title, action, children }: { title: string; action?: ReactNode; children: ReactNode }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base" render={<h2 />}>
          {title}
        </CardTitle>
        {action && <CardAction>{action}</CardAction>}
      </CardHeader>
      <CardPanel className="flex flex-col gap-4">{children}</CardPanel>
    </Card>
  )
}

function AddButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <Button variant="outline" size="sm" onClick={onClick}>
      <Icon icon={Add01Icon} />
      {label}
    </Button>
  )
}

type ListProps<T> = { list: T[]; index: number; onChange: (list: T[]) => void; name: string; duplicate?: boolean; keep?: number }

function ListMenu<T extends { pid: string }>({ list, index, onChange, name, duplicate, keep = 0 }: ListProps<T>) {
  return (
    <Menu>
      <MenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label={m.row_actions({ name })} />}>
        <Icon icon={MoreHorizontalIcon} />
      </MenuTrigger>
      <MenuPopup align="end" className="min-w-44">
        <MenuItem disabled={index === 0} onClick={() => onChange(move(list, index, -1))}>
          <Icon icon={ArrowUp01Icon} />
          {m.move_up()}
        </MenuItem>
        <MenuItem disabled={index === list.length - 1} onClick={() => onChange(move(list, index, 1))}>
          <Icon icon={ArrowDown01Icon} />
          {m.move_down()}
        </MenuItem>
        {duplicate && (
          <MenuItem onClick={() => onChange(list.toSpliced(index + 1, 0, { ...list[index]!, pid: newPid() }))}>
            <Icon icon={Copy01Icon} />
            {m.quote_duplicate()}
          </MenuItem>
        )}
        <MenuSeparator />
        <MenuItem variant="destructive" disabled={list.length <= keep} onClick={() => onChange(list.toSpliced(index, 1))}>
          <Icon icon={Delete02Icon} />
          {m.remove()}
        </MenuItem>
      </MenuPopup>
    </Menu>
  )
}

const numberText = (problem: NumberProblem, limit: string) =>
  ({ zero: m.number_above_zero, decimals: m.number_two_decimals, large: () => m.number_at_most({ limit }) })[problem]()

const detailsText = ({ kind, count }: DetailsProblem) =>
  kind === 'text'
    ? m.quote_details_long({ limit: formatNumber(maxDetailsText), count: formatNumber(count) })
    : m.quote_details_lines({ limit: formatNumber(maxDetailsLines), count: formatNumber(count) })

/** Folded away until asked for, but never while something in it must be corrected. */
function LineDetails({ name, value, problem, onValueChange }: { name: string; value: string; problem?: DetailsProblem; onValueChange: (html: string) => void }) {
  const [open, setOpen] = useState(!!problem)
  return (
    <Collapsible open={open || !!problem} onOpenChange={(next) => setOpen(next || !!problem)}>
      <CollapsibleTrigger render={<Button variant="ghost" size="sm" className="-ms-2.5 data-panel-open:[&_svg]:rotate-180" />}>
        <Icon icon={ArrowDown01Icon} />
        {m.quote_details()}
      </CollapsibleTrigger>
      <CollapsiblePanel>
        <div className="pt-2">
          <RichTextEditor label={m.quote_details_of({ name })} value={value} onValueChange={onValueChange} error={problem && detailsText(problem)} />
        </div>
      </CollapsiblePanel>
    </Collapsible>
  )
}

type ItemsProps = {
  lines: QuoteLine[]
  currency: string
  problems?: QuoteProblems['quantities']
  /** Shown while typing, unlike the others: it says how much there is to take out. */
  details: QuoteProblems['details']
  onChange: (lines: QuoteLine[]) => void
}

export function Items({ lines, currency, problems, details, onChange }: ItemsProps) {
  return (
    <BuilderCard title={m.quote_items()} action={<AddButton label={m.quote_add_item()} onClick={() => onChange([...lines, blankLine()])} />}>
      <ul className="flex flex-col gap-3">
        {lines.map((line, index) => {
          const set = (changes: Partial<QuoteLine>) => onChange(replace(lines, line.pid, changes))
          const quantity = problems?.[line.pid]
          const name = line.name || m.quote_item_numbered({ number: formatNumber(index + 1) })
          return (
            <li key={line.pid} className="flex flex-col gap-3 rounded-xl border p-3">
              <div className="flex items-start gap-2">
                <div className="grid min-w-0 flex-1 gap-3 sm:grid-cols-[minmax(0,1fr)_9rem]">
                  <TextField name={`item-${line.pid}`} label={m.quote_item()} dir="auto" required pattern=".*\S.*" maxLength={150} value={line.name} onValueChange={(value) => set({ name: value })} />
                  <TextField name={`sac-${line.pid}`} label={m.quote_sac()} dir="ltr" inputMode="numeric" pattern="[A-Za-z0-9]*" maxLength={12} value={line.sac} onValueChange={(sac) => set({ sac })} />
                </div>
                <ListMenu list={lines} index={index} onChange={onChange} name={name} duplicate keep={1} />
              </div>
              <div className="grid grid-cols-2 items-start gap-3 sm:grid-cols-[6rem_9rem_minmax(0,1fr)_auto]">
                <Field name={`qty-${line.pid}`} invalid={!!quantity}>
                  <FieldLabel>{line.unit === 'month' ? m.quote_months() : m.quote_quantity()}</FieldLabel>
                  <NumberField required min={0} step="any" locale={getLocale()} value={line.quantity} onValueChange={(next) => set({ quantity: next ?? 0 })}>
                    <NumberFieldGroup>
                      <NumberFieldInput className="text-start tabular-nums" />
                    </NumberFieldGroup>
                  </NumberField>
                  {quantity && <FieldError match>{numberText(quantity, formatNumber(maxQuantity))}</FieldError>}
                </Field>
                <SelectField
                  name={`unit-${line.pid}`}
                  label={m.quote_unit()}
                  value={line.unit}
                  onValueChange={(unit) => set({ unit })}
                  items={quoteUnits.map((value) => ({ value, label: unitLabel[value]() }))}
                />
                <MoneyField name={`rate-${line.pid}`} label={m.quote_rate()} currency={currency} value={line.rate} onValueChange={(rate) => set({ rate: rate ?? 0 })} />
                <p className="flex flex-col items-end gap-2 self-center text-end max-sm:items-start max-sm:text-start">
                  <span className="text-muted-foreground text-xs">{m.column_amount()}</span>
                  <span className="font-semibold">
                    <Money amount={lineAmount(line)} currency={currency} />
                  </span>
                </p>
              </div>
              <LineDetails name={name} value={line.details} problem={details[line.pid]} onValueChange={(html) => set({ details: html })} />
            </li>
          )
        })}
      </ul>
    </BuilderCard>
  )
}

export function Schedule({
  stages,
  currency,
  base,
  problems,
  onChange,
}: {
  stages: QuoteStage[]
  currency: string
  base: number
  problems?: QuoteProblems['stages']
  onChange: (stages: QuoteStage[]) => void
}) {
  const amounts = stageAmounts(stages, base)
  const rest = base - amounts.reduce((sum, amount) => sum + amount, 0)
  const add = () =>
    onChange([...stages, { pid: newPid(), title: '', basis: 'amount', percent: 0, amount: Math.max(0, rest), due: 'milestone' }])

  return (
    <BuilderCard title={m.quote_schedule()} action={<AddButton label={m.quote_add_stage()} onClick={add} />}>
      {!stages.length && <p className="text-muted-foreground text-sm">{m.quote_no_schedule()}</p>}
      <ul className="flex flex-col gap-3">
        {stages.map((stage, index) => {
          const set = (changes: Partial<QuoteStage>) => onChange(replace(stages, stage.pid, changes))
          const percent = stage.basis === 'percent' ? stage.percent : base ? Math.round((stage.amount * 10_000) / base) / 100 : 0
          const problem = problems?.[stage.pid]
          const wrong = problem?.amount && numberText(problem.amount, formatRate(10_000))
          const name = stage.title || m.quote_stage_numbered({ number: formatNumber(index + 1) })
          return (
            <li key={stage.pid} className="flex flex-col gap-3 rounded-xl border p-3">
              <div className="flex items-start gap-2">
                <TextField className="min-w-0 flex-1" name={`stage-${stage.pid}`} label={m.quote_stage()} dir="auto" required pattern=".*\S.*" maxLength={120} value={stage.title} onValueChange={(title) => set({ title })} />
                <Button variant="ghost" size="icon-sm" className="mt-6" aria-label={m.quote_remove_stage({ name })} onClick={() => onChange(stages.toSpliced(index, 1))}>
                  <Icon icon={Delete02Icon} />
                </Button>
              </div>
              <div className="grid grid-cols-2 items-start gap-3 sm:grid-cols-[6rem_minmax(0,1fr)_minmax(0,1fr)]">
                <Field name={`percent-${stage.pid}`} invalid={stage.basis === 'percent' && !!wrong}>
                  <FieldLabel>{m.quote_percent()}</FieldLabel>
                  {/* No `max`: the field would change a larger number by itself instead of marking it. */}
                  <NumberField
                    min={0}
                    step="any"
                    locale={getLocale()}
                    value={percent}
                    onValueChange={(value) => set({ basis: 'percent', percent: value ?? 0 })}
                  >
                    <NumberFieldGroup>
                      <NumberFieldInput className="text-start tabular-nums" />
                    </NumberFieldGroup>
                  </NumberField>
                  {stage.basis === 'percent' && wrong && <FieldError match>{wrong}</FieldError>}
                </Field>
                <MoneyField
                  name={`amount-${stage.pid}`}
                  label={m.column_amount()}
                  error={stage.basis === 'amount' ? wrong : undefined}
                  currency={currency}
                  value={amounts[index]!}
                  onValueChange={(amount) => amount !== amounts[index] && set({ basis: 'amount', amount: amount ?? 0 })}
                />
                <div className="flex flex-col gap-3 max-sm:col-span-full">
                  <SelectField
                    name={`due-${stage.pid}`}
                    label={m.quote_due()}
                    value={stage.due}
                    onValueChange={(due) => set({ due })}
                    items={dueKinds.map((value) => ({ value, label: dueKindLabel[value]() }))}
                  />
                  {stage.due === 'date' && <DateField label={m.column_due()} value={stage.date} onValueChange={(date) => set({ date })} error={problem?.date && m.field_required()} />}
                </div>
              </div>
            </li>
          )
        })}
      </ul>
      {!!stages.length && (
        <p className={rest < 0 ? 'text-destructive-foreground text-sm' : 'text-muted-foreground text-sm'} aria-live="polite">
          {rest < 0 ? m.quote_over_schedule({ amount: formatMoney(-rest, currency) }) : m.money_unscheduled({ amount: formatMoney(rest, currency) })}
        </p>
      )}
    </BuilderCard>
  )
}

export function Sections({ sections, onChange }: { sections: QuoteSection[]; onChange: (sections: QuoteSection[]) => void }) {
  const id = useId()
  return (
    <BuilderCard
      title={m.quote_sections()}
      action={<AddButton label={m.quote_add_section()} onClick={() => onChange([...sections, { pid: newPid(), heading: '', body: '' }])} />}
    >
      {!sections.length && <p className="text-muted-foreground text-sm">{m.quote_no_sections()}</p>}
      <ul className="flex flex-col gap-3">
        {sections.map((section, index) => {
          const set = (changes: Partial<QuoteSection>) => onChange(replace(sections, section.pid, changes))
          const name = section.heading || m.quote_section_numbered({ number: formatNumber(index + 1) })
          return (
            <li key={`${id}-${section.pid}`} className="flex flex-col gap-3 rounded-xl border p-3">
              <div className="flex items-start gap-2">
                <TextField className="min-w-0 flex-1" name={`section-${section.pid}`} label={m.quote_heading()} dir="auto" required pattern=".*\S.*" maxLength={150} value={section.heading} onValueChange={(heading) => set({ heading })} />
                <span className="mt-6">
                  <ListMenu list={sections} index={index} onChange={onChange} name={name} />
                </span>
              </div>
              <RichTextEditor label={m.quote_text_of({ name })} value={section.body} onValueChange={(body) => set({ body })} />
            </li>
          )
        })}
      </ul>
    </BuilderCard>
  )
}
