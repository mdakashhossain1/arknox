import { Alert02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { FormCard } from '../../components/FormCard'
import { Icon } from '../../components/Icon'
import { SecretField } from '../../components/SecretField'
import { LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { kycApi, type KycSettings } from '../../data/kyc'
import { formatDateTime, formatMoney, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

export function Identity() {
  const { data, error, reload } = useLoad(kycApi.settings, 'kyc-settings')
  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-72 rounded-2xl" />
  return <Form settings={data} reload={reload} />
}

function Form({ settings, reload }: { settings: KycSettings; reload: () => void }) {
  const [enabled, setEnabled] = useState(settings.enabled)
  const [key, setKey] = useState<string>()
  const [daily, setDaily] = useState(String(settings.dailyCap))
  const [hourly, setHourly] = useState(String(settings.userHourlyCap))
  const [months, setMonths] = useState(String(settings.validityMonths))
  const dirty =
    enabled !== settings.enabled ||
    !!key ||
    daily !== String(settings.dailyCap) ||
    hourly !== String(settings.userHourlyCap) ||
    months !== String(settings.validityMonths)

  return (
    <div className="flex flex-col gap-4">
      {settings.lowBalanceAt && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.kyc_low_balance()}</AlertTitle>
          <AlertDescription>{m.kyc_low_balance_hint({ time: formatDateTime(settings.lowBalanceAt) })}</AlertDescription>
        </Alert>
      )}
      {settings.providerFailedAt && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.kyc_provider_failed()}</AlertTitle>
          <AlertDescription>{m.kyc_provider_failed_hint({ time: formatDateTime(settings.providerFailedAt) })}</AlertDescription>
        </Alert>
      )}
      <FormCard
        title={m.kyc_settings_title()}
        description={m.kyc_settings_hint()}
        dirty={dirty}
        onSave={async () => {
          await kycApi.saveSettings({
            enabled,
            authkey: key || undefined,
            dailyCap: Number(daily),
            userHourlyCap: Number(hourly),
            validityMonths: Number(months),
          })
          setKey(undefined)
          reload()
        }}
      >
        <label className="flex items-center justify-between gap-3 text-sm">
          {m.kyc_enabled()}
          <Switch checked={enabled} onCheckedChange={setEnabled} />
        </label>
        <SecretField
          name="authkey"
          label={m.kyc_key()}
          hint={m.kyc_key_hint()}
          secret={{ set: settings.keySet, updatedAt: settings.keyUpdatedAt }}
          value={key}
          onValueChange={setKey}
        />
        <div className="grid gap-4 sm:grid-cols-3">
          <TextField name="daily" label={m.kyc_daily_cap()} type="number" min={0} max={10000} required value={daily} onValueChange={setDaily} />
          <TextField name="hourly" label={m.kyc_hourly_cap()} type="number" min={1} max={100} required value={hourly} onValueChange={setHourly} />
          <TextField name="months" label={m.kyc_validity()} type="number" min={12} max={120} required value={months} onValueChange={setMonths} />
        </div>
        <p className="text-sm text-muted-foreground">
          {m.kyc_usage({
            used: formatNumber(settings.usedToday),
            cap: formatNumber(settings.dailyCap),
            spent: formatMoney(settings.spentMonthMinor, settings.currency),
          })}
        </p>
      </FormCard>
    </div>
  )
}
