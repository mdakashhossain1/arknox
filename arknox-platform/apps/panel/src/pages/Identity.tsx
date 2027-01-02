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
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Checkbox } from '@/components/ui/checkbox'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { toastManager } from '@/components/ui/toast'
import { errorText } from '../api'
import { formatDay, formatList } from '../format'
import { DigiLockerBadge, DigiLockerMark } from '../identity/DigiLockerMark'
import { identitySource, type Identity as IdentityState, type Proof } from '../identity/source'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Page, Section } from '../shell/Page'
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
    <Page
      title={m.identity_title()}
      description={m.identity_description()}
      action={<DigiLockerBadge />}
    >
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
      description={m.identity_verified_text()}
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
      const message = errorText(cause)
      setError(message)
      toastManager.add({ title: message, type: 'error' })
    } finally {
      setBusy(false)
    }
  }

  return (
    <Section
      title={
        <>
          <DigiLockerMark />
          <span>{m.identity_consent_title()}</span>
        </>
      }
      description={m.identity_consent_text()}
    >
      {ended && (
        <Alert variant="error" role="alert">
          <HugeiconsIcon icon={AlertCircleIcon} aria-hidden="true" />
          <AlertTitle>{ended.title()}</AlertTitle>
          <AlertDescription>{ended.text()}</AlertDescription>
        </Alert>
      )}
      <ul className="flex list-disc flex-col gap-2 rounded-lg border bg-muted/30 px-8 py-4 text-sm text-muted-foreground">
        <li>{m.identity_consent_point_data()}</li>
        <li>{m.identity_consent_point_use()}</li>
        <li>{m.identity_consent_point_number()}</li>
      </ul>
      <div className="flex items-start gap-3">
        <Checkbox id="identity-consent" checked={agreed} onCheckedChange={(value) => setAgreed(value === true)} />
        <Label htmlFor="identity-consent" className="text-sm leading-relaxed font-normal">
          {m.identity_consent_check()}
        </Label>
      </div>
      {error && (
        <p role="alert" className="text-sm text-destructive-foreground">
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
