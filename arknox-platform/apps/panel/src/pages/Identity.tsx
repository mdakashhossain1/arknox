import {
  AlertCircleIcon,
  ArrowDown01Icon,
  Building06Icon,
  Car01Icon,
  CheckmarkBadge01Icon,
  CheckmarkCircle02Icon,
  Clock01Icon,
  EyeIcon,
  Globe02Icon,
  InformationCircleIcon,
  LinkSquare02Icon,
  LockPasswordIcon,
  RefreshIcon,
  RepeatIcon,
  SecurityCheckIcon,
  Tick02Icon,
  UserIdVerificationIcon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useCallback, useEffect, useState, type ReactNode } from 'react'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Checkbox } from '@/components/ui/checkbox'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Menu as MenuPrimitive } from '@base-ui/react/menu'
import { Menu, MenuItem, MenuSeparator, MenuTrigger } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { toastManager } from '@/components/ui/toast'
import { cn } from '@/lib/utils'
import { errorText } from '../api'
import identityTrustArt from '../assets/identity-trust.jpg'
import { formatDay, formatList, formatNumber } from '../format'
import { DigiLockerMark } from '../identity/DigiLockerMark'
import { identitySource, type Identity as IdentityState, type OwnDocument, type Proof } from '../identity/source'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page, Section } from '../shell/Page'
import { usePanel } from '../shell/panel'

const POLL_MS = 4000

type Method = 'digilocker' | OwnDocument

type MethodMeta = {
  id: Method
  icon: IconSvgElement
  label: () => string
  sub: () => string
  badge?: () => string
  badgeTone?: 'success' | 'secondary' | 'info'
  brief: () => string
  ready: (() => string)[]
  placeholder: string
}

const methods: MethodMeta[] = [
  {
    id: 'digilocker',
    icon: SecurityCheckIcon,
    label: m.identity_method_digilocker,
    sub: m.identity_method_digilocker_sub,
    badge: m.identity_badge_recommended,
    badgeTone: 'success',
    brief: m.identity_brief_digilocker,
    ready: [m.identity_ready_digilocker_1, m.identity_ready_digilocker_2, m.identity_ready_digilocker_3],
    placeholder: '',
  },
  {
    id: 'pan',
    icon: UserIdVerificationIcon,
    label: m.identity_doc_pan,
    sub: m.identity_method_pan_sub,
    badge: m.identity_badge_instant,
    badgeTone: 'secondary',
    brief: m.identity_brief_pan,
    ready: [m.identity_ready_pan_1, m.identity_ready_pan_2, m.identity_ready_pan_3],
    placeholder: 'ABCDE1234F',
  },
  {
    id: 'gst',
    icon: Building06Icon,
    label: m.identity_doc_gst,
    sub: m.identity_method_gst_sub,
    badge: m.identity_badge_business,
    badgeTone: 'info',
    brief: m.identity_brief_gst,
    ready: [m.identity_ready_gst_1, m.identity_ready_gst_2],
    placeholder: '22ABCDE1234F1Z5',
  },
  {
    id: 'passport',
    icon: Globe02Icon,
    label: m.identity_doc_passport,
    sub: m.identity_method_passport_sub,
    brief: m.identity_brief_passport,
    ready: [m.identity_ready_passport_1, m.identity_ready_passport_2],
    placeholder: 'A1234567',
  },
  {
    id: 'driving_licence',
    icon: Car01Icon,
    label: m.identity_doc_driving_licence,
    sub: m.identity_method_dl_sub,
    brief: m.identity_brief_dl,
    ready: [m.identity_ready_dl_1, m.identity_ready_dl_2],
    placeholder: 'MH1220200012345',
  },
  {
    id: 'voter_id',
    icon: UserIdVerificationIcon,
    label: m.identity_doc_voter_id,
    sub: m.identity_method_voter_sub,
    brief: m.identity_brief_voter,
    ready: [m.identity_ready_voter_1, m.identity_ready_voter_2],
    placeholder: 'ABC1234567',
  },
]

