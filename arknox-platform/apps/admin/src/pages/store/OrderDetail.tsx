import { Download04Icon, Folder01Icon, Search01Icon } from '@hugeicons/core-free-icons'
import { useState, type ReactNode } from 'react'
import { Link, useParams } from 'react-router'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { toastManager } from '@/components/ui/toast'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { Section } from '../../components/Section'
import { EmptyState, LoadFailure } from '../../components/states'
import { storeApi, type Order } from '../../data/store'
import { formatDate, formatDateTime, formatFileSize, formatMoney, formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { OrderStateBadge } from './parts'

export function OrderDetail() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

function Page() {
  const { pid = '' } = useParams()
  const { data, error, reload } = useLoad(() => storeApi.order(pid), `store-order:${pid}`)
  usePageTitle(data?.number ?? m.nav_store())
  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/store?tab=orders" />}>{m.store_orders()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>
            <bdi>{data?.number ?? '…'}</bdi>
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
            <EmptyState icon={Search01Icon} title={errorText.not_found()} description={m.not_found_hint()} />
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
        <Skeleton className="h-12 w-72" />
        <Skeleton className="h-72 rounded-2xl" />
      </div>
    )
  }
  return <Folder order={data} reload={reload} crumbs={crumbs} />
}

type Change = 'cancelled' | 'refunded' | 'open'

