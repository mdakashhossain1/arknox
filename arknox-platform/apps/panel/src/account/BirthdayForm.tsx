import { BirthdayCakeIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useMemo, useState, type FormEvent } from 'react'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Spinner } from '@/components/ui/spinner'
import { Switch } from '@/components/ui/switch'
import { api, ApiError, errorText, type Birthday, type User } from '../api'
import { TextInput } from '../auth/fields'
import { FormError } from '../auth/parts'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { Saved } from '../pages/Saved'
import { usePanel } from '../shell/panel'

/** Days in a month; February counts 29 so a leap-day birthday can be given without a year. */
export const daysIn = (month: number, year?: number) =>
  month === 2 ? (year === undefined || new Date(Date.UTC(year, 1, 29)).getUTCMonth() === 1 ? 29 : 28) : [4, 6, 9, 11].includes(month) ? 30 : 31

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
  const wishLabel = useId()

  const yearNumber = /^\d{4}$/.test(year) ? Number(year) : undefined
  const days = Array.from({ length: month ? daysIn(Number(month), yearNumber) : 31 }, (_, index) => ({
    value: String(index + 1),
    label: formatNumber(index + 1),
  }))
  const stored = user.birthday
  const changed =
    (stored ? `${stored.month}-${stored.day}-${stored.year ?? ''}` : '--') !== `${month}-${day}-${year}` ||
    (user.birthday_mail ?? true) !== wish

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
      <Field invalid={dateError ? true : undefined} className="w-full">
        <FieldLabel>
          <HugeiconsIcon icon={BirthdayCakeIcon} className="size-4" aria-hidden="true" />
          {m.birthday_label()}
        </FieldLabel>
        <div className="grid w-full grid-cols-[2fr_1fr_1fr] gap-2">
          <Select
            items={months}
            value={month || null}
            disabled={busy}
            onValueChange={(value) => {
              setMonth((value as string | null) ?? '')
              edited()
            }}
          >
            <span id={monthLabel} hidden>
              {m.birthday_month()}
            </span>
            <SelectTrigger aria-labelledby={monthLabel} className="bg-window sm:text-base">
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
            items={days}
            value={day || null}
            disabled={busy}
            onValueChange={(value) => {
              setDay((value as string | null) ?? '')
              edited()
            }}
          >
            <span id={dayLabel} hidden>
              {m.birthday_day()}
            </span>
            <SelectTrigger aria-labelledby={dayLabel} className="bg-window sm:text-base">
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
          <TextInput
            inputMode="numeric"
            dir="ltr"
            maxLength={4}
            pattern="\d{4}"
            autoComplete="bday-year"
            placeholder={m.birthday_year()}
            aria-label={m.birthday_year()}
            value={year}
            readOnly={busy}
            onChange={(event) => {
              setYear(event.target.value.replace(/\D/g, ''))
              edited()
            }}
          />
        </div>
        <FieldDescription>{m.birthday_hint()}</FieldDescription>
        {dateError && <FieldError match>{dateError}</FieldError>}
      </Field>
      <label className="flex items-center gap-3 text-sm">
        <Switch checked={wish} disabled={busy} aria-labelledby={wishLabel} onCheckedChange={(checked) => {
          setWish(checked)
          setSaved(false)
        }} />
        <span id={wishLabel}>{m.birthday_wish()}</span>
      </label>
      <div className="flex flex-wrap items-center gap-3">
        <Button type="submit" disabled={busy || !changed}>
          {busy && <Spinner aria-hidden="true" />}
          {m.save()}
        </Button>
        {stored && (
          <Button type="button" variant="ghost" disabled={busy} onClick={() => void save(null)}>
            {m.birthday_remove()}
          </Button>
        )}
        <Saved>{saved && m.saved()}</Saved>
      </div>
    </Form>
  )
}
