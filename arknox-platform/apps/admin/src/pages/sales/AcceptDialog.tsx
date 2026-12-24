import { useState } from 'react'
import { Field, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { DateField } from '../../components/DateField'
import { FileField } from '../../components/FileField'
import { Column, FormDialog } from '../../components/FormDialog'
import { SelectField } from '../../components/SelectField'
import { TextField } from '../../components/TextField'
import { acceptanceMethods, api, type AcceptanceInput, type Quotation, type SalesDefaults } from '../../data'
import { stageAmounts } from '../../data/salesMath'
import { fileRules } from '../../files'
import { formatDueDate, formatMoney } from '../../format'
import { acceptanceLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode } from '../../useLoad'

type Props = { quote: Quotation; defaults: SalesDefaults; onClose: () => void; onAccepted: (projectPid: string) => void; onChanged: () => void }

export function AcceptDialog({ quote, defaults, onClose, onAccepted, onChanged }: Props) {
  const version = quote.versions.at(-1)!
  const { document, totals } = version
  const [input, setInput] = useState<Omit<AcceptanceInput, 'version'>>({
    // The server's day, not the browser's: a later date is refused.
    date: defaults.today,
    how: 'purchase_order',
    reference: '',
    note: '',
    projectName: document.title,
  })
  const set = (changes: Partial<typeof input>) => setInput((current) => ({ ...current, ...changes }))
  const amounts = stageAmounts(document.stages, totals.taxable)
  const unproven = !input.proof && !input.reference.trim()

  const summary = [
    { label: m.column_client(), value: <bdi>{quote.client.legalName}</bdi> },
    { label: m.column_amount(), value: m.quote_amount_plus_tax({ amount: formatMoney(totals.taxable, document.currency) }) },
  ]

  return (
    <FormDialog
      wide
      title={m.quote_accept_title({ name: `${quote.number} v${version.version}` })}
      submitLabel={m.quote_accept_submit()}
      done={m.quote_accepted_done()}
      blocked={unproven || !input.date}
      onClose={onClose}
      onSubmit={async () => {
        try {
          onAccepted(await api.recordAcceptance(quote.pid, { ...input, version: version.version }))
        } catch (error) {
          // The dialog stays open and shows the version that was issued meanwhile.
          if (errorCode(error) === 'version_changed') onChanged()
          throw error
        }
      }}
    >
      <div className="max-md:order-2">
        <Column>
          <DateField label={m.quote_accepted_on()} required value={input.date} max={defaults.today} onValueChange={(date) => set({ date: date ?? '' })} />
          <SelectField
            name="how"
            label={m.quote_how()}
            value={input.how}
            onValueChange={(how) => set({ how })}
            items={acceptanceMethods.map((value) => ({ value, label: acceptanceLabel[value]() }))}
          />
          <TextField name="reference" label={m.quote_reference()} dir="ltr" value={input.reference} onValueChange={(reference) => set({ reference })} />
          <FileField name="proof" label={m.quote_proof_file()} rule={fileRules.document} onValueChange={(proof) => set({ proof })} />
          <p className={unproven ? 'text-sm text-warning-foreground' : 'text-muted-foreground text-sm'}>{m.quote_proof_needed()}</p>
          <Field name="note">
            <FieldLabel>{m.quote_note()}</FieldLabel>
            <Textarea dir="auto" rows={2} value={input.note} onChange={(event) => set({ note: event.target.value })} />
          </Field>
        </Column>
      </div>
      <div className="max-md:order-1">
        <Column>
          <p className="font-semibold text-sm">{m.quote_project_will_be()}</p>
          <TextField name="projectName" label={m.project_name()} dir="auto" required pattern=".*\S.*" value={input.projectName} onValueChange={(projectName) => set({ projectName })} />
          <dl className="flex flex-col gap-2 text-sm">
            {summary.map((item) => (
              <div key={item.label} className="flex justify-between gap-3">
                <dt className="text-muted-foreground">{item.label}</dt>
                <dd className="text-end font-medium">{item.value}</dd>
              </div>
            ))}
          </dl>
          {!!document.stages.length && (
            <ul className="divide-y rounded-xl border text-sm">
              {document.stages.map((stage, index) => (
                <li key={stage.pid} className="flex flex-wrap items-center justify-between gap-x-3 px-3 py-2">
                  <bdi className="min-w-0 flex-1">{stage.title}</bdi>
                  <bdi className="font-medium tabular-nums">{formatMoney(amounts[index]!, document.currency)}</bdi>
                  <span className="w-full text-muted-foreground text-xs">
                    {stage.due === 'acceptance'
                      ? input.date && m.quote_due_on({ date: formatDueDate(input.date) })
                      : stage.due === 'date' && stage.date
                        ? m.quote_due_on({ date: formatDueDate(stage.date) })
                        : m.quote_no_date()}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </Column>
      </div>
    </FormDialog>
  )
}
