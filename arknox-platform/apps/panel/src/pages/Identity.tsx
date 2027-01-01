import {
  AlertCircleIcon,
  CheckmarkBadge01Icon,
  Clock01Icon,
  LinkSquare02Icon,
  RefreshIcon,
  SecurityCheckIcon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useEffect, useState, type ReactNode } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { errorText } from '../api'
import { formatDay, formatList } from '../format'
import { identitySource, type Identity as IdentityState, type Proof } from '../identity/source'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page, Section, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'

const POLL_MS = 4000

const documentNames: Record<string, () => string> = {
  AADHAAR: m.identity_doc_aadhaar,
  PAN: m.identity_doc_pan,
  DRIVING_LICENSE: m.identity_doc_driving_licence,
}

export const documentList = (documents: string[]) =>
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
    <Page title={m.identity_title()} description={m.identity_description()}>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && <Skeleton className="h-64 rounded-xl motion-reduce:animate-none" role="status" aria-label={m.loading()} />}
      {data && <Body state={data} orgPid={current!.pid} onChange={replace} />}
    </Page>
  )
}

function Body({ state, orgPid, onChange }: { state: IdentityState; orgPid: string; onChange: (next: IdentityState) => void }) {
  const { proof } = state
  if (!state.available && proof?.status !== 'verified') {
    return (
      <div className={surface}>
        <EmptyState icon={SecurityCheckIcon} title={m.identity_unavailable()} description={m.identity_unavailable_text()} />
      </div>
    )
  }
  if (proof?.status === 'verified') return <Verified proof={proof} />
  if (proof?.status === 'pending') return <Waiting proof={proof} />
  return <Consent state={state} orgPid={orgPid} onChange={onChange} />
}

function Verified({ proof }: { proof: Proof }) {
  return (
    <Section title={<><HugeiconsIcon icon={CheckmarkBadge01Icon} className="size-6 text-success-foreground" aria-hidden="true" />{m.identity_verified_title()}</>} description={m.identity_verified_text()}>
      <dl className="grid gap-4 sm:grid-cols-2">
        {proof.name && <Fact label={m.identity_name()}>{proof.name}</Fact>}
        {proof.maskedId && (
          <Fact label={m.identity_masked()}>
            <bdi dir="ltr">{proof.maskedId}</bdi>
          </Fact>
        )}
        <Fact label={m.identity_documents()}>{documentList(proof.documents)}</Fact>
        {proof.validUntil && <Fact label={m.identity_valid_until()}>{formatDay(proof.validUntil)}</Fact>}
      </dl>
      <Badge variant="success" className="self-start">
        {m.identity_status_verified()}
      </Badge>
    </Section>
  )
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <dt className="text-sm text-muted-foreground">{label}</dt>
      <dd className="font-semibold wrap-anywhere">{children}</dd>
    </div>
  )
}

function Waiting({ proof }: { proof: Proof }) {
  return (
    <Section title={<><HugeiconsIcon icon={Clock01Icon} className="size-6" aria-hidden="true" />{m.identity_waiting_title()}</>} description={m.identity_waiting_text()}>
      <div role="status" className="flex flex-wrap items-center gap-3">
        {proof.authorizeUrl && (
          <Button render={<a href={proof.authorizeUrl} rel="noopener noreferrer" />}>
            <HugeiconsIcon icon={LinkSquare02Icon} aria-hidden="true" />
            {m.identity_open()}
          </Button>
        )}
        {proof.sessionExpiresAt && <p className="text-sm text-muted-foreground">{m.identity_expires({ time: new Date(proof.sessionExpiresAt).toLocaleTimeString() })}</p>}
      </div>
    </Section>
  )
}

const endings: Record<string, { title: () => string; text: () => string }> = {
  denied: { title: m.identity_denied_title, text: m.identity_denied_text },
  expired: { title: m.identity_expired_title, text: m.identity_expired_text },
  failed: { title: m.identity_failed_title, text: m.identity_failed_text },
}

function Consent({ state, orgPid, onChange }: { state: IdentityState; orgPid: string; onChange: (next: IdentityState) => void }) {
  const [agreed, setAgreed] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const ended = state.proof ? endings[state.proof.status] : undefined

  async function start() {
    setBusy(true)
    setError('')
    try {
      const proof = await identitySource.start(orgPid, state.consentVersion)
      onChange({ ...state, proof })
    } catch (cause) {
      setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Section title={m.identity_consent_title()} description={m.identity_consent_text()}>
      {ended && (
        <div role="alert" className="flex items-start gap-3 rounded-lg bg-stage px-4 py-3">
          <HugeiconsIcon icon={AlertCircleIcon} className="mt-0.5 size-5 shrink-0 text-destructive-foreground" aria-hidden="true" />
          <div className="flex flex-col gap-1">
            <p className="font-semibold">{ended.title()}</p>
            <p className="text-sm text-muted-foreground">{ended.text()}</p>
          </div>
        </div>
      )}
      <ul className="flex list-disc flex-col gap-1.5 ps-5 text-muted-foreground">
        <li>{m.identity_consent_point_data()}</li>
        <li>{m.identity_consent_point_use()}</li>
        <li>{m.identity_consent_point_number()}</li>
      </ul>
      <div className="flex items-start gap-3">
        <Checkbox id="identity-consent" checked={agreed} onCheckedChange={(value) => setAgreed(value === true)} />
        <Label htmlFor="identity-consent" className="font-normal">
          {m.identity_consent_check()}
        </Label>
      </div>
      {error && (
        <p role="alert" className="text-destructive-foreground">
          {error}
        </p>
      )}
      <Button className="self-start" disabled={!agreed} loading={busy} onClick={() => void start()}>
        <HugeiconsIcon icon={ended ? RefreshIcon : SecurityCheckIcon} aria-hidden="true" />
        {ended ? m.identity_try_again() : m.identity_start()}
      </Button>
    </Section>
  )
}
