import {
  Add01Icon,
  Delete02Icon,
  Download01Icon,
  Edit02Icon,
  File01Icon,
  Invoice01Icon,
  Search01Icon,
  Upload01Icon,
} from '@hugeicons/core-free-icons'
import { useRef, useState } from 'react'
import { Link, useParams } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card, CardAction, CardFooter, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Progress } from '@/components/ui/progress'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { Icon } from '../../components/Icon'
import { RichTextEditor } from '../../components/RichTextEditor'
import { EmptyState, LoadFailure } from '../../components/states'
import { QuotationStatusBadge } from '../../components/status'
import { UnsavedGuard } from '../../components/UnsavedGuard'
import { api, type Lead, type LeadStatus } from '../../data'
import { acceptOf, fileProblem, fileRuleHint, fileRules } from '../../files'
import { formatCountry, formatDate, formatFileSize, formatRelative } from '../../format'
import { errorText, leadSourceLabel, leadStatusLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { LeadDialog } from './LeadDialog'
import { lostAction } from './leadActions'
import { quotationPath } from './QuotationTable'
import { Money, QuoteNumber, SalesOnly } from './shared'

export function LeadPage() {
  return (
    <SalesOnly>
      <Page />
    </SalesOnly>
  )
}

function Page() {
  const { pid = '' } = useParams()
  const { data, error, reload } = useLoad(() => api.lead(pid), pid)
  usePageTitle(data?.title ?? m.nav_sales())

  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/sales" />}>{m.nav_sales()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>
            <bdi>{data?.title ?? '…'}</bdi>
          </BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )

  if (error) {
    return (
      <>
        {crumbs}
        <Card>
          {error === 'not_found' ? (
            <EmptyState icon={Search01Icon} title={errorText.not_found()} description={m.not_found_hint()}>
              <Button variant="outline" render={<Link to="/sales" />}>
                {m.sales_tab_leads()}
              </Button>
            </EmptyState>
          ) : (
            <LoadFailure error={error} onRetry={reload} />
          )}
        </Card>
      </>
    )
  }

  if (!data || data.pid !== pid) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-4 w-48" />
        <Skeleton className="h-10 w-72" />
        <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_22rem]">
          <Skeleton className="h-80 rounded-2xl" />
          <Skeleton className="h-56 rounded-2xl" />
        </div>
      </div>
    )
  }

  return <Detail key={data.pid} lead={data} crumbs={crumbs} reload={reload} />
}

const chosen: LeadStatus[] = ['new', 'talking', 'lost']