/** What each document asks for besides its number. */
const asks: Record<OwnDocument, { name: 'required' | 'optional' | 'none'; dob: boolean }> = {
  pan: { name: 'required', dob: true },
  gst: { name: 'none', dob: false },
  passport: { name: 'optional', dob: true },
  driving_licence: { name: 'none', dob: true },
  voter_id: { name: 'optional', dob: false },
}

const documentNames: Record<string, () => string> = {
  AADHAAR: m.identity_doc_aadhaar,
  PAN: m.identity_doc_pan,
  DRIVING_LICENSE: m.identity_doc_driving_licence,
  gst: m.identity_doc_gst,
  pan: m.identity_doc_pan,
  passport: m.identity_doc_passport,
  driving_licence: m.identity_doc_driving_licence,
  voter_id: m.identity_doc_voter_id,
}

const documentList = (documents: string[]) =>
  formatList(documents.map((name) => (documentNames[name] ? documentNames[name]() : name)))

export function Identity() {
  const { current } = usePanel()
  const load = useCallback((pid: string) => identitySource.status(pid), [])
  const { data, failed, reload, replace } = useSource(current?.pid, load)
  const waiting = data?.proof?.status === 'pending'
  const orgPid = current?.pid

  useEffect(() => {
    if (!waiting || !orgPid) return
    const timer = window.setInterval(() => {
      identitySource.status(orgPid).then(replace, () => undefined)
    }, POLL_MS)
    return () => window.clearInterval(timer)
  }, [waiting, orgPid, replace])

  return (
    <Page
      title={m.identity_title()}
      description={m.identity_description()}
      action={
        <Badge variant="success" size="lg" className="gap-1.5">
          <HugeiconsIcon icon={SecurityCheckIcon} className="size-3.5" aria-hidden="true" />
          {m.identity_badge_encrypted()}
        </Badge>
      }
    >
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="grid gap-6 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
          <Skeleton className="h-[34rem] rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-[28rem] rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data && <Body state={data} orgPid={current!.pid} onChange={replace} />}
    </Page>
  )
}

function Body({ state, orgPid, onChange }: { state: IdentityState; orgPid: string; onChange: (next: IdentityState) => void }) {
  const { proof } = state
  if (!state.available && proof?.status !== 'verified') {
    return (
      <Card>
        <EmptyState icon={SecurityCheckIcon} title={m.identity_unavailable()} description={m.identity_unavailable_text()} />
      </Card>
    )
  }
  if (proof?.status === 'verified') return <Verified proof={proof} />
  if (proof?.status === 'pending') return <Waiting proof={proof} />
  return <Consent state={state} orgPid={orgPid} onChange={onChange} />
}

function Verified({ proof }: { proof: Proof }) {
  return (
    <Section
      title={
        <>
          <HugeiconsIcon icon={CheckmarkBadge01Icon} className="size-5.5 text-success-foreground" aria-hidden="true" />
          {m.identity_verified_title()}
          <Badge variant="success" size="sm">
            {m.identity_status_verified()}
          </Badge>
        </>
      }
      description={`${m.identity_verified_text()} ${m.identity_after_reused()}`}
    >
      <dl className="grid gap-px overflow-hidden rounded-lg border bg-border sm:grid-cols-2">
        {proof.name && <Fact label={m.identity_name()}>{proof.name}</Fact>}
        {proof.maskedId && (
          <Fact label={m.identity_masked()}>
            <bdi dir="ltr" className="tabular-nums">
              {proof.maskedId}
            </bdi>
          </Fact>
        )}
        <Fact label={m.identity_documents()}>{documentList(proof.documents)}</Fact>
        {proof.validUntil && <Fact label={m.identity_valid_until()}>{formatDay(proof.validUntil)}</Fact>}
      </dl>
    </Section>
  )
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1 bg-card p-4">
      <dt className="text-xs font-medium text-muted-foreground">{label}</dt>
      <dd className="text-sm font-semibold wrap-anywhere">{children}</dd>
    </div>
  )
}

