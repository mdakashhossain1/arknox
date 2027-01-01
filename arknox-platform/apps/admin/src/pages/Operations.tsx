import { Alert02Icon, CheckmarkCircle02Icon, Copy01Icon, InformationCircleIcon, RefreshIcon, ServerStack01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useEffect, useState, type ReactNode } from 'react'
import { Link, useSearchParams } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetPanel, SheetPopup, SheetTitle } from '@/components/ui/sheet'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../auth/AuthLayout'
import { useSubmit } from '../auth/useSubmit'
import { DataTable } from '../components/DataTable'
import { FilterSelect } from '../components/FilterSelect'
import { FormDialog } from '../components/FormDialog'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { EmptyState, LoadFailure } from '../components/states'
import { ApiError, api, jobStatuses, retryLimit, scheduleNames, type Job, type JobStatus, type ScheduleName, type ScheduleRun } from '../data'
import { copyText } from '../copyText'
import { errorMessage } from '../errorMessage'
import { formatDateTime, formatNumber, formatRelative } from '../format'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { useStaff } from '../session'
import { useLoad } from '../useLoad'
import { usePageTitle } from '../usePageTitle'
import { NotFound } from './NotFound'

/** Every `Kind` of `api/src/jobs/mod.rs`. */
const kindLabel: Record<string, () => string> = {
  'billing.autopay': m.job_kind_billing_autopay,
  'jobs.cleanup': m.job_kind_jobs_cleanup,
  'mail.account_verify': m.job_kind_mail_account_verify,
  'mail.account_reset': m.job_kind_mail_account_reset,
  'mail.staff_link': m.job_kind_mail_staff_link,
  'mail.staff_code_locked': m.job_kind_mail_staff_code_locked,
  'mail.quotation': m.job_kind_mail_quotation,
  'mail.quotation_code': m.job_kind_mail_quotation_code,
  'mail.quotation_accepted': m.job_kind_mail_quotation_accepted,
  'mail.project_notice': m.job_kind_mail_project_notice,
  'mail.bank_transfer': m.job_kind_mail_bank_transfer,
  'billing.reminders': m.job_kind_billing_reminders,
  'mail.payment_reminder': m.job_kind_mail_payment_reminder,
  'mail.account_code': m.job_kind_mail_account_code,
  birthdays: m.job_kind_birthdays,
  'mail.birthday': m.job_kind_mail_birthday,
  'sms.phone_code': m.job_kind_sms_phone_code,
  'billing.services': m.job_kind_billing_services,
  'hosting.bills': m.job_kind_hosting_bills,
  'hosting.mark_paid': m.job_kind_hosting_mark_paid,
  'hosting.reconcile': m.job_kind_hosting_reconcile,
  'kyc.reconcile': m.job_kind_kyc_reconcile,
  'mail.store_order': m.job_kind_mail_store_order,
  'mail.organization_invitation': m.job_kind_mail_organization_invitation,
  'activity.due': m.job_kind_activity_due,
  'activity.archive': m.job_kind_activity_archive,
  'activity.delete': m.job_kind_activity_delete,
  'mail.new_country': m.job_kind_mail_new_country,
  'mail.contact_message': m.job_kind_mail_contact_message,
}
/** A kind this screen does not know yet is named plainly, never by its code. */
const jobKindLabel = (kind: string) => (kindLabel[kind] ?? m.job_kind_other)()

const statusLabel: Record<JobStatus, () => string> = {
  failed: m.job_status_failed,
  queued: m.job_status_queued,
  running: m.job_status_running,
  done: m.job_status_done,
}
const statusVariant = { failed: 'error', queued: 'secondary', running: 'info', done: 'success' } as const
const emptyTitle: Record<JobStatus, () => string> = {
  failed: m.jobs_empty_failed,
  queued: m.jobs_empty_queued,
  running: m.jobs_empty_running,
  done: m.jobs_empty_done,
}
/** The fixed codes the API stores as a job's last error, said in words. Anything else is shown as it came, under a
 * "Technical detail" label. */