function Detail({ lead, crumbs, reload }: { lead: Lead; crumbs: React.ReactNode; reload: () => void }) {
  const [editing, setEditing] = useState(false)
  const [action, setAction] = useState<Action>()

  const statuses = chosen.includes(lead.status) ? chosen : [lead.status, ...chosen]
  const items = statuses.map((value) => ({ value, label: leadStatusLabel[value]() }))

  async function changeStatus(status: LeadStatus) {
    if (status === lead.status) return
    if (status === 'lost') return setAction(lostAction(lead))
    if (status !== 'new' && status !== 'talking') return
    try {
      await api.setLeadStatus(lead.pid, status)
      toastManager.add({ type: 'success', title: m.saved() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h1 className="min-w-0 font-semibold text-2xl tracking-tight">
            <bdi>{lead.title}</bdi>
          </h1>
          <div className="flex flex-wrap items-center gap-2">
            <Select items={items} value={lead.status} onValueChange={(value) => void changeStatus(value as LeadStatus)} disabled={lead.status === 'won'}>
              <SelectTrigger aria-label={m.column_status()} className="w-auto min-w-44 bg-card" title={lead.status === 'won' ? m.lead_won_locked() : undefined}>
                <span className="text-muted-foreground">{m.column_status()}:</span>
                <SelectValue />
              </SelectTrigger>
              <SelectPopup alignItemWithTrigger={false}>
                {items.map((item) => (
                  <SelectItem key={item.value} value={item.value}>
                    {item.label}
                  </SelectItem>
                ))}
              </SelectPopup>
            </Select>
            <Button render={<Link to={`/sales/quotations/new?lead=${lead.pid}`} />}>
              <Icon icon={Invoice01Icon} />
              {m.quote_new()}
            </Button>
          </div>
        </div>
      </div>

      {lead.status === 'lost' && lead.lostReason && (
        <Alert variant="error">
          <AlertDescription dir="auto">{m.lead_lost_reason({ reason: lead.lostReason })}</AlertDescription>
        </Alert>
      )}

      <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_22rem]">
        <div className="flex min-w-0 flex-col gap-4 lg:order-2">
          <Card>
            <CardHeader>
              <CardTitle className="text-base">{m.lead_column_contact()}</CardTitle>
              <CardAction>
                <Button variant="ghost" size="sm" onClick={() => setEditing(true)}>
                  <Icon icon={Edit02Icon} />
                  {m.edit()}
                </Button>
              </CardAction>
            </CardHeader>
            <CardPanel className="flex flex-col gap-1 text-sm">
              {lead.client && (
                <Link to={`/clients/${lead.client.pid}`} className="font-semibold hover:underline">
                  <bdi>{lead.client.name}</bdi>
                </Link>
              )}
              <bdi className={lead.client ? '' : 'font-semibold'}>{lead.contactName}</bdi>
              <bdi dir="ltr" className="break-all rtl:text-end">
                {lead.email}
              </bdi>
              {lead.phone && (
                <bdi dir="ltr" className="rtl:text-end">
                  {lead.phone}
                </bdi>
              )}
              {lead.country && <span>{formatCountry(lead.country)}</span>}
              <span className="mt-2 text-muted-foreground">
                {m.lead_source()}: {leadSourceLabel[lead.source]()} {lead.tenderNumber && <bdi dir="ltr">{lead.tenderNumber}</bdi>}
              </span>
              {!!lead.value && (
                <span className="text-muted-foreground">
                  {m.lead_value()}: <Money amount={lead.value} currency={lead.currency} />
                </span>
              )}
            </CardPanel>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle className="text-base">{m.sales_tab_quotations()}</CardTitle>
            </CardHeader>
            <CardPanel>
              {lead.quotations.length ? (
                <ul className="flex flex-col divide-y">
                  {lead.quotations.map((quote) => (
                    <li key={quote.pid}>
                      <Link to={quotationPath(quote)} className="flex flex-wrap items-center justify-between gap-2 py-2 text-sm hover:underline">
                        <span className="flex items-center gap-2">
                          <QuoteNumber number={quote.number} version={quote.version} />
                          <Money amount={quote.total} currency={quote.currency} />
                        </span>
                        <QuotationStatusBadge status={quote.status} />
                      </Link>
                    </li>
                  ))}
                </ul>
              ) : (
                <p className="text-muted-foreground text-sm">{m.lead_no_quotations()}</p>
              )}
            </CardPanel>
          </Card>
        </div>
        <div className="flex min-w-0 flex-col gap-4 lg:order-1">
          <Requirements lead={lead} />
          <Files lead={lead} reload={reload} />
        </div>
      </div>
      {editing && <LeadDialog lead={lead} onClose={() => setEditing(false)} onSaved={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </>
  )
}

function Requirements({ lead }: { lead: Lead }) {
  const [value, setValue] = useState(lead.requirements)
  const [saved, setSaved] = useState(lead.requirements)
  const [busy, setBusy] = useState(false)
  const dirty = value !== saved

  async function save() {
    setBusy(true)
    try {
      await api.saveRequirements(lead.pid, value)
      setSaved(value)
      toastManager.add({ type: 'success', title: m.saved() })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setBusy(false)
  }

  return (
    <Card>
      <CardPanel>
        <RichTextEditor label={m.lead_requirements()} value={lead.requirements} onValueChange={setValue} />
      </CardPanel>
      <CardFooter className="justify-end">
        <Button loading={busy} disabled={!dirty} onClick={() => void save()}>
          {m.save()}
        </Button>
      </CardFooter>
      <UnsavedGuard dirty={dirty} />
    </Card>
  )
}

type Upload = { key: number; file: File; percent: number; problem?: string }

function Files({ lead, reload }: { lead: Lead; reload: () => void }) {
  const input = useRef<HTMLInputElement>(null)
  const counter = useRef(0)
  const [uploads, setUploads] = useState<Upload[]>([])
  const [action, setAction] = useState<Action>()
  const change = (key: number, changes: Partial<Upload>) =>
    setUploads((current) => current.map((item) => (item.key === key ? { ...item, ...changes } : item)))
  const dismiss = (key: number) => setUploads((current) => current.filter((item) => item.key !== key))

  async function send(key: number, file: File) {
    change(key, { problem: undefined, percent: 0 })
    try {
      await api.addLeadFile(lead.pid, file, (percent) => change(key, { percent }))
      dismiss(key)
      reload()
    } catch (error) {
      change(key, { problem: errorText[errorCode(error)]() })
    }
  }

  function pick(files: FileList | null) {
    for (const file of files ?? []) {
      const key = ++counter.current
      const problem = fileProblem(file, fileRules.lead)
      setUploads((current) => [...current, { key, file, percent: 0, problem }])
      if (!problem) void send(key, file)
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">{m.lead_files()}</CardTitle>
        <CardAction>
          <Button variant="outline" size="sm" onClick={() => input.current?.click()}>
            <Icon icon={Add01Icon} />
            {m.lead_add_file()}
          </Button>
          <input
            ref={input}
            type="file"
            multiple
            hidden
            accept={acceptOf(fileRules.lead)}
            onChange={(event) => {
              pick(event.target.files)
              event.target.value = ''
            }}
          />
        </CardAction>
      </CardHeader>
      <CardPanel className="flex flex-col gap-2 text-sm">
        {!lead.files.length && !uploads.length && <p className="text-muted-foreground">{m.lead_no_files()}</p>}
        <ul className="flex flex-col divide-y">
          {lead.files.map((file) => (
            <li key={file.pid} className="flex items-center gap-3 py-2">
              <Icon icon={File01Icon} className="size-5 shrink-0 text-muted-foreground" />
              <span className="flex min-w-0 flex-1 flex-col">
                <bdi className="truncate font-medium">{file.name}</bdi>
                <span className="text-muted-foreground text-xs">
                  {formatFileSize(file.size)} · <span title={formatDate(file.addedAt)}>{formatRelative(file.addedAt)}</span>
                </span>
              </span>
              <Button variant="ghost" size="icon-sm" aria-label={m.file_download({ name: file.name })} render={<a href={file.url} download={file.name} />}>
                <Icon icon={Download01Icon} />
              </Button>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={m.file_remove({ name: file.name })}
                onClick={() =>
                  setAction({
                    title: m.file_remove({ name: file.name }),
                    description: m.file_remove_description(),
                    submitLabel: m.remove(),
                    destructive: true,
                    reason: false,
                    done: m.saved(),
                    run: () => api.removeLeadFile(lead.pid, file.pid),
                  })
                }
              >
                <Icon icon={Delete02Icon} />
              </Button>
            </li>
          ))}
          {uploads.map((upload) => (
            <li key={upload.key} className="flex flex-col gap-2 py-2">
              <span className="flex items-center gap-3">
                <Icon icon={Upload01Icon} className="size-5 shrink-0 text-muted-foreground" />
                <bdi className="min-w-0 flex-1 truncate font-medium">{upload.file.name}</bdi>
                {upload.problem && (
                  <>
                    {!fileProblem(upload.file, fileRules.lead) && (
                      <Button size="sm" variant="outline" onClick={() => void send(upload.key, upload.file)}>
                        {m.retry()}
                      </Button>
                    )}
                    <Button size="sm" variant="ghost" onClick={() => dismiss(upload.key)}>
                      {m.remove()}
                    </Button>
                  </>
                )}
              </span>
              {upload.problem ? (
                <p role="alert" className="text-destructive-foreground text-xs">
                  {upload.problem}
                </p>
              ) : (
                <Progress value={upload.percent} aria-label={m.file_uploading()} />
              )}
            </li>
          ))}
        </ul>
        <p className="text-muted-foreground text-xs">{fileRuleHint(fileRules.lead)}</p>
      </CardPanel>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </Card>
  )
}
