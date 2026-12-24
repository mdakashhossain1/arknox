import {
  Alert02Icon,
  CheckmarkCircle02Icon,
  Copy01Icon,
  Download01Icon,
  Edit02Icon,
  Link01Icon,
  MailSend01Icon,
  MoreHorizontalIcon,
  Search01Icon,
  Share01Icon,
  Tick02Icon,
  UnavailableIcon,
  ViewIcon,
} from '@hugeicons/core-free-icons'
import { useState, type ReactNode } from 'react'
import { Link, Navigate, useNavigate, useParams } from 'react-router'
import { Alert, AlertAction, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Menu, MenuItem, MenuPopup, MenuSeparator, MenuTrigger } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { Icon } from '../../components/Icon'
import { EmptyState, LoadFailure } from '../../components/states'
import { QuotationStatusBadge } from '../../components/status'
import { copyText } from '../../copyText'
import { api, type Quotation, type QuotationActivity, type SalesDefaults } from '../../data'
import { daysUntil, lineAmount, stageAmounts } from '../../data/salesMath'
import { errorMessage } from '../../errorMessage'
import { formatDateTime, formatDueDate, formatMoney, formatNumber, formatRate } from '../../format'
import { acceptanceLabel, dueKindLabel, errorText, taxLineLabel, unitLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { AcceptDialog } from './AcceptDialog'
import { PreviewDialog } from './PreviewDialog'
import { SendDialog } from './SendDialog'
import { downloadPdf, Money, QuoteNumber, SalesOnly, useQuotationActions } from './shared'

export function QuotationPage() {
  return (
    <SalesOnly>
      <Page />
    </SalesOnly>
  )
}

function Page() {
  const { pid = '' } = useParams()
  const { data, error, reload } = useLoad(async () => {
    const [quote, defaults] = await Promise.all([api.quotation(pid), api.salesDefaults()])
    return { quote, defaults }
  }, pid)
  usePageTitle(data?.quote.number ?? m.sales_tab_quotations())

  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/sales/quotations" />}>{m.nav_sales()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>
            <bdi>{data?.quote.number ?? '…'}</bdi>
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
              <Button variant="outline" render={<Link to="/sales/quotations" />}>
                {m.sales_tab_quotations()}
              </Button>
            </EmptyState>
          ) : (
            <LoadFailure error={error} onRetry={reload} />
          )}
        </Card>
      </>
    )
  }

  if (!data || data.quote.pid !== pid) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-4 w-48" />
        <Skeleton className="h-12 w-80" />
        <Skeleton className="h-24 rounded-2xl" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }

  if (!data.quote.versions.length && data.quote.status === 'draft') return <Navigate to={`/sales/quotations/${pid}/edit`} replace />

  return <Detail quote={data.quote} defaults={data.defaults} crumbs={crumbs} reload={reload} />
}

type DetailProps = { quote: Quotation; defaults: SalesDefaults; crumbs: ReactNode; reload: () => void }

