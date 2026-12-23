import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { FormCard } from '../../components/FormCard'
import { LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { api, type ReminderSettings as Settings } from '../../data'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'
import { useLoad } from '../../useLoad'

/** Automatic payment reminders; Owner and Finance change them. */
export function ReminderSettings() {
  const { data, error, reload } = useLoad(api.reminderSettings, 'reminder-settings')
  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-56 rounded-2xl" />
  return <Form saved={data} />
}

function Form({ saved }: { saved: Settings }) {
  const { draft, dirty, set, commit } = useDraft({
    on: saved.on,
    everyDays: String(saved.everyDays),
    daysBefore: String(saved.daysBefore),
  })

  async function save() {
    const next = { on: draft.on, everyDays: Number(draft.everyDays), daysBefore: Number(draft.daysBefore) }
    await api.saveReminderSettings(next)
    commit(draft, draft)
  }

  return (
    <FormCard title={m.reminders_title()} description={m.reminders_description()} dirty={dirty} onSave={save}>
      <Label className="flex items-center justify-between gap-4">
        <span className="flex flex-col gap-1">
          {m.reminders_switch()}
          <span className="font-normal text-muted-foreground text-sm">{m.reminders_switch_hint()}</span>
        </span>
        <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
      </Label>
      <div className="grid items-start gap-5 @xl:grid-cols-2">
        <TextField
          name="everyDays"
          label={m.reminders_every()}
          hint={m.reminders_every_hint()}
          type="number"
          inputMode="numeric"
          dir="ltr"
          required
          min={1}
          max={60}
          step={1}
          value={draft.everyDays}
          onValueChange={(everyDays) => set({ everyDays })}
        />
        <TextField
          name="daysBefore"
          label={m.reminders_before()}
          hint={m.reminders_before_hint()}
          type="number"
          inputMode="numeric"
          dir="ltr"
          required
          min={0}
          max={30}
          step={1}
          value={draft.daysBefore}
          onValueChange={(daysBefore) => set({ daysBefore })}
        />
      </div>
    </FormCard>
  )
}
