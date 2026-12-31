import { Copy01Icon, Mail01Icon, MailOpen01Icon, Tick02Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useEffect, useState, type ReactNode } from 'react'
import { useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetPanel, SheetPopup, SheetTitle } from '@/components/ui/sheet'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../auth/AuthLayout'
import { useSubmit } from '../auth/useSubmit'
import { copyText } from '../copyText'
import { DataTable } from '../components/DataTable'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { EmptyState, LoadFailure } from '../components/states'
import { api, contactStatuses, type ContactMessage, type ContactMessageSummary, type ContactStatus } from '../data'
import { formatCountry, formatDateTime, formatRelative } from '../format'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { useStaff } from '../session'
import { useLoad } from '../useLoad'
import { usePageTitle } from '../usePageTitle'
import { NotFound } from './NotFound'

type Tab = ContactStatus | 'all'
const tabs: readonly Tab[] = [...contactStatuses, 'all']
const tabLabel: Record<Tab, () => string> = { new: m.messages_tab_new, handled: m.messages_tab_handled, all: m.messages_tab_all }
const statusLabel: Record<ContactStatus, () => string> = { new: m.messages_status_new, handled: m.messages_status_handled }
const emptyTitle: Record<Tab, () => string> = { new: m.messages_empty_new, handled: m.messages_empty_handled, all: m.messages_empty_all }
const serviceLabel: Record<string, () => string> = {
  'App Development': m.service_app_development,
  'Web Development': m.service_web_development,
  'Source Code Purchase': m.service_source_code_purchase,
  Consultation: m.service_consultation,
  Other: m.service_other,
}
const labelOfService = (service: string) => (serviceLabel[service] ?? (() => service))()
const MAX_PAGE = 10_000

export function Messages() {
  const staff = useStaff()
  return can(staff.role, 'support_actions') ? <Screen /> : <NotFound />
}

function StatusBadge({ status }: { status: ContactStatus }) {
  return (
    <Badge variant={status === 'new' ? 'info' : 'secondary'}>
      <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />
      {statusLabel[status]()}
    </Badge>
  )
}

function When({ at }: { at: string }) {
  return (
    <time dateTime={at} title={formatDateTime(at)} className="tabular-nums">
      {formatRelative(at)}
    </time>
  )
}

