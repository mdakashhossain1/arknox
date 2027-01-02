import { ArrowRight01Icon, Download04Icon, Invoice01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPopup,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { ApiError } from '../api'
import { formatDateTime, formatDay, formatMoney } from '../format'
import { getLocale } from '../paraglide/runtime'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { downloadErrors, payErrors, storeError } from '../store/errors'
import { storeSource, type OrderState, type StoreOrder } from '../store/source'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, NotFound, Page, Section, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { ReceiptDownload } from './ReceiptDownload'

const stateLabel = {
  awaiting_payment: m.store_state_awaiting_payment,
  paid: m.store_state_paid,
  cancelled: m.store_state_cancelled,
  refunded: m.store_state_refunded,
}
const stateVariant = { awaiting_payment: 'warning', paid: 'success', cancelled: 'secondary', refunded: 'info' } as const

function StateBadge({ state, className }: { state: OrderState; className?: string }) {
  return (
    <Badge variant={stateVariant[state]} className={className}>
      {stateLabel[state]()}
    </Badge>
  )
}

export function StoreOrders() {
  const { current } = usePanel()
  const org = current!.pid
  const { data, failed, reload } = useSource(org, storeSource.orders)
  const back = { to: `/o/${org}/store`, label: m.menu_store() }
  return (
    <Page title={m.store_my_orders()} back={back}>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && <Skeleton role="status" aria-label={m.loading()} className="h-40 rounded-xl motion-reduce:animate-none" />}
      {data?.length === 0 && (
        <div className={surface}>
          <EmptyState icon={Invoice01Icon} title={m.store_no_orders()} />
        </div>
      )}
      {!!data?.length && (
        <ul className={`${surface} overflow-hidden`}>
          {data.map((order) => (
            <li key={order.pid} className="border-b last:border-b-0">
              <Link
                to={`/o/${org}/store/orders/${order.pid}`}
                className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-3 px-4 py-4 -outline-offset-2! transition-colors hover:bg-muted/30 sm:grid-cols-[1fr_1.5fr_auto_auto_1.25rem] sm:px-6"
              >
                <bdi dir="ltr" className="justify-self-start font-bold">{order.number}</bdi>
                <span className="truncate text-muted-foreground max-sm:hidden">{order.items.map((item) => item.title).join(', ')}</span>
                <bdi className="tabular-nums">{formatMoney(order.total, order.currency)}</bdi>
                {/* On a phone it wraps under the number; it keeps its own width there. */}
                <StateBadge state={order.state} className="justify-self-start" />
                <HugeiconsIcon icon={ArrowRight01Icon} className="hidden size-5 text-muted-foreground sm:block rtl:-scale-x-100" aria-hidden="true" />
              </Link>
            </li>
          ))}
        </ul>
      )}
    </Page>
  )
}

const formatSize = (bytes: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'unit', unit: bytes >= 1_048_576 ? 'megabyte' : 'kilobyte', maximumFractionDigits: 1 }).format(
    bytes >= 1_048_576 ? bytes / 1_048_576 : bytes / 1024,
  )

function loadOrder(key: string) {
  const [organization, order] = key.split('/')
  return storeSource.order(organization!, order!)
}

const hasPassed = (time: string) => Date.parse(time) <= Date.now()

export function StoreOrderPage() {
  const { current } = usePanel()
  const org = current!.pid
  const { order: orderPid = '' } = useParams()
  const { data, failed, cause, reload } = useSource(`${org}/${orderPid}`, loadOrder)
  const back = { to: `/o/${org}/store/orders`, label: m.store_my_orders() }
  if (!data && cause instanceof ApiError && cause.status === 404) return <NotFound />

  return (
    <Page title={data ? m.store_order_title({ number: data.number }) : m.store_my_orders()} back={back}>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && <Skeleton role="status" aria-label={m.loading()} className="h-64 rounded-xl motion-reduce:animate-none" />}
      {data && <OrderView order={data} reload={reload} />}
    </Page>
  )
}

const downloadsText: Record<OrderState, () => string> = {
  awaiting_payment: m.store_downloads_after_payment,
  paid: m.store_downloads_open,
  cancelled: m.store_error_closed,
  refunded: m.store_error_closed,
}

const Problem = ({ text, className = '' }: { text: string; className?: string }) => (
  <p role="alert" className={`text-sm text-destructive-foreground ${className}`}>
    {text}
  </p>
)

