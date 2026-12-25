import { FormCard } from '../../components/FormCard'
import { SelectField } from '../../components/SelectField'
import { api, type Settings } from '../../data'
import { formatMonthDay, monthName } from '../../format'
import { m } from '../../paraglide/messages'
import { forgetClock } from '../../range/useScreenRange'
import { useCodeSave } from '../../useCodeSave'
import { useDraft } from '../../useDraft'

const months = Array.from({ length: 12 }, (_, index) => index + 1)

export function FiscalYear({ settings, reload }: { settings: Settings; reload: () => void }) {
  const { draft, dirty, set, commit } = useDraft({ month: String(settings.billing.fiscalYearStartMonth) })
  const [ask, dialog] = useCodeSave()

  const save = () =>
    ask(async (code) => {
      await api.saveFiscalYear(Number(draft.month), code)
      commit(draft, draft)
      forgetClock()
      reload()
    })

  return (
    <>
      <FormCard title={m.fiscal_title()} description={m.fiscal_description()} dirty={dirty} onSave={save}>
        <SelectField
          name="fiscalYearStartMonth"
          label={m.fiscal_month()}
          value={draft.month}
          items={months.map((month) => ({ value: String(month), label: monthName(month) }))}
          onValueChange={(month) => set({ month })}
        />
        <p className="text-muted-foreground text-xs">
          {m.fiscal_example({ date: formatMonthDay(Number(draft.month)) })} {m.range_zone_note({ zone: settings.billing.timeZone })}
        </p>
      </FormCard>
      {dialog}
    </>
  )
}