function Screen() {
  usePageTitle(m.nav_messages())
  const [params, setParams] = useSearchParams()
  const tab = tabs.find((value) => value === params.get('status')) ?? 'new'
  const page = Math.min(MAX_PAGE, Math.max(1, Math.floor(Number(params.get('page'))) || 1))
  const open = params.get('message')
  const list = useLoad(() => api.contactMessages({ status: tab === 'all' ? undefined : tab, page }), `${tab}:${page}`)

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

  const lastPage = list.data ? Math.max(1, Math.ceil(list.data.total / list.data.pageSize)) : undefined
  const movePageTo = lastPage !== undefined && page > lastPage ? lastPage : undefined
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

  const columns: ColumnDef<ContactMessageSummary>[] = [
    { id: 'name', header: m.messages_column_name(), cell: ({ row }) => <span className="font-medium">{row.original.name}</span> },
    { id: 'service', header: m.messages_column_service(), cell: ({ row }) => labelOfService(row.original.service) },
    { id: 'received', header: m.messages_column_received(), cell: ({ row }) => <When at={row.original.createdAt} /> },
    { id: 'status', header: m.messages_column_status(), cell: ({ row }) => <StatusBadge status={row.original.status} /> },
  ]

  return (
    <>
      <PageHeader title={m.nav_messages()} description={m.messages_description()} />
      <div className="max-w-full overflow-x-auto">
        <Tabs value={tab} onValueChange={(value) => update({ status: value === 'new' ? undefined : (value as string), message: undefined })}>
          <TabsList>
            {tabs.map((value) => (
              <TabsTab key={value} value={value}>
                {tabLabel[value]()}
              </TabsTab>
            ))}
          </TabsList>
        </Tabs>
      </div>
      <DataTable
        label={m.nav_messages()}
        columns={columns}
        rows={list.loading && !list.data ? undefined : list.data?.items}
        rowId={(row) => row.pid}
        onOpen={(row) => update({ message: row.pid }, true)}
        paging={{
          page,
          pageSize: list.data?.pageSize ?? 20,
          total: list.data?.total ?? 0,
          onPageChange: (next) => update({ page: String(next), message: undefined }, true),
        }}
        failure={list.error && <LoadFailure error={list.error} onRetry={list.reload} />}
        empty={<EmptyState icon={tab === 'handled' ? MailOpen01Icon : Mail01Icon} title={emptyTitle[tab]()} description={m.messages_empty_description()} />}
        renderCard={(item) => (
          <div className="flex flex-col gap-2">
            <div className="flex items-start justify-between gap-3">
              <span className="font-medium">{item.name}</span>
              <StatusBadge status={item.status} />
            </div>
            <div className="flex items-center justify-between gap-3 text-muted-foreground text-sm">
              <span>{labelOfService(item.service)}</span>
              <When at={item.createdAt} />
            </div>
          </div>
        )}
      />
      <Sheet open={!!open} onOpenChange={(next) => !next && update({ message: undefined }, true)}>
        <SheetPopup>{open && <Detail key={open} pid={open} onChanged={list.reload} />}</SheetPopup>
      </Sheet>
    </>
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

function Detail({ pid, onChanged }: { pid: string; onChanged: () => void }) {
  const loaded = useLoad(() => api.contactMessage(pid), pid)
  const [handled, setHandled] = useState<ContactMessage>()
  const item = handled ?? loaded.data
  const handle = useSubmit(async () => {
    setHandled(await api.handleContactMessage(pid))
    toastManager.add({ type: 'success', title: m.message_marked_done() })
    onChanged()
  })
  if (loaded.error) return <LoadFailure error={loaded.error} onRetry={loaded.reload} className="py-10" />
  if (!item) return <Skeleton className="m-6 h-40" />
  return (
    <>
      <SheetHeader>
        <SheetTitle>{item.name}</SheetTitle>
        <SheetDescription>{m.message_detail_description()}</SheetDescription>
      </SheetHeader>
      <SheetPanel className="flex flex-col gap-5">
        <dl className="divide-y">
          <Fact label={m.messages_column_status()}>
            <StatusBadge status={item.status} />
          </Fact>
          <Fact label={m.message_field_email()}>
            <span className="flex flex-wrap items-center gap-2">
              <bdi dir="ltr" className="break-all">
                {item.email}
              </bdi>
              <Button variant="ghost" size="icon-xs" aria-label={m.copy()} onClick={() => void copyText(item.email)}>
                <Icon icon={Copy01Icon} />
              </Button>
            </span>
          </Fact>
          <Fact label={m.message_field_phone()}>
            <bdi dir="ltr">{item.phone}</bdi>
          </Fact>
          <Fact label={m.message_field_service()}>{labelOfService(item.service)}</Fact>
          {item.country && <Fact label={m.message_field_country()}>{formatCountry(item.country)}</Fact>}
          <Fact label={m.message_field_received()}>
            <time dateTime={item.createdAt}>{formatDateTime(item.createdAt)}</time>
          </Fact>
          {item.handledAt && (
            <Fact label={m.message_field_handled()}>
              <time dateTime={item.handledAt}>{formatDateTime(item.handledAt)}</time>
            </Fact>
          )}
        </dl>
        <div className="flex flex-col gap-1.5">
          <h3 className="font-medium text-sm">{m.message_field_message()}</h3>
          <p className="whitespace-pre-wrap break-words rounded-lg bg-muted p-3 text-sm">{item.message}</p>
        </div>
        <AuthError error={handle.error} message={handle.message} />
      </SheetPanel>
      <SheetFooter>
        <Button variant="outline" render={<a href={`mailto:${encodeURIComponent(item.email)}`} />}>
          <Icon icon={Mail01Icon} />
          {m.message_reply_email()}
        </Button>
        {item.status === 'new' && (
          <Button loading={handle.busy} onClick={() => void handle.submit()}>
            <Icon icon={Tick02Icon} />
            {m.message_mark_handled()}
          </Button>
        )}
      </SheetFooter>
    </>
  )
}