function Detail({ quote, defaults, crumbs, reload }: DetailProps) {
  const navigate = useNavigate()
  const [dialog, setDialog] = useState<'preview' | 'send' | 'accept'>()
  const [action, setAction] = useState<Action>()
  const actions = useQuotationActions(reload)
  const latest = quote.versions.at(-1)
  if (!latest) return null
  // The preview shows the draft when there is one, so its title and facts are the draft's too.
  const draft = quote.draft && { version: latest.version + 1, document: quote.draft, totals: quote.totals }
  const previewed = draft ?? latest

  const { document, totals } = latest
  // The server refuses sending, links, new versions and acceptance once a quotation is closed.
  const locked = quote.status === 'accepted' || quote.status === 'withdrawn'
  const validUntil = quote.link?.expiresAt ?? document.validUntil
  const open = quote.status === 'sent' || quote.status === 'viewed'
  const left = daysUntil(validUntil, defaults.today)
  const name = quote.number ?? document.title

  async function newVersion() {
    // The server keeps one draft: an open one is continued.
    if (quote.draft) return void navigate(`/sales/quotations/${quote.pid}/edit`)
    try {
      await api.newVersion(quote.pid)
      void navigate(`/sales/quotations/${quote.pid}/edit`)
    } catch (error) {
      toastManager.add({ type: 'error', title: errorMessage(error) })
    }
  }

  const withdraw = () =>
    setAction({
      title: m.quote_withdraw_title({ name }),
      description: m.quote_withdraw_description(),
      submitLabel: m.quote_withdraw(),
      destructive: true,
      reason: false,
      done: m.quote_withdrawn_done(),
      run: () => api.withdrawQuotation(quote.pid),
    })

  const share = () => {
    if (!quote.link) return void toastManager.add({ type: 'info', title: m.quote_link_unavailable() })
    if (!navigator.share) return void copyText(quote.link.url, m.quote_link_copied())
    void navigator.share({ title: name, url: quote.link.url }).catch(() => {})
  }

  const facts = [
    { label: m.money_total(), value: <Money amount={totals.total} currency={document.currency} /> },
    {
      label: m.quote_valid_until(),
      value: locked ? '—' : formatDueDate(validUntil),
    },
    {
      label: m.quote_opened(),
      // The times are of the current version, so a new one that nobody opened yet has none.
      value: quote.opened.at ? m.quote_opened_times({ count: quote.opened.count, date: formatDateTime(quote.opened.at) }) : m.quote_not_opened(),
    },
  ]

  const previewFacts = [
    { label: m.quote_column_number(), value: <QuoteNumber number={quote.number} version={previewed.version} /> },
    { label: m.column_client(), value: <bdi>{quote.client.legalName}</bdi> },
    { label: m.money_total(), value: <Money amount={previewed.totals.total} currency={previewed.document.currency} /> },
    { label: m.quote_valid_until(), value: formatDueDate(draft ? draft.document.validUntil : validUntil) },
  ]

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-col gap-1">
          <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <h1 className="min-w-0 font-semibold text-2xl tracking-tight">
              <bdi dir="ltr">{quote.number}</bdi> <bdi>{document.title}</bdi>
            </h1>
            <QuotationStatusBadge status={quote.status} />
          </div>
          <Link to={`/clients/${quote.client.pid}`} className="self-start text-muted-foreground hover:underline">
            <bdi>{quote.client.legalName}</bdi>
          </Link>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button variant="outline" className="max-md:hidden" onClick={() => setDialog('preview')}>
            <Icon icon={ViewIcon} />
            {m.quote_preview_short()}
          </Button>
          <Button variant="outline" className="max-md:hidden" onClick={() => downloadPdf(latest.pdfUrl)}>
            <Icon icon={Download01Icon} />
            {m.download()}
          </Button>
          {quote.link && !locked && (
            <Button variant="outline" className="max-md:hidden" onClick={() => void copyText(quote.link!.url, m.quote_link_copied())}>
              <Icon icon={Link01Icon} />
              {m.quote_copy_link()}
            </Button>
          )}
          {!locked && (
            <Button onClick={() => setDialog('send')}>
              <Icon icon={MailSend01Icon} />
              {m.quote_send()}
            </Button>
          )}
          {quote.link && !locked && (
            <Button variant="outline" className="md:hidden" onClick={share}>
              <Icon icon={Share01Icon} />
              {m.quote_share()}
            </Button>
          )}
          {open && (
            <Button variant="outline" className="max-md:hidden" onClick={() => setDialog('accept')}>
              <Icon icon={Tick02Icon} />
              {m.quote_record_acceptance()}
            </Button>
          )}
          <Menu>
            <MenuTrigger render={<Button variant="outline" size="icon" aria-label={m.row_actions({ name })} />}>
              <Icon icon={MoreHorizontalIcon} />
            </MenuTrigger>
            <MenuPopup align="end" className="min-w-52">
              <MenuItem className="md:hidden" onClick={() => setDialog('preview')}>
                <Icon icon={ViewIcon} />
                {m.quote_preview_short()}
              </MenuItem>
              <MenuItem className="md:hidden" onClick={() => downloadPdf(latest.pdfUrl)}>
                <Icon icon={Download01Icon} />
                {m.download()}
              </MenuItem>
              {quote.link && !locked && (
                <MenuItem className="md:hidden" onClick={() => void copyText(quote.link!.url, m.quote_link_copied())}>
                  <Icon icon={Link01Icon} />
                  {m.quote_copy_link()}
                </MenuItem>
              )}
              {open && (
                <MenuItem className="md:hidden" onClick={() => setDialog('accept')}>
                  <Icon icon={Tick02Icon} />
                  {m.quote_record_acceptance()}
                </MenuItem>
              )}
              {!locked && (
                <MenuItem onClick={() => void newVersion()}>
                  <Icon icon={Edit02Icon} />
                  {quote.draft ? m.quote_continue_draft() : m.quote_new_version()}
                </MenuItem>
              )}
              <MenuItem onClick={() => void actions.duplicate(quote.pid)}>
                <Icon icon={Copy01Icon} />
                {m.quote_duplicate()}
              </MenuItem>
              {!locked && (
                <>
                  <MenuSeparator />
                  <MenuItem variant="destructive" onClick={withdraw}>
                    <Icon icon={UnavailableIcon} />
                    {m.quote_withdraw()}
                  </MenuItem>
                </>
              )}
            </MenuPopup>
          </Menu>
        </div>
      </div>

      {quote.status === 'expired' && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.quote_expired_banner({ date: formatDueDate(validUntil) })}</AlertTitle>
          <AlertAction>
            <Button size="sm" variant="outline" onClick={() => void newVersion()}>
              {quote.draft ? m.quote_continue_draft() : m.quote_new_version()}
            </Button>
          </AlertAction>
        </Alert>
      )}
      {open && left >= 0 && left <= 3 && (
        <Alert variant="warning">
          <Icon icon={Alert02Icon} />
          <AlertTitle>{m.quote_expires_on({ date: formatDueDate(validUntil) })}</AlertTitle>
        </Alert>
      )}
      {quote.draft && !locked && (
        <Alert variant="info">
          <Icon icon={Edit02Icon} />
          <AlertDescription>{m.quote_editing_version({ next: latest.version + 1, current: latest.version })}</AlertDescription>
          <AlertAction>
            <Button size="sm" variant="outline" render={<Link to={`/sales/quotations/${quote.pid}/edit`} />}>
              {m.quote_continue_draft()}
            </Button>
          </AlertAction>
        </Alert>
      )}
      {quote.acceptance && (
        <Alert variant="success">
          <Icon icon={CheckmarkCircle02Icon} />
          <AlertTitle>{(quote.acceptance.how === 'link' ? m.quote_accepted_by_client : m.quote_accepted_by)({
            name: quote.acceptance.designation
              ? m.quote_signer_with_designation({ name: quote.acceptance.by, designation: quote.acceptance.designation })
              : quote.acceptance.by,
            date: formatDueDate(quote.acceptance.at.slice(0, 10)),
          })}</AlertTitle>
          <AlertDescription>
            <span>
              {acceptanceLabel[quote.acceptance.how]()}
              {quote.acceptance.reference && (
                <>
                  {' · '}
                  <bdi dir="ltr">{quote.acceptance.reference}</bdi>
                </>
              )}
              {quote.acceptance.proof && (
                <>
                  {' · '}
                  {quote.acceptance.proofUrl ? (
                    <a href={quote.acceptance.proofUrl} download className="underline">
                      <bdi>{quote.acceptance.proof}</bdi>
                    </a>
                  ) : (
                    <bdi>{quote.acceptance.proof}</bdi>
                  )}
                </>
              )}
            </span>
            {quote.acceptance.note && <span dir="auto">{quote.acceptance.note}</span>}
            {quote.project && (
              <Link to={`/projects/${quote.project.pid}`} className="font-medium text-foreground underline">
                {m.quote_project_link({ name: quote.project.name })}
              </Link>
            )}
          </AlertDescription>
        </Alert>
      )}

      <Card className="overflow-hidden">
        <dl className="grid gap-px bg-border sm:grid-cols-3">
          {facts.map((fact) => (
            <div key={fact.label} className="flex min-w-0 flex-col gap-1 bg-card px-5 py-4">
              <dt className="text-muted-foreground text-xs">{fact.label}</dt>
              <dd className="font-semibold text-sm">{fact.value}</dd>
            </div>
          ))}
        </dl>
      </Card>

      <Tabs defaultValue="summary" className="gap-4">
        <div className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            <TabsTab value="summary">{m.quote_summary()}</TabsTab>
            <TabsTab value="versions">{m.quote_versions()}</TabsTab>
            <TabsTab value="activity">{m.tab_activity()}</TabsTab>
          </TabsList>
        </div>
        <TabsPanel value="summary">
          <Summary quote={quote} />
        </TabsPanel>
        <TabsPanel value="versions">
          <Versions quote={quote} onPreview={() => setDialog('preview')} />
        </TabsPanel>
        <TabsPanel value="activity" className="flex flex-col gap-4">
          <ActivityList quote={quote} reload={reload} />
          <ViewLinkCard quote={quote} reload={reload} />
        </TabsPanel>
      </Tabs>

      {dialog === 'preview' && (
        <PreviewDialog
          pid={quote.pid}
          title={m.quote_preview_title({ name: `${name} v${previewed.version}` })}
          facts={previewFacts}
          link={quote.link?.url}
          onSend={locked ? undefined : () => setDialog('send')}
          onClose={() => setDialog(undefined)}
        />
      )}
      {dialog === 'send' && <SendDialog quote={quote} defaults={defaults} onClose={() => setDialog(undefined)} onSent={reload} />}
      {dialog === 'accept' && <AcceptDialog quote={quote} defaults={defaults} onClose={() => setDialog(undefined)} onAccepted={(project) => void navigate(`/projects/${project}`)} onChanged={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
      {actions.dialog}
    </>
  )
}

