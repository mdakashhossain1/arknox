import {
  ArrowDown01Icon,
  ArrowLeft01Icon,
  ArrowRight01Icon,
  Calendar03Icon,
  Tick02Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { type KeyboardEvent, useEffect, useId, useRef, useState } from 'react'
import type { DateRange } from '@daypicker/react'
import { Button } from '@/components/ui/button'
import { Calendar } from '@/components/ui/calendar'
import { Drawer, DrawerHeader, DrawerPanel, DrawerPopup, DrawerTitle, DrawerTrigger } from '@/components/ui/drawer'
import { Input } from '@/components/ui/input'
import { Popover, PopoverPopup, PopoverTrigger } from '@/components/ui/popover'
import { cn } from '@/lib/utils'
import { calendarLocales } from '../components/calendarLocales'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { useMediaQuery } from '../useMediaQuery'
import {
  fromLocalDate,
  monthRange,
  RANGE_PRESETS,
  type RangeErrorCode,
  type RangePreset,
  type ResolvedRange,
  resolveCustom,
  toLocalDate,
  toUtcDate,
} from './resolveRange'
import type { RangeState } from './useRange'

const PHONE = '(max-width: 639px)'

const presetNames: Record<RangePreset, () => string> = {
  today: () => m.range_today(),
  last_7_days: () => m.range_last_7_days(),
  last_30_days: () => m.range_last_30_days(),
  last_3_months: () => m.range_last_3_months(),
  last_6_months: () => m.range_last_6_months(),
  this_year: () => m.range_this_year(),
  last_year: () => m.range_last_year(),
  all_time: () => m.range_all_time(),
}

const financialNames: Partial<Record<RangePreset, () => string>> = {
  this_year: () => m.range_this_financial_year(),
  last_year: () => m.range_last_financial_year(),
}

const errorNames: Record<RangeErrorCode, () => string> = {
  invalid_range: () => m.range_error_invalid_range(),
  unknown_range_preset: () => m.range_error_unknown_range_preset(),
  range_preset_not_allowed: () => m.range_error_range_preset_not_allowed(),
  range_too_long: () => m.range_error_range_too_long(),
  range_in_future: () => m.range_error_range_in_future(),
}

function Icon({ icon, className }: { icon: IconSvgElement; className?: string }) {
  return <HugeiconsIcon icon={icon} strokeWidth={1.8} className={className} aria-hidden="true" />
}

const presetName = (preset: RangePreset, fiscalStartMonth: number) =>
  (fiscalStartMonth === 1 ? undefined : financialNames[preset])?.() ?? presetNames[preset]()

function describeDates(range: ResolvedRange) {
  const format = new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: 'UTC' })
  if (!range.from) return m.range_until({ date: format.format(toUtcDate(range.to)) })
  return format.formatRange(toUtcDate(range.from), toUtcDate(range.to))
}

type PanelProps = {
  state: RangeState
  phone: boolean
  view: 'presets' | 'custom'
  setView: (view: 'presets' | 'custom') => void
  close: () => void
}

const rowClass =
  'flex min-h-11 w-full items-center gap-2 rounded-lg px-2 text-start text-sm outline-none hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50 sm:min-h-9 aria-checked:font-medium'

