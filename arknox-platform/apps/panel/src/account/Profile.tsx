import { Call02Icon, Delete02Icon, ImageUpload01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useId, useMemo, useRef, useState, type FormEvent } from 'react'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, type User } from '../api'
import { TextInput } from '../auth/fields'
import { FormError } from '../auth/parts'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { NameField } from '../shell/NameField'
import { usePanel } from '../shell/panel'
import { normalizeName } from '../useSubmit'
import { Saved } from '../pages/Saved'
import { AvatarImage } from './AvatarImage'
import { useIdentityLocked } from '../identity/useLocked'
import { BirthdayForm } from './BirthdayForm'
import { VerifyPhone } from './VerifyPhone'
import { AvatarError, preparePhoto, saveAvatar } from './avatar'
import { browserCountry, callingCode, countryOptions, nationalPart, phoneDigits, toE164 } from './phone'

/** What the server checks: digits in the E.164 range, the calling code counted. */
const phoneInvalid = () => m.phone_invalid({ min: formatNumber(phoneDigits.min), max: formatNumber(phoneDigits.max) })

export function Profile() {
  return (
    <div className="flex flex-col gap-6">
      <Photo />
      <Details />
      <div className="border-t pt-6">
        <BirthdayForm />
      </div>
    </div>
  )
}

/** The photo saves as soon as a file is chosen, apart from the form's Save. */
function Photo() {
  const { user, setUser, avatarUrl, reloadAvatar } = usePanel()
  const input = useRef<HTMLInputElement>(null)
  const [busy, setBusy] = useState<'upload' | 'remove'>()
  const [error, setError] = useState('')
  const [done, setDone] = useState('')

  async function run(kind: 'upload' | 'remove', file?: File) {
    setBusy(kind)
    setError('')
    setDone('')
    try {
      const photo = file ? await preparePhoto(file) : null
      const updated = await saveAvatar(photo)
      setUser(updated)
      if (photo) reloadAvatar()
      setDone(photo ? m.avatar_saved() : m.avatar_removed())
    } catch (cause) {
      setError(cause instanceof AvatarError ? cause.message : errorText(cause))
    } finally {
      setBusy(undefined)
      if (input.current) input.current.value = ''
    }
  }

  return (
    <div role="group" aria-label={m.avatar_label()} className="flex items-start gap-4">
      <AvatarImage name={user.name} url={avatarUrl} className="size-16 text-2xl" />
      <div className="flex min-w-0 flex-col gap-2">
        <div className="flex flex-wrap gap-2">
          <input
            ref={input}
            type="file"
            accept="image/png,image/jpeg"
            className="sr-only"
            tabIndex={-1}
            // The visible button opens it; screen readers hear that button only.
            aria-hidden="true"
            data-testid="avatar-input"
            onChange={(event) => {
              const file = event.target.files?.[0]
              if (file) void run('upload', file)
            }}
          />
          <Button variant="outline" disabled={!!busy} onClick={() => input.current?.click()}>
            {busy === 'upload' ? <Spinner aria-hidden="true" /> : <HugeiconsIcon icon={ImageUpload01Icon} aria-hidden="true" />}
            {m.avatar_upload()}
          </Button>
          {user.has_avatar && (
            <Button variant="ghost" disabled={!!busy} onClick={() => void run('remove')}>
              {busy === 'remove' ? <Spinner aria-hidden="true" /> : <HugeiconsIcon icon={Delete02Icon} aria-hidden="true" />}
              {m.avatar_remove()}
            </Button>
          )}
        </div>
        <p className="text-xs text-muted-foreground">{m.avatar_hint()}</p>
        <span className="sr-only" role="status">
          {busy === 'upload' ? m.avatar_uploading() : ''}
        </span>
        {error && (
          <p role="alert" className="text-sm text-destructive-foreground">
            {error}
          </p>
        )}
        <Saved>{done}</Saved>
      </div>
    </div>
  )
}