const jobErrorText: Record<string, () => string> = {
  abandoned: m.job_error_abandoned,
  unknown_kind: m.job_error_unknown_kind,
  superseded: m.job_error_superseded,
  mail_send_failed: m.job_error_mail_send_failed,
  mail_payload_invalid: m.job_error_mail_payload_invalid,
  job_args_invalid: m.job_error_job_args_invalid,
  job_failed: m.job_error_job_failed,
  month_busy: m.job_error_month_busy,
  storage_failed: m.job_error_storage_failed,
  archive_check_failed: m.job_error_archive_check_failed,
}
/** The API answers `invalid_request` past this page. */
const MAX_PAGE = 10_000

const scheduleLabel: Record<ScheduleName, () => string> = { daily: m.schedule_daily, monthly: m.schedule_monthly, sweep: m.schedule_sweep }
const scheduleCadence: Record<ScheduleName, () => string> = {
  daily: m.schedule_daily_cadence,
  monthly: m.schedule_monthly_cadence,
  sweep: m.schedule_sweep_cadence,
}

export function Operations() {
  const staff = useStaff()
  return can(staff.role, 'manage_settings') ? <Screen /> : <NotFound />
}

function StatusBadge({ status }: { status: JobStatus }) {
  return (
    <Badge variant={statusVariant[status]}>
      <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />
      {statusLabel[status]()}
    </Badge>
  )
}

function When({ at }: { at?: string }) {
  if (!at) return <span className="text-muted-foreground">—</span>
  return (
    <time dateTime={at} title={formatDateTime(at)} className="tabular-nums">
      {formatRelative(at)}
    </time>
  )
}