function PresetView({ state, setView, close }: Omit<PanelProps, 'phone' | 'view'>) {
  const group = useRef<HTMLDivElement>(null)
  const presets = RANGE_PRESETS.filter((preset) => state.allowed.includes(preset))

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const items = [...group.current!.querySelectorAll<HTMLElement>('[role="radio"]')]
    const at = items.indexOf(document.activeElement as HTMLElement)
    const target =
      event.key === 'ArrowDown'
        ? items[(at + 1) % items.length]
        : event.key === 'ArrowUp'
          ? items[(at - 1 + items.length) % items.length]
          : event.key === 'Home'
            ? items[0]
            : event.key === 'End'
              ? items.at(-1)
              : undefined
    if (!target) return
    event.preventDefault()
    target.focus()
  }

  const customChecked = state.range.preset === null

  return (
    <div className="flex flex-col gap-1">
      <div ref={group} role="radiogroup" aria-label={m.range_presets_label()} onKeyDown={onKeyDown} className="flex flex-col">
        {presets.map((preset) => {
          const checked = state.range.preset === preset
          return (
            <button
              key={preset}
              type="button"
              role="radio"
              aria-checked={checked}
              tabIndex={checked ? 0 : -1}
              className={rowClass}
              onClick={() => {
                state.setPreset(preset)
                close()
              }}
            >
              <span className="size-4 shrink-0">{checked && <Icon icon={Tick02Icon} className="size-4" />}</span>
              {presetName(preset, state.fiscalStartMonth)}
            </button>
          )
        })}
        <div role="separator" className="my-1 h-px bg-border" />
        <button
          type="button"
          role="radio"
          aria-checked={customChecked}
          tabIndex={customChecked ? 0 : -1}
          className={rowClass}
          onClick={() => setView('custom')}
        >
          <span className="size-4 shrink-0">{customChecked && <Icon icon={Tick02Icon} className="size-4" />}</span>
          <span className="flex-1">{m.range_custom()}</span>
          <Icon icon={ArrowRight01Icon} className="size-4 text-muted-foreground rtl:-scale-x-100" />
        </button>
      </div>
      <p className="border-t px-2 pt-2 text-muted-foreground text-xs">{m.range_zone_note({ zone: state.timeZone })}</p>
    </div>
  )
}

function CustomView({ state, phone, setView, close }: Omit<PanelProps, 'view'>) {
  const id = useId()
  const [from, setFrom] = useState(state.range.from ?? '')
  const [to, setTo] = useState(state.range.to)
  const context = { today: state.today, fiscalStartMonth: state.fiscalStartMonth }
  const checked = from && to ? resolveCustom(from, to, context) : null
  const code = checked && !checked.ok ? checked.code : null
  const canApply = checked?.ok === true
  const dateLike = /^\d{4}-\d{2}-\d{2}$/
  const selected: DateRange | undefined =
    dateLike.test(from) && dateLike.test(to) ? { from: toLocalDate(from), to: toLocalDate(to) } : undefined

  function pick(next: { from: string; to: string }) {
    setFrom(next.from)
    setTo(next.to)
  }

  function apply() {
    if (!canApply || state.setCustom(from, to)) return
    close()
  }

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault()
        apply()
      }}
    >
      <div className="flex items-center gap-2">
        <Button type="button" variant="ghost" size="sm" onClick={() => setView('presets')}>
          <Icon icon={ArrowLeft01Icon} className="rtl:-scale-x-100" />
          {m.range_back()}
        </Button>
        <p className="flex-1 text-center font-medium text-sm">{m.range_custom()}</p>
        <span className="w-16" aria-hidden="true" />
      </div>
      <div className="grid grid-cols-2 gap-3">
        <div className="flex flex-col gap-1.5">
          <label htmlFor={`${id}-from`} className="font-medium text-sm">
            {m.range_from()}
          </label>
          <Input
            id={`${id}-from`}
            type="date"
            value={from}
            max={state.today}
            aria-invalid={code ? true : undefined}
            aria-describedby={code ? `${id}-error` : undefined}
            onChange={(event) => setFrom(event.target.value)}
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <label htmlFor={`${id}-to`} className="font-medium text-sm">
            {m.range_to()}
          </label>
          <Input
            id={`${id}-to`}
            type="date"
            value={to}
            max={state.today}
            aria-invalid={code ? true : undefined}
            aria-describedby={code ? `${id}-error` : undefined}
            onChange={(event) => setTo(event.target.value)}
          />
        </div>
      </div>
      <p id={`${id}-error`} role="alert" className={cn('min-h-4 text-destructive-foreground text-xs', !code && 'sr-only')}>
        {code ? errorNames[code]() : ''}
      </p>
      {!phone && (
        <div dir="ltr" className="flex justify-center rounded-lg border">
          <Calendar
            mode="range"
            numberOfMonths={2}
            locale={calendarLocales[getLocale()]}
            dir={getLocale() === 'ar' ? 'rtl' : 'ltr'}
            selected={selected}
            defaultMonth={selected?.to ? new Date(selected.to.getFullYear(), selected.to.getMonth() - 1) : undefined}
            disabled={{ after: toLocalDate(state.today) }}
            onSelect={(next) => pick({ from: next?.from ? fromLocalDate(next.from) : '', to: next?.to ? fromLocalDate(next.to) : '' })}
          />
        </div>
      )}
      {!phone && (
        <div className="flex flex-wrap items-center gap-2">
          <span className="text-muted-foreground text-xs">{m.range_shortcuts()}</span>
          <Button type="button" size="xs" variant="outline" onClick={() => pick(monthRange(state.today, 0))}>
            {m.range_this_month()}
          </Button>
          <Button type="button" size="xs" variant="outline" onClick={() => pick(monthRange(state.today, -1))}>
            {m.range_last_month()}
          </Button>
        </div>
      )}
      <p className="text-muted-foreground text-xs">
        {m.range_max_span()} {m.range_zone_note({ zone: state.timeZone })}
      </p>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="ghost" onClick={close}>
          {m.range_cancel()}
        </Button>
        <Button type="submit" disabled={!canApply}>
          {m.range_apply()}
        </Button>
      </div>
    </form>
  )
}