function Summary({ quote }: { quote: Quotation }) {
  const { document, totals } = quote.versions.at(-1)!
  const amounts = stageAmounts(document.stages, totals.taxable)
  const rows = [
    { label: m.quote_subtotal(), amount: totals.subtotal },
    ...(totals.discount ? [{ label: m.quote_discount(), amount: -totals.discount }] : []),
    ...totals.taxes.map((tax) => ({ label: taxLineLabel[tax.kind]({ rate: formatRate(tax.rate) }), amount: tax.amount })),
  ]

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardHeader>
          <CardTitle className="text-base">{m.quote_items()}</CardTitle>
        </CardHeader>
        <CardPanel className="flex flex-col gap-3">
          <div className="overflow-x-auto max-md:hidden">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{m.quote_item()}</TableHead>
                  <TableHead>{m.quote_quantity()}</TableHead>
                  <TableHead>{m.quote_rate()}</TableHead>
                  <TableHead className="text-end">{m.column_amount()}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {document.lines.map((line) => (
                  <TableRow key={line.pid}>
                    <TableCell className="whitespace-normal">
                      <bdi>{line.name}</bdi>
                    </TableCell>
                    <TableCell>
                      {formatNumber(line.quantity)} · {unitLabel[line.unit]()}
                    </TableCell>
                    <TableCell>
                      <Money amount={line.rate} currency={document.currency} />
                    </TableCell>
                    <TableCell className="text-end">
                      <Money amount={lineAmount(line)} currency={document.currency} />
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
          <ul className="flex flex-col divide-y text-sm md:hidden">
            {document.lines.map((line) => (
              <li key={line.pid} className="flex items-start justify-between gap-3 py-2">
                <span className="flex min-w-0 flex-col">
                  <bdi className="font-medium">{line.name}</bdi>
                  <span className="text-muted-foreground text-xs">
                    {formatNumber(line.quantity)} · {unitLabel[line.unit]()} · {formatMoney(line.rate, document.currency)}
                  </span>
                </span>
                <Money amount={lineAmount(line)} currency={document.currency} />
              </li>
            ))}
          </ul>
          <dl className="ms-auto flex w-full max-w-xs flex-col gap-1 text-sm">
            {rows.map((row) => (
              <div key={row.label} className="flex justify-between gap-3">
                <dt className="text-muted-foreground">{row.label}</dt>
                <dd>
                  <Money amount={row.amount} currency={document.currency} />
                </dd>
              </div>
            ))}
            <div className="flex justify-between gap-3 border-t pt-1 font-semibold">
              <dt>{m.money_total()}</dt>
              <dd>
                <Money amount={totals.total} currency={document.currency} />
              </dd>
            </div>
          </dl>
        </CardPanel>
      </Card>
      {!!document.stages.length && (
        <Card>
          <CardHeader>
            <CardTitle className="text-base">{m.quote_schedule()}</CardTitle>
          </CardHeader>
          <CardPanel>
            <ul className="divide-y text-sm">
              {document.stages.map((stage, index) => (
                <li key={stage.pid} className="flex flex-wrap items-center justify-between gap-x-4 py-2">
                  <bdi className="min-w-0 flex-1 font-medium">{stage.title}</bdi>
                  <span className="text-muted-foreground">
                    {stage.due === 'date' && stage.date ? formatDueDate(stage.date) : dueKindLabel[stage.due]()}
                  </span>
                  <Money amount={amounts[index]!} currency={document.currency} />
                </li>
              ))}
            </ul>
          </CardPanel>
        </Card>
      )}
    </div>
  )
}

function Versions({ quote, onPreview }: { quote: Quotation; onPreview: () => void }) {
  const current = quote.versions.at(-1)?.version
  return (
    <Card>
      <ul className="divide-y text-sm">
        {quote.versions.toReversed().map((version) => (
          <li key={version.version} className="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 py-3">
            <span className="font-semibold">v{formatNumber(version.version)}</span>
            <span className="text-muted-foreground">{formatDateTime(version.issuedAt)}</span>
            <Money amount={version.totals.total} currency={version.document.currency} />
            <span className="flex-1 text-muted-foreground">{version.version === current ? m.quote_current() : m.quote_replaced()}</span>
            <span className="flex gap-2">
              {version.version === current && !quote.draft && (
                <Button size="sm" variant="outline" onClick={onPreview}>
                  {m.quote_preview_short()}
                </Button>
              )}
              <Button size="sm" variant="ghost" aria-label={m.quote_download_version({ version: formatNumber(version.version) })} onClick={() => downloadPdf(version.pdfUrl)}>
                <Icon icon={Download01Icon} />
                {m.download()}
              </Button>
            </span>
          </li>
        ))}
      </ul>
    </Card>
  )
}

function ActivityList({ quote, reload }: { quote: Quotation; reload: () => void }) {
  const [sending, setSending] = useState<string>()
  // The server sends the current version, so an older version's mail cannot be sent again.
  const current = quote.versions.at(-1)?.version

  const text = (item: QuotationActivity) =>
    ({
      numbered: () => m.quote_activity_numbered(),
      issued: () => m.quote_activity_issued({ version: formatNumber(item.version ?? 1) }),
      sent: () => m.quote_activity_sent({ email: item.to ?? '' }),
      opened: () => m.quote_activity_opened(),
      link_revoked: () => m.quote_activity_link_revoked(),
      link_created: () => m.quote_activity_link_created(),
      withdrawn: () => m.quote_activity_withdrawn(),
      accepted: () => m.quote_activity_accepted(),
    })[item.kind]()

  async function resend(item: QuotationActivity) {
    setSending(item.pid)
    try {
      await api.resendQuotation(quote.pid, item.pid)
      toastManager.add({ type: 'success', title: m.quote_sent({ email: item.to ?? '' }) })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorMessage(error) })
    }
    setSending(undefined)
  }

  return (
    <Card>
      <ul className="divide-y text-sm">
        {quote.activity.map((item) => (
          <li key={item.pid} className="flex flex-wrap items-center gap-x-4 gap-y-1 px-5 py-3">
            <span className="text-muted-foreground">{formatDateTime(item.at)}</span>
            <span className="min-w-0 flex-1 break-words">{text(item)}</span>
            {item.kind === 'sent' && (
              <span
                className={
                  item.delivery === 'failed' ? 'text-destructive-foreground' : item.delivery === 'queued' ? 'text-muted-foreground' : 'text-success-foreground'
                }
              >
                {item.delivery === 'failed' ? m.quote_delivery_failed() : item.delivery === 'queued' ? m.quote_delivery_queued() : m.quote_delivery_sent()}
              </span>
            )}
            {item.delivery === 'failed' && item.version === current && quote.status !== 'accepted' && quote.status !== 'withdrawn' && (
              <Button size="sm" variant="outline" loading={sending === item.pid} onClick={() => void resend(item)}>
                {m.quote_resend()}
              </Button>
            )}
          </li>
        ))}
      </ul>
    </Card>
  )
}

