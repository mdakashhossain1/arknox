import { DirectionProvider } from '@base-ui/react/direction-provider'
import { useId, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { Slider } from '@/components/ui/slider'
import { amountText, amountValue } from '../digits'
import { currencyDigits, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { getLocale, getTextDirection } from '../paraglide/runtime'

export const option = 'flex min-h-11 cursor-pointer items-center gap-3 rounded-lg border px-3 py-2'

type InstalmentProps = { full: number; currency: string; onChange: (amount: number | undefined) => void }

export function InstalmentAmount({ full, currency, onChange }: InstalmentProps) {
  const [choice, setChoice] = useState('full')
  const [typed, setTyped] = useState('')
  const id = useId()
  const digits = currencyDigits(currency)
  const toPart = (text: string) => {
    const minor = Math.round(amountValue(text) * 10 ** digits)
    return minor > 0 && minor < full ? minor : undefined
  }
  const part = toPart(typed)
  const refused = typed !== '' && part === undefined

  return (
    <>
      <RadioGroup
        value={choice}
        onValueChange={(value) => {
          setChoice(value as string)
          onChange(value === 'full' ? full : part)
        }}
        aria-label={m.pay_how_much()}
      >
        <label className={option}>
          <Radio value="full" />
          {m.pay_full({ amount: formatMoney(full, currency) })}
        </label>
        <label className={option}>
          <Radio value="part" />
          {m.pay_part()}
        </label>
      </RadioGroup>
      {choice === 'part' && (
        <div className="flex flex-col gap-1.5">
          <label htmlFor={id} className="text-sm font-semibold">
            {m.pay_part_label({ currency })}
          </label>
          <Input
            id={id}
            inputMode="decimal"
            dir="ltr"
            autoComplete="off"
            value={typed}
            onChange={(event) => {
              const text = amountText(event.target.value)
              setTyped(text)
              onChange(toPart(text))
            }}
            aria-invalid={refused}
            aria-describedby={`${id}-hint`}
          />
          <p
            id={`${id}-hint`}
            aria-live="polite"
            className={`text-sm ${refused ? 'text-destructive-foreground' : 'text-muted-foreground'}`}
          >
            {part === undefined
              ? m.pay_part_hint({ amount: formatMoney(full, currency) })
              : m.pay_remaining({ amount: formatMoney(full - part, currency) })}
          </p>
        </div>
      )}
    </>
  )
}

type BalanceProps = {
  amount: number | undefined
  max: number
  nextDue: number | undefined
  currency: string
  onChange: (amount: number | undefined) => void
}

export function BalanceAmount({ amount, max, nextDue, currency, onChange }: BalanceProps) {
  const id = useId()
  const unit = 10 ** currencyDigits(currency)
  const min = Math.min(unit, max)
  const [typed, setTyped] = useState<number | null>(amount === undefined ? null : amount / unit)
  const page = Math.max(unit, Math.round(max / 10 / unit) * unit)

  function choose(minor: number) {
    setTyped(minor / unit)
    onChange(minor)
  }

  const quick = [
    { label: m.pay_next_due(), value: nextDue },
    { label: m.pay_all_pending(), value: max },
  ]

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap gap-2">
        {quick.map(
          ({ label, value }) =>
            value !== undefined && (
              <Button
                key={label}
                variant={amount === value ? 'secondary' : 'outline'}
                aria-pressed={amount === value}
                onClick={() => choose(value)}
              >
                <span>
                  {label} · <bdi>{formatMoney(value, currency)}</bdi>
                </span>
              </Button>
            ),
        )}
      </div>
      <NumberField
        id={id}
        value={typed}
        locale={getLocale()}
        format={{ maximumFractionDigits: currencyDigits(currency) }}
        onValueChange={(value) => {
          setTyped(value)
          const minor = value === null ? undefined : Math.round(value * unit)
          onChange(minor !== undefined && minor >= min && minor <= max ? minor : undefined)
        }}
      >
        <label htmlFor={id} className="text-sm font-semibold">
          {m.pay_balance_amount({ currency })}
        </label>
        <NumberFieldGroup dir="ltr">
          <NumberFieldInput
            aria-describedby={`${id}-hint`}
            aria-invalid={amount === undefined}
            aria-roledescription={m.pay_number_field()}
          />
        </NumberFieldGroup>
      </NumberField>
      <DirectionProvider direction={getTextDirection()}>
        <Slider
          value={amount ?? min}
          min={min}
          max={max}
          step={unit}
          largeStep={page}
          onValueChange={(value) => {
            const next = value as number
            choose(next > max - unit ? max : next)
          }}
          getAriaLabel={() => m.pay_slider_label()}
          getAriaValueText={(_, value) => formatMoney(value, currency)}
          className="py-2"
        />
      </DirectionProvider>
      <p
        id={`${id}-hint`}
        className={`text-sm ${amount === undefined ? 'text-destructive-foreground' : 'text-muted-foreground'}`}
      >
        {m.pay_range_hint({ min: formatMoney(min, currency), max: formatMoney(max, currency) })}
      </p>
    </div>
  )
}