function Details() {
  const { user, setUser } = usePanel()
  const locked = useIdentityLocked()
  const phoneLocked = locked && user.phone_verified
  const locale = getLocale()
  const countries = useMemo(() => countryOptions(locale), [locale])
  const [name, setName] = useState(user.name)
  const [country, setCountry] = useState<string | undefined>(user.phone_country ?? browserCountry())
  const [phone, setPhone] = useState(nationalPart(user.phone, user.phone_country))
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [phoneError, setPhoneError] = useState('')
  const [saved, setSaved] = useState(false)

  const typed = toE164(country, phone)
  const storedPhone = user.phone ?? ''
  const changed =
    normalizeName(name) !== user.name ||
    (typed === '' ? storedPhone !== '' : typed !== storedPhone || (country ?? null) !== (user.phone_country ?? null))

  function edited() {
    setSaved(false)
    setPhoneError('')
  }

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setError('')
    if (typed === null) {
      setPhoneError(country ? phoneInvalid() : m.phone_country_missing())
      return
    }
    setBusy(true)
    setSaved(false)
    try {
      const updated = await api<User>('/auth/current', 'PATCH', {
        name: normalizeName(name),
        phone: typed,
        phone_country: typed ? country : null,
      })
      setUser(updated)
      setName(updated.name)
      setPhone(nationalPart(updated.phone, updated.phone_country))
      if (updated.phone_country) setCountry(updated.phone_country)
      setSaved(true)
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'phone_invalid') setPhoneError(phoneInvalid())
      else if (cause instanceof ApiError && cause.code === 'phone_country') setPhoneError(m.phone_country_missing())
      else setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  const code = country && callingCode(country)
  const countryLabel = useId()

  return (
    <Form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <FormError error={error} />
      {locked && <p className="text-sm text-muted-foreground">{m.identity_locked_note()}</p>}
      <NameField
        label={m.field_name()}
        autoComplete="name"
        pattern="[^<>]*"
        value={name}
        readOnly={busy || locked}
        onChange={(event) => {
          setName(event.target.value)
          setSaved(false)
        }}
      />
      <Field>
        <FieldLabel>{m.field_email()}</FieldLabel>
        <TextInput type="email" dir="ltr" value={user.email} readOnly />
        <FieldDescription>{m.email_fixed()}</FieldDescription>
      </Field>
      <Field name="phone" invalid={phoneError ? true : undefined} className="w-full">
        <FieldLabel>
          <HugeiconsIcon icon={Call02Icon} className="size-4" aria-hidden="true" />
          {m.field_phone()}
        </FieldLabel>
        <div className="flex w-full gap-2">
          <Select
            items={countries}
            value={country ?? null}
            disabled={busy || phoneLocked}
            onValueChange={(value) => {
              setCountry((value as string | null) ?? undefined)
              edited()
            }}
          >
            <span id={countryLabel} hidden>
              {m.phone_country()}
            </span>
            <SelectTrigger aria-labelledby={countryLabel} className="w-auto min-w-28 shrink-0 bg-background sm:text-base">
              <SelectValue placeholder={m.phone_country_placeholder()}>
                {(value: string | null) => {
                  const dial = value && callingCode(value)
                  return dial ? <bdi dir="ltr">{`${value} +${dial}`}</bdi> : m.phone_country_placeholder()
                }}
              </SelectValue>
            </SelectTrigger>
            <SelectPopup alignItemWithTrigger={false} className="max-h-80">
              {countries.map(({ value, label, code: dial }) => (
                <SelectItem key={value} value={value} label={label}>
                  <span className="flex justify-between gap-4">
                    <span>{label}</span>
                    <bdi dir="ltr" className="text-muted-foreground">{`+${dial}`}</bdi>
                  </span>
                </SelectItem>
              ))}
            </SelectPopup>
          </Select>
          <div className="min-w-0 flex-1">
            <TextInput
              type="tel"
              dir="ltr"
              inputMode="tel"
              autoComplete="tel-national"
              maxLength={24}
              aria-label={code ? `${m.field_phone()} (+${code})` : m.field_phone()}
              value={phone}
              readOnly={busy || phoneLocked}
              onChange={(event) => {
                setPhone(event.target.value)
                edited()
              }}
            />
          </div>
        </div>
        <FieldDescription>{m.phone_hint()}</FieldDescription>
        {phoneError && <FieldError match>{phoneError}</FieldError>}
        <VerifyPhone saved={typed === storedPhone && (country ?? null) === (user.phone_country ?? null)} />
      </Field>
      <div className="flex flex-wrap items-center gap-3">
        <Button type="submit" disabled={busy || !changed}>
          {busy && <Spinner aria-hidden="true" />}
          {m.save()}
        </Button>
        <Saved>{saved && m.saved()}</Saved>
      </div>
    </Form>
  )
}