function ViewLinkCard({ quote, reload }: { quote: Quotation; reload: () => void }) {
  const [action, setAction] = useState<Action>()
  const closed = quote.status === 'accepted' || quote.status === 'withdrawn'

  async function create() {
    try {
      await api.createViewLink(quote.pid)
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorMessage(error) })
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">{m.quote_view_link()}</CardTitle>
      </CardHeader>
      <CardPanel className="flex flex-col gap-3 text-sm">
        {quote.link ? (
          <>
            <bdi dir="ltr" className="break-all rounded-md bg-muted px-2 py-1.5 font-mono text-xs">
              {quote.link.url}
            </bdi>
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="text-muted-foreground">{m.quote_link_expires({ date: formatDueDate(quote.link.expiresAt) })}</span>
              <span className="flex gap-2">
                {quote.status !== 'withdrawn' && (
                  <Button size="sm" variant="outline" onClick={() => void copyText(quote.link!.url, m.quote_link_copied())}>
                    <Icon icon={Copy01Icon} />
                    {m.copy()}
                  </Button>
                )}
                <Button
                  size="sm"
                  variant="destructive-outline"
                  onClick={() =>
                    setAction({
                      title: m.quote_revoke_title(),
                      description: m.quote_revoke_description(),
                      submitLabel: m.quote_revoke_submit(),
                      destructive: true,
                      reason: false,
                      done: m.quote_activity_link_revoked(),
                      run: () => api.revokeViewLink(quote.pid),
                    })
                  }
                >
                  {m.quote_revoke_submit()}
                </Button>
              </span>
            </div>
          </>
        ) : (
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-muted-foreground">{m.quote_no_link()}</span>
            {!closed && (
              <Button size="sm" variant="outline" onClick={() => void create()}>
                {m.quote_create_link()}
              </Button>
            )}
          </div>
        )}
      </CardPanel>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </Card>
  )
}