function Waiting({ proof }: { proof: Proof }) {
  return (
    <Section
      title={
        <>
          <DigiLockerMark className="size-8" />
          {m.identity_waiting_title()}
          <Badge variant="info" size="sm">
            <HugeiconsIcon icon={Clock01Icon} className="size-3.5" aria-hidden="true" />
            {m.home_tool_pending()}
          </Badge>
        </>
      }
      description={m.identity_waiting_text()}
    >
      <div role="status" className="flex flex-wrap items-center gap-3 rounded-lg border bg-muted/30 p-4">
        {proof.authorizeUrl && (
          <Button render={<a href={proof.authorizeUrl} rel="noopener noreferrer" />}>
            <HugeiconsIcon icon={LinkSquare02Icon} aria-hidden="true" />
            {m.identity_open()}
          </Button>
        )}
        {proof.sessionExpiresAt && (
          <p className="text-sm text-muted-foreground">
            {m.identity_expires({ time: new Date(proof.sessionExpiresAt).toLocaleTimeString() })}
          </p>
        )}
      </div>
    </Section>
  )
}

const endings: Record<string, { title: () => string; text: () => string }> = {
  denied: { title: m.identity_denied_title, text: m.identity_denied_text },
  expired: { title: m.identity_expired_title, text: m.identity_expired_text },
  failed: { title: m.identity_failed_title, text: m.identity_failed_text },
}

const failureReasons: Record<string, () => string> = {
  kyc_name_mismatch: m.identity_failed_name,
  kyc_record_not_valid: m.identity_failed_record,
}

function MethodIcon({ meta, size = 'md' }: { meta: MethodMeta; size?: 'sm' | 'md' }) {
  if (meta.id === 'digilocker') {
    return <DigiLockerMark className={size === 'sm' ? 'size-7' : 'size-8'} />
  }
  return (
    <span
      className={cn(
        'grid shrink-0 place-items-center rounded-lg bg-accent text-primary',
        size === 'sm' ? 'size-7' : 'size-8',
      )}
      aria-hidden="true"
    >
      <HugeiconsIcon icon={meta.icon} className="size-4" />
    </span>
  )
}

