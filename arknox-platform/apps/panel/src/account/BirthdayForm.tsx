import { BirthdayCakeIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useMemo, useState, type FormEvent } from 'react'
import { Button } from '@/components/ui/button'
import { Form } from '@/components/ui/form'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Spinner } from '@/components/ui/spinner'
import { Switch } from '@/components/ui/switch'
import { api, ApiError, errorText, type Birthday, type User } from '../api'
import { TextInput } from '../auth/fields'
import { FormError } from '../auth/parts'
import { asciiDigits } from '../digits'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { Saved } from '../pages/Saved'
import { useIdentityLocked } from '../identity/useLocked'
import { usePanel } from '../shell/panel'
import { daysIn } from './birthday'

function monthNames(locale: string) {
  const format = new Intl.DateTimeFormat(locale, { month: 'long', timeZone: 'UTC' })
  return Array.from({ length: 12 }, (_, index) => ({
    value: String(index + 1),
    label: format.format(new Date(Date.UTC(2000, index, 1))),
  }))
}

/** The optional birthday, and whether a wish is mailed on it. Saved apart from the details. */
export function BirthdayForm() {
  const { user, setUser } = usePanel()
  const fixed = useIdentityLocked() && !!user.birthday
  const locale = getLocale()
  const months = useMemo(() => monthNames(locale), [locale])
  const [month, setMonth] = useState(user.birthday ? String(user.birthday.month) : '')
  const [day, setDay] = useState(user.birthday ? String(user.birthday.day) : '')
  const [year, setYear] = useState(user.birthday?.year ? String(user.birthday.year) : '')
  const [wish, setWish] = useState(user.birthday_mail ?? true)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [dateError, setDateError] = useState('')
  const [saved, setSaved] = useState(false)
  const monthLabel = useId()
  const dayLabel = useId()
  const yearLabel = useId()
  const wishLabel = useId()
  const label = useId()
  const hint = useId()

  const yearNumber = /^\d{4}$/.test(year) ? Number(year) : undefined
  // By the month alone, so February always offers 29: the select empties itself when its value
  // leaves the list, and a year must not take away the day that was chosen. Save checks the year.
  const days = Array.from({ length: month ? daysIn(Number(month)) : 31 }, (_, index) => ({
    value: String(index + 1),
    label: formatNumber(index + 1),
  }))
  const stored = user.birthday
  const changed =
    (stored ? `${stored.month}-${stored.day}-${stored.year ?? ''}` : '--') !== `${month}-${day}-${year}` ||
    (user.birthday_mail ?? true) !== wish

  const invalid = dateError ? true : undefined

  function edited() {
    setSaved(false)
    setDateError('')
  }

  async function save(birthday: Birthday | null) {
    setBusy(true)
    setError('')
    setSaved(false)
    try {
      const updated = await api<User>('/auth/current/birthday', 'PUT', { birthday, birthday_mail: wish })
      setUser(updated)
      if (!updated.birthday) {
        setMonth('')
        setDay('')
        setYear('')
      }
      setSaved(true)
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'invalid_birthday') setDateError(m.birthday_invalid())
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (!month && !day && !year) return void save(null)
    if (!month || !day || (year && yearNumber === undefined) || Number(day) > daysIn(Number(month), yearNumber)) {
      setDateError(m.birthday_invalid())
      return
    }
    void save({ month: Number(month), day: Number(day), year: yearNumber ?? null })
  }

  return (
    <Form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <FormError error={error} />
      {/* A plain group, not a Field: with three controls a Field speaks for one of them only, and
          the form would refuse a two-digit year without a word. */}
      <div role="group" aria-labelledby={label} aria-describedby={hint} className="@container flex w-full flex-col gap-2">
        <p id={label} className="inline-flex items-center gap-2 text-base/4.5 font-medium sm:text-sm/4">
          <HugeiconsIcon icon={BirthdayCakeIcon} className="size-4" aria-hidden="true" />
          {m.birthday_label()}
        </p>
        <div className="grid w-full grid-cols-2 gap-2 @lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)_minmax(8.5rem,1fr)]">
          <Select
            items={months}
            value={month || null}
            disabled={busy || fixed}
            onValueChange={(value) => {
              const next = (value as string | null) ?? ''
              setMonth(next)
              if (next && Number(day) > daysIn(Number(next))) setDay('')
              edited()
            }}
          >
            <span id={monthLabel} hidden>
              {m.birthday_month()}
            </span>
            <SelectTrigger
              aria-labelledby={monthLabel}
              aria-invalid={invalid}
              className="min-h-12 min-w-0 bg-background sm:min-h-12 sm:text-base @max-xs:col-span-2"
            >
              <SelectValue placeholder={m.birthday_month()} />
            </SelectTrigger>
            <SelectPopup alignItemWithTrigger={false} className="max-h-80">
              {months.map((item) => (
                <SelectItem key={item.value} value={item.value}>
                  {item.label}
                </SelectItem>
              ))}
            </SelectPopup>
          </Select>
          <Select
            // A new list for each month: a shrinking one would go back to the day it first had.
            key={month}
            items={days}
            value={day || null}
            disabled={busy || fixed}
            onValueChange={(value) => {
              setDay((value as string | null) ?? '')
              edited()
            }}
          >
            <span id={dayLabel} hidden>
              {m.birthday_day()}
            </span>
            <SelectTrigger aria-labelledby={dayLabel} aria-invalid={invalid} className="min-h-12 min-w-0 bg-background sm:min-h-12 sm:text-base">
              <SelectValue placeholder={m.birthday_day()} />
            </SelectTrigger>
            <SelectPopup alignItemWithTrigger={false} className="max-h-80">
              {days.map((item) => (
                <SelectItem key={item.value} value={item.value}>
                  {item.label}
                </SelectItem>
              ))}
            </SelectPopup>
          </Select>
          <span id={yearLabel} hidden>
            {m.birthday_year()}
          </span>
          <TextInput
            inputMode="numeric"
            dir="ltr"
            maxLength={4}
            pattern="\d{4}"
            autoComplete="bday-year"
            placeholder={m.birthday_year()}
            aria-labelledby={yearLabel}
            aria-invalid={invalid}
            value={year}
            readOnly={busy || fixed}
            onChange={(event) => {
              setYear(asciiDigits(event.target.value).replace(/\D/g, ''))
              edited()
            }}
          />
        </div>
        <p id={hint} className="text-xs text-muted-foreground">
          {m.birthday_hint()}
        </p>
        {dateError && (
          <p role="alert" className="text-xs text-destructive-foreground">
            {dateError}
          </p>
        )}
      </div>
      <label className="flex items-center gap-3 text-sm">
        <Switch checked={wish} disabled={busy} aria-labelledby={wishLabel} onCheckedChange={(checked) => {
          setWish(checked)
          edited()
        }} />
        <span id={wishLabel}>{m.birthday_wish()}</span>
      </label>
      <div className="flex flex-wrap items-center gap-3">
        <Button type="submit" disabled={busy || fixed || !changed}>
          {busy && <Spinner aria-hidden="true" />}
          {m.birthday_save()}
        </Button>
        {stored && (
          <Button type="button" variant="ghost" disabled={busy || fixed} onClick={() => void save(null)}>
            {m.birthday_remove()}
          </Button>
        )}
        <Saved>{saved && m.saved()}</Saved>
      </div>
    </Form>
  )
}