function OrderView({ order, reload }: { order: StoreOrder; reload: () => void }) {
  const { current, notify } = usePanel()
  const org = current!.pid
  const [busy, setBusy] = useState<string>()
  /** What went wrong, shown beside the button that caused it: `pay` or a file's id. */
  const [problem, setProblem] = useState<{ at: string; text: string }>()
  const money = (amount: number) => formatMoney(amount, order.currency)

  async function pay() {
    setBusy('pay')
    setProblem(undefined)
    try {
      await storeSource.payFromBalance(org, order.pid)
      notify(m.store_paid_now(), 'success')
    } catch (cause) {
      setProblem({ at: 'pay', text: storeError(cause, payErrors) })
    } finally {
      reload()
      setBusy(undefined)
    }
  }

  const [cancelling, setCancelling] = useState(false)

  async function cancelOrder() {
    setBusy('cancel')
    setProblem(undefined)
    try {
      await storeSource.cancel(org, order.pid)
      notify(m.store_cancelled_now(), 'success')
      setCancelling(false)
    } catch (cause) {
      setProblem({ at: 'pay', text: storeError(cause, payErrors) })
      setCancelling(false)
    } finally {
      reload()
      setBusy(undefined)
    }
  }

  async function download(item: string, file: string) {
    setBusy(file)
    setProblem(undefined)
    try {
      const link = await storeSource.link(org, order.pid, item, file)
      window.location.assign(link.url)
      setTimeout(reload, 1500)
    } catch (cause) {
      setProblem({ at: file, text: storeError(cause, downloadErrors) })
      reload()
    } finally {
      setBusy(undefined)
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <section className={`${surface} overflow-hidden`}>
        <div className="flex flex-wrap items-center justify-between gap-3 border-b bg-muted/20 px-5 py-3.5 sm:px-6">
          <p className="text-sm text-muted-foreground">{m.store_placed_on({ date: formatDateTime(order.placedAt) })}</p>
          <StateBadge state={order.state} />
        </div>
        <dl className="grid gap-px bg-border sm:grid-cols-3">
          {[
            { label: m.store_before_tax(), value: money(order.subtotal) },
            { label: m.store_tax_sample(), value: money(order.tax) },
            { label: m.store_total_with_tax(), value: money(order.total) },
          ].map((row) => (
            <div key={row.label} className="flex flex-col gap-0.5 bg-card p-4 sm:p-5">
              <dt className="text-sm text-muted-foreground">{row.label}</dt>
              <dd className="text-xl font-bold tabular-nums">
                <bdi>{row.value}</bdi>
              </dd>
            </div>
          ))}
        </dl>
        {order.state === 'awaiting_payment' && (
          <div className="flex flex-wrap gap-2 border-t px-5 py-4 sm:px-6">
            <Button loading={busy === 'pay'} onClick={() => void pay()}>
              {m.store_pay_balance()}
            </Button>
            <Button variant="outline" render={<Link to={`/o/${org}/projects/${order.projectPid}`} />}>
              {m.store_pay_other()}
            </Button>
            <Button variant="ghost" className="text-destructive-foreground" onClick={() => setCancelling(true)}>
              {m.store_cancel_order()}
            </Button>
          </div>
        )}
        {problem?.at === 'pay' && <Problem text={problem.text} className="border-t px-5 py-3 sm:px-6" />}
      </section>

      <AlertDialog open={cancelling} onOpenChange={(open) => busy !== 'cancel' && setCancelling(open)}>
        <AlertDialogPopup>
          <AlertDialogHeader>
            <AlertDialogTitle>{m.store_cancel_title({ number: order.number })}</AlertDialogTitle>
            <AlertDialogDescription>{m.store_cancel_text()}</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogClose render={<Button variant="ghost" />} disabled={busy === 'cancel'}>
              {m.store_cancel_keep()}
            </AlertDialogClose>
            <Button variant="destructive" loading={busy === 'cancel'} onClick={() => void cancelOrder()}>
              {m.store_cancel_order()}
            </Button>
          </AlertDialogFooter>
        </AlertDialogPopup>
      </AlertDialog>

      <Section title={m.store_downloads()} description={downloadsText[order.state]()}>
        <ul className="flex flex-col gap-5">
          {order.items.map((item) => {
            const until = order.state === 'paid' ? item.downloadsUntil : undefined
            const ended = !!until && hasPassed(until)
            return (
              <li key={item.pid} className="flex flex-col gap-2">
                <p className="flex justify-between gap-3 font-semibold">
                  <bdi>{item.title}</bdi>
                  <bdi className="tabular-nums">{money(item.price)}</bdi>
                </p>
                {until && (
                  <p className="text-sm text-muted-foreground">
                    {ended
                      ? m.store_downloads_ended({ date: formatDateTime(until) })
                      : m.store_downloads_until({ date: formatDateTime(until) })}
                  </p>
                )}
                <ul className="divide-y rounded-lg border">
                  {item.files.map((file) => {
                    const left = item.downloadLimit - file.downloads
                    return (
                      <li key={file.pid} className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
                        <span className="flex min-w-0 flex-col">
                          <bdi className="truncate">{file.name}</bdi>
                          <span className="text-xs text-muted-foreground">
                            {formatSize(file.size)} · {m.store_downloads_left({ count: Math.max(0, left) })}
                          </span>
                        </span>
                        <Button size="sm" variant="outline" disabled={order.state !== 'paid' || ended || left <= 0} loading={busy === file.pid} onClick={() => void download(item.pid, file.pid)}>
                          <HugeiconsIcon icon={Download04Icon} aria-hidden="true" />
                          {m.store_download()}
                        </Button>
                        {problem?.at === file.pid && <Problem text={problem.text} className="basis-full" />}
                      </li>
                    )
                  })}
                </ul>
              </li>
            )
          })}
        </ul>
      </Section>

      {order.receipts.length > 0 && (
        <Section title={m.store_receipts()}>
          <ul className="flex flex-wrap gap-2">
            {order.receipts.map((receipt) => (
              <li key={receipt.paymentPid}>
                <ReceiptDownload projectPid={order.projectPid} paymentPid={receipt.paymentPid} variant="outline">
                  {m.store_receipt_of({ date: formatDay(receipt.paidOn) })}
                </ReceiptDownload>
              </li>
            ))}
          </ul>
        </Section>
      )}
    </div>
  )
}