function Consent({ state, orgPid, onChange }: { state: IdentityState; orgPid: string; onChange: (next: IdentityState) => void }) {
  const [agreed, setAgreed] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const ended = state.proof ? endings[state.proof.status] : undefined
  const [method, setMethod] = useState<Method>('digilocker')
  const [number, setNumber] = useState('')
  const [holder, setHolder] = useState('')
  const [dob, setDob] = useState('')

  const selected = methods.find((item) => item.id === method) ?? methods[0]!
  const wants = method === 'digilocker' ? undefined : asks[method]
  const complete = !wants || (number.trim() !== '' && (wants.name !== 'required' || holder.trim() !== '') && (!wants.dob || dob !== ''))
  const activeStep = wants && number.trim() ? 2 : 1

  async function start() {
    setBusy(true)
    setError('')
    try {
      const proof =
        method === 'digilocker'
          ? await identitySource.start(orgPid, state.consentVersion)
          : await identitySource.check(orgPid, state.consentVersion, {
              kind: method,
              number: number.trim(),
              ...(holder.trim() && { name: holder.trim() }),
              ...(dob && { dob }),
            })
      onChange({ ...state, proof })
      if (proof.status === 'verified') {
        toastManager.add({ title: m.identity_verified_title(), type: 'success' })
      }
    } catch (cause) {
      const message = errorText(cause)
      setError(message)
      toastManager.add({ title: message, type: 'error' })
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1.55fr)_minmax(0,1fr)]">
      <Card className="overflow-hidden">
        <div className="border-b bg-muted/25 px-5 py-3.5 sm:px-6">
          <ol className="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs font-medium sm:text-sm">
            {[
              { step: 1, label: m.identity_step_select() },
              { step: 2, label: m.identity_step_details() },
              { step: 3, label: m.identity_step_verified() },
            ].map((item, idx) => {
              const isCurrent = item.step === activeStep
              const isDone = item.step < activeStep
              return (
                <li key={item.step} className="flex items-center gap-2">
                  {idx > 0 && <span aria-hidden="true" className="hidden h-px w-6 bg-border sm:inline-block" />}
                  <span
                    className={cn(
                      'grid size-6 shrink-0 place-items-center rounded-full border text-xs font-bold',
                      isDone && 'border-success bg-success text-white',
                      isCurrent && 'border-primary bg-primary text-primary-foreground',
                      !isDone && !isCurrent && 'border-border bg-background text-muted-foreground',
                    )}
                  >
                    {isDone ? <HugeiconsIcon icon={Tick02Icon} className="size-3.5" aria-hidden="true" /> : formatNumber(item.step)}
                  </span>
                  <span className={cn(isCurrent ? 'font-semibold text-foreground' : 'text-muted-foreground')}>
                    {item.label}
                  </span>
                </li>
              )
            })}
          </ol>
        </div>

        <div className="flex flex-col gap-5 p-5 sm:p-6">
          {ended && (
            <Alert variant="error" role="alert">
              <HugeiconsIcon icon={AlertCircleIcon} aria-hidden="true" />
              <AlertTitle>{ended.title()}</AlertTitle>
              <AlertDescription>{(state.proof?.errorCode && failureReasons[state.proof.errorCode]?.()) || ended.text()}</AlertDescription>
            </Alert>
          )}

          <div className="flex flex-col gap-2">
            <Label htmlFor="identity-method-select" className="flex items-center gap-2 text-sm font-semibold">
              <HugeiconsIcon icon={SecurityCheckIcon} className="size-4.5 text-primary" aria-hidden="true" />
              {m.identity_select_label()}
            </Label>
            <Menu>
              <MenuTrigger
                id="identity-method-select"
                className="flex min-h-14 w-full cursor-pointer items-center gap-3 rounded-xl border bg-background px-3.5 py-2.5 text-start outline-none transition-colors hover:border-foreground/25 hover:bg-muted/30 focus-visible:ring-2 focus-visible:ring-ring data-popup-open:border-primary/60 data-popup-open:ring-2 data-popup-open:ring-primary/20"
              >
                <MethodIcon meta={selected} />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="flex flex-wrap items-center gap-2">
                    <span className="text-sm font-semibold text-foreground">{selected.label()}</span>
                    {selected.badge && (
                      <Badge variant={selected.badgeTone ?? 'secondary'} size="sm">
                        {selected.badge()}
                      </Badge>
                    )}
                  </span>
                  <span className="truncate text-xs font-normal text-muted-foreground">{selected.sub()}</span>
                </span>
                <HugeiconsIcon
                  icon={ArrowDown01Icon}
                  className="size-4 shrink-0 text-muted-foreground transition-transform in-data-popup-open:rotate-180 in-data-popup-open:text-primary"
                  aria-hidden="true"
                />
              </MenuTrigger>
              <MenuPrimitive.Portal>
                <MenuPrimitive.Positioner
                  side="bottom"
                  align="start"
                  sideOffset={6}
                  collisionAvoidance={{ side: 'none' }}
                  className="z-50"
                >
                  <MenuPrimitive.Popup
                    className="relative flex w-(--anchor-width) max-w-[calc(100vw-2rem)] origin-top flex-col overflow-hidden rounded-xl border bg-popover p-1.5 text-popover-foreground shadow-xl/10 outline-none"
                  >
                    {methods.map((option) => {
                      const active = option.id === method
                      return (
                        <MenuItem
                          key={option.id}
                          onClick={() => {
                            setMethod(option.id)
                            setError('')
                          }}
                          className={cn(
                            'cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2',
                            active && 'bg-accent/70 data-highlighted:bg-accent',
                          )}
                        >
                          <MethodIcon meta={option} size="sm" />
                          <span className="flex min-w-0 flex-1 flex-col">
                            <span className="flex flex-wrap items-center gap-2">
                              <span className="text-sm font-semibold text-foreground">{option.label()}</span>
                              {option.badge && (
                                <Badge variant={option.badgeTone ?? 'secondary'} size="sm">
                                  {option.badge()}
                                </Badge>
                              )}
                            </span>
                            <span className="text-xs font-normal text-muted-foreground">{option.sub()}</span>
                          </span>
                          {active && (
                            <HugeiconsIcon
                              icon={Tick02Icon}
                              className="size-4.5 shrink-0 text-primary"
                              strokeWidth={2.5}
                              aria-hidden="true"
                            />
                          )}
                        </MenuItem>
                      )
                    })}
                    <MenuSeparator />
                    <div className="px-2.5 py-1.5 text-xs text-muted-foreground">
                      {m.identity_dropdown_footer()}
                    </div>
                  </MenuPrimitive.Popup>
                </MenuPrimitive.Positioner>
              </MenuPrimitive.Portal>
            </Menu>
          </div>

          <div
            className={cn(
              'flex items-start gap-3 rounded-xl border p-3.5 text-sm',
              method === 'digilocker'
                ? 'border-indigo-200 bg-indigo-50/70 text-indigo-950 dark:border-indigo-500/30 dark:bg-indigo-950/30 dark:text-indigo-100'
                : 'border-info/25 bg-info/6 text-foreground',
            )}
          >
            <HugeiconsIcon
              icon={InformationCircleIcon}
              className={cn('mt-0.5 size-4.5 shrink-0', method === 'digilocker' ? 'text-indigo-600 dark:text-indigo-400' : 'text-info-foreground')}
              aria-hidden="true"
            />
            <div className="flex min-w-0 flex-col gap-0.5">
              <p className="font-semibold">{m.identity_brief_title({ document: selected.label() })}</p>
              <p className="text-xs leading-relaxed opacity-85 sm:text-sm">{selected.brief()}</p>
            </div>
          </div>

          {wants && (
            <div className="grid gap-4 sm:grid-cols-2">
              <div className={cn('flex flex-col gap-1.5', !wants.dob && wants.name === 'none' && 'sm:col-span-2')}>
                <Label htmlFor="identity-number">{m.identity_field_number()}</Label>
                <Input
                  id="identity-number"
                  value={number}
                  onChange={(event) => setNumber(event.target.value)}
                  placeholder={selected.placeholder}
                  autoComplete="off"
                  dir="ltr"
                  className="font-mono uppercase"
                />
              </div>
              {wants.dob && (
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="identity-dob">{m.identity_field_dob()}</Label>
                  <Input
                    id="identity-dob"
                    type="date"
                    value={dob}
                    onChange={(event) => setDob(event.target.value)}
                    autoComplete="off"
                  />
                </div>
              )}
              {wants.name !== 'none' && (
                <div className="flex flex-col gap-1.5 sm:col-span-2">
                  <Label htmlFor="identity-holder">
                    {wants.name === 'optional' ? m.identity_field_name_optional() : m.identity_field_name()}
                  </Label>
                  <Input
                    id="identity-holder"
                    value={holder}
                    onChange={(event) => setHolder(event.target.value)}
                    autoComplete="off"
                  />
                </div>
              )}
            </div>
          )}

          <div className="flex flex-col gap-2.5 rounded-xl border bg-muted/30 p-4">
            <p className="flex items-center gap-2 text-xs font-semibold tracking-wide text-foreground uppercase">
              <HugeiconsIcon icon={LockPasswordIcon} className="size-4 text-muted-foreground" aria-hidden="true" />
              {m.identity_privacy_title()}
            </p>
            <ul className="flex flex-col gap-1.5 text-xs text-muted-foreground sm:text-sm">
              {[m.identity_privacy_no_files(), m.identity_privacy_no_aadhaar(), m.identity_privacy_encrypted()].map((point) => (
                <li key={point} className="flex items-start gap-2">
                  <HugeiconsIcon icon={Tick02Icon} className="mt-0.5 size-4 shrink-0 text-success-foreground" strokeWidth={2.5} aria-hidden="true" />
                  <span>{point}</span>
                </li>
              ))}
            </ul>
          </div>

          <div className="flex items-start gap-3">
            <Checkbox id="identity-consent" checked={agreed} onCheckedChange={(value) => setAgreed(value === true)} />
            <Label htmlFor="identity-consent" className="text-xs leading-relaxed font-normal text-foreground sm:text-sm">
              {m.identity_consent_check()}
            </Label>
          </div>

          {error && (
            <p role="alert" className="text-sm font-medium text-destructive-foreground">
              {error}
            </p>
          )}

          <Button size="lg" className="w-full font-semibold" disabled={!agreed || !complete} loading={busy} onClick={() => void start()}>
            <HugeiconsIcon icon={ended ? RefreshIcon : SecurityCheckIcon} aria-hidden="true" />
            {ended ? m.identity_try_again() : method === 'digilocker' ? m.identity_start() : `${m.identity_verify_document()} · ${selected.label()}`}
          </Button>
        </div>
      </Card>

      <Card className="overflow-hidden">
        <div className="border-b bg-[#f2f5fb] p-2.5 dark:bg-muted/30">
          <img
            src={identityTrustArt}
            alt=""
            className="aspect-[16/10] w-full rounded-lg object-cover dark:brightness-90 dark:opacity-90"
          />
        </div>
        <div className="flex flex-col gap-5 p-5 sm:p-6">
          <div className="flex flex-col gap-2.5">
            <h2 className="text-sm font-semibold text-foreground">{m.identity_ready_title()}</h2>
            <ul className="flex flex-col gap-2 text-xs text-muted-foreground sm:text-sm">
              {selected.ready.map((item) => (
                <li key={item()} className="flex items-start gap-2.5">
                  <HugeiconsIcon icon={CheckmarkCircle02Icon} className="mt-0.5 size-4 shrink-0 text-success-foreground" aria-hidden="true" />
                  <span>{item()}</span>
                </li>
              ))}
            </ul>
          </div>

          <div className="border-t pt-4">
            <h2 className="mb-3 text-sm font-semibold text-foreground">{m.identity_security_title()}</h2>
            <div className="grid grid-cols-2 gap-2">
              <SecurityPill icon={LockPasswordIcon} label={m.identity_security_encrypted()} />
              <SecurityPill icon={EyeIcon} label={m.identity_security_no_files()} />
              <SecurityPill icon={SecurityCheckIcon} label={m.identity_security_consent()} />
              <SecurityPill icon={RepeatIcon} label={m.identity_security_once()} />
            </div>
          </div>

          {method !== 'digilocker' && (
            <button
              type="button"
              onClick={() => {
                setMethod('digilocker')
                setError('')
              }}
              className="cursor-pointer border-t pt-3.5 text-center text-xs font-medium text-muted-foreground transition-colors hover:text-primary"
            >
              {m.identity_prefer_digilocker()}
            </button>
          )}
        </div>
      </Card>
    </div>
  )
}

function SecurityPill({ icon, label }: { icon: IconSvgElement; label: string }) {
  return (
    <div className="flex items-center gap-2 rounded-lg border bg-muted/35 px-2.5 py-2 text-xs font-medium text-foreground">
      <HugeiconsIcon icon={icon} className="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
      <span className="truncate">{label}</span>
    </div>
  )
}