function Folder({ order, reload, crumbs }: { order: Order; reload: () => void; crumbs: ReactNode }) {
  const [change, setChange] = useState<Change>()
  const [note, setNote] = useState('')
  const [busy, setBusy] = useState<string>()
  const money = (amount: number) => formatMoney(amount, order.currency)
  const canDownload = order.state === 'paid'

  async function download(item: string, file: string, name: string) {
    setBusy(file)
    try {
      const url = await storeApi.downloadFile(order.pid, item, file)
      const link = document.createElement('a')
      link.href = url
      link.download = name
      link.click()
      setTimeout(() => URL.revokeObjectURL(url), 30_000)
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    } finally {
      setBusy(undefined)
    }
  }

  const stats = [
    { label: m.store_subtotal(), value: money(order.subtotal) },
    { label: m.tax(), value: money(order.tax) },
    { label: m.store_total_with_tax(), value: money(order.total) },
    { label: m.money_paid(), value: money(order.paid), note: order.paidAt ? formatDateTime(order.paidAt) : undefined },
  ]
  const confirm = change && {
    cancelled: { title: m.store_cancel_order(), text: m.store_cancel_order_hint(), destructive: true },
    refunded: { title: m.store_mark_refunded(), text: m.store_mark_refunded_hint(), destructive: true },
    open: { title: m.store_reopen_order(), text: m.store_reopen_order_hint(), destructive: false },
  }[change]

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 flex-col gap-1">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <h1 className="font-semibold text-2xl tracking-tight" dir="ltr">
                {order.number}
              </h1>
              <OrderStateBadge state={order.state} />
            </div>
            <p className="text-muted-foreground text-sm">
              {order.client?.name} ·{' '}
              {order.placedBy
                ? m.store_placed_by({ name: order.placedBy, date: formatDate(order.placedAt) })
                : m.store_placed_by_deleted({ date: formatDate(order.placedAt) })}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" render={<Link to={`/projects/${order.projectPid}`} />}>
              <Icon icon={Folder01Icon} />
              {m.store_open_bill()}
            </Button>
            {order.state === 'awaiting_payment' && (
              <Button variant="outline" onClick={() => setChange('cancelled')}>
                {m.store_cancel_order()}
              </Button>
            )}
            {order.state === 'paid' && (
              <Button variant="outline" onClick={() => setChange('refunded')}>
                {m.store_mark_refunded()}
              </Button>
            )}
            {order.state === 'refunded' && (
              <Button variant="outline" onClick={() => setChange('open')}>
                {m.store_reopen_order()}
              </Button>
            )}
          </div>
        </div>
        {order.note && <p className="text-muted-foreground text-sm">{m.store_status_note({ note: order.note })}</p>}
      </div>

      <Card className="overflow-hidden">
        <dl className="grid grid-cols-2 gap-px bg-border xl:grid-cols-4">
          {stats.map((stat) => (
            <div key={stat.label} className="flex min-w-0 flex-col gap-1 bg-card p-4 sm:p-5">
              <dt className="text-muted-foreground text-sm">{stat.label}</dt>
              <dd className="font-semibold text-lg tabular-nums sm:text-2xl">
                <bdi>{stat.value}</bdi>
              </dd>
              {stat.note && <dd className="text-muted-foreground text-xs">{stat.note}</dd>}
            </div>
          ))}
        </dl>
      </Card>

      <Section title={m.store_items()} description={order.downloadsUntil && !order.items.some((item) => item.downloadsUntil) ? m.store_downloads_until({ date: formatDate(order.downloadsUntil) }) : m.store_items_hint()}>
        <CardPanel className="flex flex-col gap-4">
          {order.items.map((item) => (
            <div key={item.pid} className="flex flex-col gap-2">
              <div className="flex items-center justify-between gap-3">
                <Link to={`/store/products/${item.productPid}`} className="font-semibold hover:underline">
                  {item.title}
                </Link>
                <bdi className="tabular-nums">{money(item.price)}</bdi>
              </div>
              {item.downloadsUntil && <p className="text-muted-foreground text-xs">{m.store_downloads_until({ date: formatDate(item.downloadsUntil) })}</p>}
              <ul className="divide-y rounded-lg border">
                {item.files.map((file) => (
                  <li key={file.pid} className="flex items-center justify-between gap-3 px-3 py-2">
                    <span className="flex min-w-0 flex-col">
                      <bdi className="truncate">{file.name}</bdi>
                      <span className="text-muted-foreground text-xs">
                        {formatFileSize(file.size)} · {m.store_downloads_used({ used: formatNumber(file.downloads), limit: formatNumber(item.downloadLimit) })}
                      </span>
                    </span>
                    <Button variant="ghost" size="sm" disabled={!canDownload} loading={busy === file.pid} onClick={() => void download(item.pid, file.pid, file.name)}>
                      <Icon icon={Download04Icon} />
                      {m.store_download()}
                    </Button>
                  </li>
                ))}
              </ul>
            </div>
          ))}
          {!canDownload && <p className="text-muted-foreground text-xs">{m.store_staff_download_hint()}</p>}
        </CardPanel>
      </Section>

      <Section title={m.store_download_log()} description={m.store_download_log_hint()}>
        <CardPanel>
          {order.downloadLog.length ? (
            <ul className="divide-y text-sm">
              {order.downloadLog.map((row) => (
                <li key={row.pid} className="flex flex-wrap items-center justify-between gap-2 py-2">
                  <bdi className="font-medium">{row.file}</bdi>
                  <span className="text-muted-foreground">
                    <bdi>{row.by === 'staff' ? m.store_by_staff({ name: row.name }) : m.store_by_client({ name: row.name || m.deleted_account() })}</bdi> · {formatDateTime(row.at)}
                  </span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-muted-foreground text-sm">{m.store_no_downloads()}</p>
          )}
        </CardPanel>
      </Section>

      {confirm && change && (
        <FormDialog
          title={confirm.title}
          description={confirm.text}
          submitLabel={confirm.title}
          destructive={confirm.destructive}
          done={m.store_order_saved()}
          blocked={note.trim().length < 3}
          onClose={() => {
            setChange(undefined)
            setNote('')
          }}
          onSubmit={async () => {
            await storeApi.setOrderStatus(order.pid, change, note.trim())
            setNote('')
            reload()
          }}
        >
          <Field name="note">
            <FieldLabel>{m.reason_label()}</FieldLabel>
            <Textarea required minLength={3} maxLength={500} value={note} onChange={(event) => setNote(event.target.value)} />
            <FieldDescription>{m.store_note_hint()}</FieldDescription>
          </Field>
        </FormDialog>
      )}
    </>
  )
}