function Panel(props: PanelProps) {
  return props.view === 'presets' ? <PresetView {...props} /> : <CustomView {...props} />
}

export function RangePicker({ state, className }: { state: RangeState; className?: string }) {
  const phone = useMediaQuery(PHONE)
  const [open, setOpen] = useState(false)
  const [view, setView] = useState<'presets' | 'custom'>('presets')
  const [announcement, setAnnouncement] = useState('')
  const first = useRef(true)
  const { range } = state
  const name = range.preset ? presetName(range.preset, state.fiscalStartMonth) : m.range_custom_short()
  const dates = describeDates(range)

  useEffect(() => {
    if (first.current) {
      first.current = false
      return
    }
    setAnnouncement(m.range_applied({ dates }))
  }, [range.from, range.to, dates])

  function onOpenChange(next: boolean) {
    setOpen(next)
    if (next) setView('presets')
  }

  const trigger = (
    <Button
      variant="outline"
      className={cn('h-auto min-h-11 justify-start gap-2 py-1.5 sm:min-h-10 max-sm:w-full', className)}
      aria-label={m.range_button_label({ label: name, dates })}
    >
      <Icon icon={Calendar03Icon} className="shrink-0" />
      <span className="flex min-w-0 flex-1 flex-col items-start leading-tight max-sm:flex-row max-sm:items-center max-sm:justify-between max-sm:gap-2">
        <span>{name}</span>
        <bdi className="font-normal text-muted-foreground text-xs">{dates}</bdi>
      </span>
      <Icon icon={ArrowDown01Icon} className="shrink-0 opacity-72" />
    </Button>
  )

  const panel = <Panel state={state} phone={phone} view={view} setView={setView} close={() => setOpen(false)} />

  return (
    <div className="flex flex-col items-end gap-1 max-sm:w-full max-sm:items-stretch">
      {phone ? (
        <Drawer open={open} onOpenChange={onOpenChange}>
          <DrawerTrigger render={trigger} />
          <DrawerPopup showBar showCloseButton>
            <DrawerHeader>
              <DrawerTitle>{m.range_sheet_title()}</DrawerTitle>
            </DrawerHeader>
            <DrawerPanel>{panel}</DrawerPanel>
          </DrawerPopup>
        </Drawer>
      ) : (
        <Popover open={open} onOpenChange={onOpenChange}>
          <PopoverTrigger render={trigger} />
          <PopoverPopup key={view} align="end">
            <div className={cn('p-2', view === 'custom' ? 'w-[min(35rem,calc(100vw-2rem))]' : 'w-80')}>{panel}</div>
          </PopoverPopup>
        </Popover>
      )}
      {state.error && (
        <p role="status" className="flex items-center gap-2 text-destructive-foreground text-xs">
          {m.range_fallback_notice()}
          <button type="button" className="underline underline-offset-2" onClick={state.dismissError}>
            {m.range_dismiss()}
          </button>
        </p>
      )}
      <span role="status" className="sr-only">
        {announcement}
      </span>
    </div>
  )
}