function Screen() {
  usePageTitle(m.nav_operations())
  const [params, setParams] = useSearchParams()
  const status = jobStatuses.find((value) => value === params.get('status')) ?? 'failed'
  const kind = params.get('kind') ?? ''
  const page = Math.min(MAX_PAGE, Math.max(1, Math.floor(Number(params.get('page'))) || 1))
  const job = params.get('job')
  const query = { status, kind: kind || undefined, page }
  const summary = useLoad(api.jobsSummary, 'jobs-summary')
  const list = useLoad(() => api.jobs(query), JSON.stringify(query))

  function update(changes: Record<string, string | undefined>, keepPage = false) {
    setParams(
      (current) => {
        const next = new URLSearchParams(current)
        for (const [key, value] of Object.entries(keepPage ? changes : { page: undefined, ...changes })) {
          if (value) next.set(key, value)
          else next.delete(key)
        }
        return next
      },
      { replace: true },
    )
  }

  // A page past the end (an old link, rows that went) moves to the last page; a page the API refuses, to the first.
  const lastPage = list.data ? Math.max(1, Math.ceil(list.data.total / list.data.pageSize)) : undefined
  const refused = page > 1 && !!list.error && list.error === 'invalid_request'
  const movePageTo = refused ? 1 : lastPage !== undefined && page > lastPage ? lastPage : undefined
  useEffect(() => {
    if (movePageTo === undefined) return
    setParams(
      (current) => {
        const next = new URLSearchParams(current)
        if (movePageTo > 1) next.set('page', String(movePageTo))
        else next.delete('page')
        return next
      },
      { replace: true },
    )
  }, [movePageTo, setParams])

  const neverRanDaily = !!summary.data && !summary.data.runs.some((run) => run.name === 'daily')
  const kinds = summary.data?.kinds ?? []
  const kindItems = [{ value: '', label: m.jobs_all_kinds() }, ...kinds.map((value) => ({ value, label: jobKindLabel(value) }))]
  // A job put back leaves the failed list; its sheet stays and shows it waiting.
  const [putBack, setPutBack] = useState<Job>()
  const open = list.data?.items.find((item) => item.pid === job) ?? (putBack?.pid === job ? putBack : undefined)
  const [retrying, setRetrying] = useState(false)
  const failedShown = status === 'failed' ? (list.data?.total ?? 0) : 0
  const reload = () => {
    list.reload()
    summary.reload()
  }

  const columns: ColumnDef<Job>[] = [
    { id: 'kind', header: m.jobs_column_kind(), cell: ({ row }) => <span className="font-medium">{jobKindLabel(row.original.kind)}</span> },
    { id: 'status', header: m.jobs_column_status(), cell: ({ row }) => <StatusBadge status={row.original.status} /> },
    { id: 'attempts', header: m.jobs_column_tries(), cell: ({ row }) => <span className="tabular-nums">{formatNumber(row.original.attempts)}</span> },
    { id: 'started', header: m.jobs_column_started(), cell: ({ row }) => <When at={row.original.startedAt} /> },
    { id: 'finished', header: m.jobs_column_finished(), cell: ({ row }) => <When at={row.original.finishedAt} /> },
  ]

  return (
    <>
      <PageHeader title={m.nav_operations()} description={m.operations_description()} />
      {summary.data?.noDailyRun26h &&
        (neverRanDaily ? (
          <Alert variant="info">
            <Icon icon={InformationCircleIcon} />
            <AlertTitle>{m.operations_no_daily_never()}</AlertTitle>
            <AlertDescription>{m.operations_no_daily_never_body()}</AlertDescription>
          </Alert>
        ) : (
          <Alert variant="warning">
            <Icon icon={Alert02Icon} />
            <AlertTitle>{m.operations_no_daily()}</AlertTitle>
            <AlertDescription>{m.operations_no_daily_body()}</AlertDescription>
          </Alert>
        ))}
      <Card>
        <CardHeader>
          <CardTitle className="text-base" render={<h2 />}>
            {m.operations_runs_title()}
          </CardTitle>
          <CardDescription>{m.operations_runs_description()}</CardDescription>
        </CardHeader>
        <CardPanel>
          {summary.error ? (
            <LoadFailure error={summary.error} onRetry={summary.reload} className="py-6" />
          ) : (
            <ul className="grid gap-3 md:grid-cols-3">
              {scheduleNames.map((name) => (
                <li key={name} className="flex flex-col gap-2 rounded-xl border p-4">
                  <div className="flex flex-col">
                    <span className="font-semibold text-sm">{scheduleLabel[name]()}</span>
                    <span className="text-muted-foreground text-xs">{scheduleCadence[name]()}</span>
                  </div>
                  {summary.data ? <RunTile run={summary.data.runs.find((run) => run.name === name)} /> : <Skeleton className="h-10" />}
                </li>
              ))}
            </ul>
          )}
        </CardPanel>
      </Card>
      <section className="flex flex-col gap-3" aria-label={m.operations_jobs_title()}>
        <div className="flex flex-col gap-0.5">
          <h2 className="font-semibold text-base">{m.operations_jobs_title()}</h2>
          <p className="text-muted-foreground text-sm">{m.operations_jobs_description()}</p>
        </div>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="max-w-full overflow-x-auto">
            <Tabs value={status} onValueChange={(value) => update({ status: value === 'failed' ? undefined : (value as string), job: undefined })}>
              <TabsList>
                {jobStatuses.map((value) => (
                  <TabsTab key={value} value={value}>
                    {statusLabel[value]()}
                    {summary.data && (
                      <Badge size="sm" variant={value === 'failed' && summary.data.counts.failed ? 'error' : 'secondary'}>
                        {formatNumber(summary.data.counts[value])}
                      </Badge>
                    )}
                  </TabsTab>
                ))}
              </TabsList>
            </Tabs>
          </div>
          <div className="flex w-full flex-wrap items-center gap-3 sm:w-auto">
            <FilterSelect label={m.jobs_kind_filter()} value={kind} items={kindItems} onChange={(value) => update({ kind: value || undefined, job: undefined })} className="w-full sm:w-auto" />
            {failedShown > 1 && (
              <Button variant="outline" className="w-full sm:w-auto" onClick={() => setRetrying(true)}>
                <Icon icon={RefreshIcon} />
                {m.jobs_retry_all({ count: failedShown })}
              </Button>
            )}
          </div>
        </div>
        <DataTable
          label={m.operations_jobs_title()}
          columns={columns}
          rows={list.loading && !list.data ? undefined : list.data?.items}
          rowId={(row) => row.pid}
          onOpen={(row) => update({ job: row.pid }, true)}
          paging={{
            page,
            pageSize: list.data?.pageSize ?? 25,
            total: list.data?.total ?? 0,
            onPageChange: (next) => update({ page: String(next), job: undefined }, true),
          }}
          failure={list.error && <LoadFailure error={list.error} onRetry={list.reload} />}
          empty={
            <EmptyState
              icon={status === 'failed' ? CheckmarkCircle02Icon : ServerStack01Icon}
              title={emptyTitle[status]()}
              description={kind ? m.jobs_empty_kind_hint() : m.jobs_empty_hint()}
            >
              {kind && (
                <Button variant="outline" onClick={() => update({ kind: undefined })}>
                  {m.clear_filters()}
                </Button>
              )}
            </EmptyState>
          }
          renderCard={(item) => (
            <div className="flex flex-col gap-2">
              <div className="flex items-start justify-between gap-3">
                <span className="font-medium">{jobKindLabel(item.kind)}</span>
                <StatusBadge status={item.status} />
              </div>
              <dl className="grid grid-cols-3 gap-x-4 text-sm">
                {[
                  { label: m.jobs_column_tries(), value: <span className="tabular-nums">{formatNumber(item.attempts)}</span> },
                  { label: m.jobs_column_started(), value: <When at={item.startedAt} /> },
                  { label: m.jobs_column_finished(), value: <When at={item.finishedAt} /> },
                ].map(({ label, value }) => (
                  <div key={label} className="flex flex-col gap-0.5">
                    <dt className="text-muted-foreground text-xs">{label}</dt>
                    <dd>{value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          )}
        />
      </section>
      <Sheet open={!!open} onOpenChange={(next) => !next && update({ job: undefined }, true)}>
        <SheetPopup>
          {open && (
            <JobDetail
              key={open.pid}
              job={open}
              onRetried={() => {
                setPutBack({ ...open, status: 'queued', attempts: 0, finishedAt: undefined, lastError: undefined })
                reload()
              }}
              onChanged={reload}
            />
          )}
        </SheetPopup>
      </Sheet>
      {retrying && <RetryAll total={failedShown} kind={kind || undefined} onClose={() => setRetrying(false)} onDone={reload} />}
    </>
  )
}

function RunTile({ run }: { run?: ScheduleRun }) {
  if (!run) return <p className="text-muted-foreground text-sm">{m.schedule_never()}</p>
  const outcome = run.outcome ?? 'running'
  const variant = { ok: 'success', failed: 'error', running: 'info' } as const
  const label = { ok: m.schedule_outcome_ok, failed: m.schedule_outcome_failed, running: m.schedule_outcome_running }
  return (
    <div className="flex flex-col gap-1.5 text-sm">
      <div className="flex flex-wrap items-center gap-2">
        <When at={run.finishedAt ?? run.startedAt} />
        <Badge size="sm" variant={variant[outcome]}>
          {label[outcome]()}
        </Badge>
      </div>
      <span className="text-muted-foreground text-xs">{m.schedule_jobs_started({ count: run.jobsStarted })}</span>
    </div>
  )
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] gap-3 py-2 text-sm">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="min-w-0">{children}</dd>
    </div>
  )
}

function Moment({ at }: { at?: string }) {
  return at ? <time dateTime={at}>{formatDateTime(at)}</time> : <span className="text-muted-foreground">—</span>
}

function LastError({ error }: { error: string }) {
  const known = jobErrorText[error]
  return (
    <div className="flex flex-col gap-1.5">
      <h3 className="font-medium text-sm">{m.job_last_error()}</h3>
      {known ? (
        <p className="text-sm">{known()}</p>
      ) : (
        <>
          <p className="text-muted-foreground text-xs">{m.job_error_detail()}</p>
          <pre dir="ltr" className="whitespace-pre-wrap break-words rounded-lg bg-muted p-3 text-start font-mono text-xs">
            {error}
          </pre>
        </>
      )}
    </div>
  )
}

function RetryAll({ total, kind, onClose, onDone }: { total: number; kind?: string; onClose: () => void; onDone: () => void }) {
  // The list is read again behind the dialog, which keeps the number it was opened with.
  const [opened] = useState(total)
  const count = Math.min(opened, retryLimit)
  return (
    <FormDialog
      title={m.jobs_retry_title({ count })}
      description={m.jobs_retry_hint()}
      submitLabel={m.jobs_retry_submit({ count })}
      done=""
      onClose={onClose}
      onSubmit={async () => {
        const retried = await api.retryJobs(kind)
        toastManager.add({ type: 'success', title: m.jobs_retry_all_done({ count: retried }) })
        onDone()
        onClose()
        return false
      }}
    >
      <div className="flex flex-col gap-1 text-sm">
        <p>{m.jobs_retry_kind({ kind: kind ? jobKindLabel(kind) : m.jobs_all_kinds() })}</p>
        {opened > retryLimit && <p className="text-muted-foreground">{m.jobs_retry_oldest({ count: retryLimit })}</p>}
      </div>
    </FormDialog>
  )
}

function JobDetail({ job, onRetried, onChanged }: { job: Job; onRetried: () => void; onChanged: () => void }) {
  const retry = useSubmit(async () => {
    try {
      await api.retryJob(job.pid)
    } catch (error) {
      if (!(error instanceof ApiError && error.code === 'not_failed')) throw error
      // Someone else retried it. The list is read again, which closes this sheet, so the message is a toast.
      toastManager.add({ type: 'info', title: errorMessage(error) })
      onChanged()
      return
    }
    toastManager.add({ type: 'success', title: m.job_retry_done() })
    onRetried()
  })
  return (
    <>
      <SheetHeader>
        <SheetTitle>{jobKindLabel(job.kind)}</SheetTitle>
        <SheetDescription>{m.job_detail_description()}</SheetDescription>
      </SheetHeader>
      <SheetPanel className="flex flex-col gap-5">
        <dl className="divide-y">
          <Fact label={m.jobs_column_status()}>
            <StatusBadge status={job.status} />
          </Fact>
          <Fact label={m.jobs_column_tries()}>
            <span className="tabular-nums">{formatNumber(job.attempts)}</span>
          </Fact>
          <Fact label={m.job_created()}>
            <Moment at={job.createdAt} />
          </Fact>
          <Fact label={m.jobs_column_started()}>
            <Moment at={job.startedAt} />
          </Fact>
          <Fact label={m.jobs_column_finished()}>
            <Moment at={job.finishedAt} />
          </Fact>
          <Fact label={m.job_reference()}>
            <span className="flex flex-wrap items-center gap-2">
              <bdi dir="ltr" className="break-all font-mono text-xs">
                {job.pid}
              </bdi>
              <Button variant="ghost" size="icon-xs" aria-label={m.copy()} onClick={() => void copyText(job.pid)}>
                <Icon icon={Copy01Icon} />
              </Button>
            </span>
          </Fact>
        </dl>
        {job.lastError && <LastError error={job.lastError} />}
        {job.lastError === 'mail_send_failed' && job.kind.startsWith('mail.') && (
          <p className="text-muted-foreground text-sm">
            {m.job_error_check_mail()}{' '}
            <Link to="/settings/email" className="text-foreground underline underline-offset-4">
              {m.job_error_mail_settings()}
            </Link>
          </p>
        )}
        <AuthError error={retry.error} message={retry.message} />
      </SheetPanel>
      {job.status === 'failed' && (
        <SheetFooter>
          <Button loading={retry.busy} onClick={() => void retry.submit()}>
            <Icon icon={RefreshIcon} />
            {m.job_retry()}
          </Button>
        </SheetFooter>
      )}
    </>
  )
}
