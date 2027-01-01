import { Add01Icon, SecurityCheckIcon, ViewIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Dialog, DialogClose, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Skeleton } from '@/components/ui/skeleton'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { SelectField } from '../../components/SelectField'
import { EmptyState, LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { checkKinds, kycApi, type CheckKind, type Evidence, type KycStatus, type Verification } from '../../data/kyc'
import { formatDateTime, formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

const kindLabel: Record<Verification['kind'], () => string> = {
  digilocker: m.kyc_kind_digilocker,
  gst: m.kyc_kind_gst,
  pan: m.kyc_kind_pan,
  passport: m.kyc_kind_passport,
  driving_licence: m.kyc_kind_driving_licence,
  voter_id: m.kyc_kind_voter_id,
  cin: m.kyc_kind_cin,
  pan_gstin: m.kyc_kind_pan_gstin,
}

const numberLabel: Record<CheckKind, () => string> = {
  gst: m.kyc_number_gst,
  pan: m.kyc_number_pan,
  passport: m.kyc_number_passport,
  driving_licence: m.kyc_number_driving_licence,
  voter_id: m.kyc_number_voter_id,
  cin: m.kyc_number_cin,
  pan_gstin: m.kyc_number_pan,
}

const needsName: Record<CheckKind, 'required' | 'optional' | 'no'> = {
  gst: 'no',
  pan: 'required',
  passport: 'optional',
  driving_licence: 'no',
  voter_id: 'optional',
  cin: 'no',
  pan_gstin: 'no',
}

const needsBirth = (kind: CheckKind) => kind === 'pan' || kind === 'passport' || kind === 'driving_licence'

const statusLabel: Record<KycStatus, () => string> = {
  pending: m.kyc_status_pending,
  verified: m.kyc_status_verified,
  failed: m.kyc_status_failed,
  expired: m.kyc_status_expired,
  denied: m.kyc_status_denied,
}

const statusVariant = { pending: 'info', verified: 'success', failed: 'error', expired: 'warning', denied: 'warning' } as const

export function ClientKyc({ pid, canRun }: { pid: string; canRun: boolean }) {
  const { data, error, reload } = useLoad(() => kycApi.client(pid), `kyc-${pid}`)
  const [running, setRunning] = useState(false)
  const [viewing, setViewing] = useState<string>()

  if (error) {
    return (
      <Card>
        <LoadFailure error={error} onRetry={reload} />
      </Card>
    )
  }
  if (!data) return <Skeleton className="h-40 rounded-2xl" />

  const run = canRun && data.available && (
    <Button onClick={() => setRunning(true)}>
      <Icon icon={Add01Icon} />
      {m.kyc_run_check()}
    </Button>
  )

  return (
    <>
      {!data.available && (
        <p role="status" className="rounded-lg bg-muted px-4 py-3 text-sm text-muted-foreground">
          {m.kyc_not_available()}
        </p>
      )}
      {data.verifications.length === 0 ? (
        <Card>
          <EmptyState icon={SecurityCheckIcon} title={m.kyc_empty()} description={m.kyc_empty_hint()}>
            {run}
          </EmptyState>
        </Card>
      ) : (
        <div className="flex flex-col gap-3">
          {run && <div className="flex justify-end">{run}</div>}
          <Card>
            <ul className="divide-y">
              {data.verifications.map((row) => (
                <li key={row.pid} className="flex flex-wrap items-center justify-between gap-2 px-5 py-3">
                  <span className="flex min-w-0 flex-col">
                    <span className="font-semibold">{kindLabel[row.kind]()}</span>
                    <span className="text-sm text-muted-foreground">
                      {row.subject && <bdi dir="ltr">{row.subject} · </bdi>}
                      {row.byStaff ? row.byName : m.kyc_by_client()} · {formatDateTime(row.createdAt)}
                    </span>
                  </span>
                  <span className="flex flex-wrap items-center gap-3 text-sm">
                    {row.costMinor > 0 && <bdi className="tabular-nums">{formatMoney(row.costMinor, row.currency)}</bdi>}
                    <Badge variant={statusVariant[row.status]}>{statusLabel[row.status]()}</Badge>
                    {canRun && row.status !== 'pending' && (
                      <Button variant="outline" size="sm" onClick={() => setViewing(row.pid)}>
                        <Icon icon={ViewIcon} />
                        {m.kyc_show()}
                      </Button>
                    )}
                  </span>
                </li>
              ))}
            </ul>
          </Card>
        </div>
      )}
      {running && <RunDialog pid={pid} onClose={() => setRunning(false)} onDone={reload} />}
      {viewing && <EvidenceDialog pid={viewing} onClose={() => setViewing(undefined)} />}
    </>
  )
}

function RunDialog({ pid, onClose, onDone }: { pid: string; onClose: () => void; onDone: () => void }) {
  const [kind, setKind] = useState<CheckKind>('gst')
  const [number, setNumber] = useState('')
  const [name, setName] = useState('')
  const [dob, setDob] = useState('')
  const nameRule = needsName[kind]

  return (
    <FormDialog
      title={m.kyc_run_check()}
      description={m.kyc_run_hint()}
      submitLabel={m.kyc_run()}
      done={m.kyc_run_done()}
      blocked={!number.trim() || (nameRule === 'required' && !name.trim()) || (needsBirth(kind) && !dob)}
      onClose={onClose}
      onSubmit={async () => {
        try {
          await kycApi.runCheck(pid, {
            kind,
            number: number.trim(),
            name: nameRule === 'no' ? undefined : name.trim() || undefined,
            dob: needsBirth(kind) ? dob : undefined,
          })
        } finally {
          onDone()
        }
      }}
    >
      <SelectField
        name="kind"
        label={m.kyc_check()}
        value={kind}
        items={checkKinds.map((value) => ({ value, label: kindLabel[value]() }))}
        onValueChange={setKind}
      />
      <TextField name="number" label={numberLabel[kind]()} dir="ltr" required autoComplete="off" value={number} onValueChange={setNumber} />
      {nameRule !== 'no' && (
        <TextField name="name" label={m.kyc_name()} required={nameRule === 'required'} autoComplete="off" value={name} onValueChange={setName} />
      )}
      {needsBirth(kind) && <TextField name="dob" label={m.kyc_dob()} type="date" dir="ltr" required value={dob} onValueChange={setDob} />}
    </FormDialog>
  )
}

function EvidenceDialog({ pid, onClose }: { pid: string; onClose: () => void }) {
  const { data, error, reload } = useLoad(() => kycApi.evidence(pid), `kyc-evidence-${pid}`)

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-3xl">
        <DialogHeader>
          <DialogTitle>{data ? kindLabel[data.kind]() : m.kyc_show()}</DialogTitle>
        </DialogHeader>
        <DialogPanel className="flex flex-col gap-4">
          {error && <LoadFailure error={error} onRetry={reload} />}
          {!data && !error && <Skeleton className="h-40 rounded-xl" />}
          {data && <Result evidence={data} />}
        </DialogPanel>
        <DialogFooter>
          <DialogClose render={<Button variant="ghost" />}>{m.close()}</DialogClose>
        </DialogFooter>
      </DialogPopup>
    </Dialog>
  )
}

function Result({ evidence }: { evidence: Evidence }) {
  return (
    <>
      <p className="text-sm text-muted-foreground">{m.kyc_evidence_logged()}</p>
      {evidence.result === undefined ? (
        <p>{m.kyc_no_result()}</p>
      ) : (
        <pre dir="ltr" className="max-h-96 overflow-auto rounded-lg bg-muted p-4 text-xs whitespace-pre-wrap">
          {JSON.stringify(evidence.result, null, 2)}
        </pre>
      )}
    </>
  )
}
