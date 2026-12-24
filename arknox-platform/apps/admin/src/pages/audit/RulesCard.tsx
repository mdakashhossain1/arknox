import { useState } from 'react'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormCard } from '../../components/FormCard'
import { LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { activityApi, type ActivityMonth, type ActivityRules, type ActivitySettings } from '../../data'
import { formatDate, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'
import { useLoad } from '../../useLoad'
import { useAuditData } from './auditData'
import { effects } from './months'

/** How long the activity log is kept; every change asks for a fresh authenticator code. */
export function RulesCard() {
  const { data, error, reload } = useLoad(activityApi.settings, 'activity-settings')
  const { months, now } = useAuditData()
  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-96 rounded-2xl" aria-busy="true" />
  return <Form saved={data} months={months.data ?? []} now={now} onSaved={reload} />
}

const whole = (value: string) => (/^\d+$/.test(value.trim()) ? Number(value) : Number.NaN)
const within = (value: number, min: number, max: number) => Number.isInteger(value) && value >= min && value <= max

function Form({ saved, months, now, onSaved }: { saved: ActivitySettings; months: ActivityMonth[]; now: number; onSaved: () => void }) {
  const { draft, dirty, set, commit } = useDraft({
    keepDays: String(saved.keepDays),
    expire: saved.archiveKeepMonths !== null,
    archiveKeepMonths: String(saved.archiveKeepMonths ?? 36),
    auditKeepYears: saved.auditKeepYears === null ? '' : String(saved.auditKeepYears),
  })
  const [action, setAction] = useState<Action>()

  const rules = (): ActivityRules | undefined => {
    const keepDays = whole(draft.keepDays)
    const archiveKeepMonths = draft.expire ? whole(draft.archiveKeepMonths) : null
    const auditKeepYears = draft.auditKeepYears.trim() === '' ? null : whole(draft.auditKeepYears)
    const valid =
      within(keepDays, 30, 365) && (archiveKeepMonths === null || within(archiveKeepMonths, 3, 120)) && (auditKeepYears === null || within(auditKeepYears, 1, 50))
    return valid ? { keepDays, archiveKeepMonths, auditKeepYears } : undefined
  }

  function save() {
    const next = rules()
    if (!next) return Promise.resolve(false)
    const sent = draft
    const result = effects(months, next, now)
    const lines = [
      result.archived ? m.log_effect_archived({ count: formatNumber(result.archived) }) : '',
      result.deletedFiles ? m.log_effect_files({ count: formatNumber(result.deletedFiles) }) : '',
    ].filter(Boolean)
    setAction({
      title: m.log_rules_dialog_title(),
      description: `${lines.length ? lines.join(' ') : m.log_effect_none()} ${m.log_rules_dialog_text()}`,
      submitLabel: m.log_rules_save(),
      reason: false,
      code: true,
      done: m.log_rules_saved(),
      run: async ({ code }) => {
        await activityApi.saveSettings(next, code)
        commit(sent, sent)
        onSaved()
      },
    })
    return Promise.resolve(false)
  }

  return (
    <>
      <FormCard title={m.log_rules_title()} description={m.log_rules_description()} dirty={dirty} submitLabel={m.log_rules_save()} onSave={save}>
        <TextField
          name="keepDays"
          label={m.log_keep_days()}
          hint={m.log_keep_days_hint()}
          type="number"
          inputMode="numeric"
          dir="ltr"
          required
          min={30}
          max={365}
          step={1}
          value={draft.keepDays}
          onValueChange={(keepDays) => set({ keepDays })}
        />
        <Label className="flex items-center justify-between gap-4">
          <span className="flex flex-col gap-1">
            {m.log_archive_expiry()}
            <span className="font-normal text-muted-foreground text-sm">{m.log_archive_expiry_hint()}</span>
          </span>
          <Switch checked={draft.expire} onCheckedChange={(expire) => set({ expire })} />
        </Label>
        {draft.expire && (
          <TextField
            name="archiveKeepMonths"
            label={m.log_archive_keep_months()}
            hint={m.log_archive_keep_months_hint()}
            type="number"
            inputMode="numeric"
            dir="ltr"
            required
            min={3}
            max={120}
            step={1}
            value={draft.archiveKeepMonths}
            onValueChange={(archiveKeepMonths) => set({ archiveKeepMonths })}
          />
        )}
        <TextField
          name="auditKeepYears"
          label={m.log_audit_years()}
          hint={m.log_audit_years_hint()}
          type="number"
          inputMode="numeric"
          dir="ltr"
          min={1}
          max={50}
          step={1}
          value={draft.auditKeepYears}
          onValueChange={(auditKeepYears) => set({ auditKeepYears })}
        />
        <p className="text-muted-foreground text-xs">{m.log_rules_changed({ date: formatDate(saved.updatedAt) })}</p>
      </FormCard>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
