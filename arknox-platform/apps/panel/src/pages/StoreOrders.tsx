import { ArrowRight01Icon, Download04Icon, Invoice01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDateTime, formatDay, formatMoney, formatNumber } from '../format'
import { getLocale } from '../paraglide/runtime'
import { m } from '../paraglide/messages'
import { paymentsSource } from '../payments/source'
import { useSource } from '../projects/useSource'
import { storeError } from '../store/errors'
import { storeSource, type OrderState, type StoreOrder } from '../store/source'
import { LoadFailure, Message, Page, Section, surface } from '../shell/Page'
import { usePanel } from '../shell/panel'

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
          <Message icon={Invoice01Icon} title={m.store_no_orders()} />
        </div>
      )}
      {!!data?.length && (
        <ul className={`${surface} overflow-hidden`}>
          {data.map((order) => (
            <li key={order.pid} className="border-b last:border-b-0">
              <Link
                to={`/o/${org}/store/orders/${order.pid}`}
                className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-3 px-4 py-4 -outline-offset-2! hover:bg-stage/60 sm:grid-cols-[1fr_1.5fr_auto_auto_1.25rem] sm:px-6"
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

export function StoreOrderPage() {
  const { current } = usePanel()
  const org = current!.pid
  const { order: orderPid = '' } = useParams()
  const { data, failed, reload } = useSource(`${org}/${orderPid}`, (key) => {
    const [organization, order] = key.split('/')
    return storeSource.order(organization!, order!)
  })
  const back = { to: `/o/${org}/store/orders`, label: m.store_my_orders() }
  return (
    <Page title={data ? m.store_order_title({ number: data.number }) : m.store_my_orders()} back={back}>
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && <Skeleton role="status" aria-label={m.loading()} className="h-64 rounded-xl motion-reduce:animate-none" />}
      {data && <OrderView order={data} reload={reload} />}
    </Page>
  )
}

function OrderView({ order, reload }: { order: StoreOrder; reload: () => void }) {
  const { current, notify } = usePanel()
  const org = current!.pid
  const [busy, setBusy] = useState<string>()
  const money = (amount: number) => formatMoney(amount, order.currency)

  async function pay() {
    setBusy('pay')
    try {
      await storeSource.payFromBalance(org, order.pid)
      notify(m.store_paid_now())
      reload()
    } catch (cause) {
      notify(storeError(cause))
    } finally {
      setBusy(undefined)
    }
  }

  async function download(item: string, file: string) {
    setBusy(file)
    try {
      const link = await storeSource.link(org, order.pid, item, file)
      window.location.assign(link.url)
      setTimeout(reload, 1500)
    } catch (cause) {
      notify(storeError(cause))
    } finally {
      setBusy(undefined)
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <section className={`${surface} flex flex-col gap-4 p-5 sm:p-7`}>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <p className="text-muted-foreground">{m.store_placed_on({ date: formatDateTime(order.placedAt) })}</p>
          <StateBadge state={order.state} />
        </div>
        <dl className="grid gap-3 sm:grid-cols-3">
          {[
            { label: m.store_before_tax(), value: money(order.subtotal) },
            { label: m.store_tax_sample(), value: money(order.tax) },
            { label: m.store_total_with_tax(), value: money(order.total) },
          ].map((row) => (
            <div key={row.label} className="flex flex-col gap-0.5">
              <dt className="text-sm text-muted-foreground">{row.label}</dt>
              <dd className="text-xl font-bold tabular-nums">
                <bdi>{row.value}</bdi>
              </dd>
            </div>
          ))}
        </dl>
        {order.state === 'awaiting_payment' && (
          <div className="flex flex-wrap gap-2">
            <Button loading={busy === 'pay'} onClick={() => void pay()}>
              {m.store_pay_balance()}
            </Button>
            <Button variant="outline" render={<Link to={`/o/${org}/projects/${order.projectPid}`} />}>
              {m.store_pay_other()}
            </Button>
          </div>
        )}
        {order.note && order.state !== 'paid' && <p className="text-sm text-muted-foreground">{order.note}</p>}
      </section>

      <Section
        title={m.store_downloads()}
        description={
          order.state === 'paid' && order.downloadsUntil
            ? m.store_downloads_open({ date: formatDateTime(order.downloadsUntil) })
            : m.store_downloads_after_payment()
        }
      >
        <ul className="flex flex-col gap-5">
          {order.items.map((item) => (
            <li key={item.pid} className="flex flex-col gap-2">
              <p className="flex justify-between gap-3 font-semibold">
                <bdi>{item.title}</bdi>
                <bdi className="tabular-nums">{money(item.price)}</bdi>
              </p>
              <ul className="divide-y rounded-lg border">
                {item.files.map((file) => {
                  const left = item.downloadLimit - file.downloads
                  return (
                    <li key={file.pid} className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
                      <span className="flex min-w-0 flex-col">
                        <bdi className="truncate">{file.name}</bdi>
                        <span className="text-xs text-muted-foreground">
                          {formatSize(file.size)} · {m.store_downloads_left({ count: formatNumber(Math.max(0, left)) })}
                        </span>
                      </span>
                      <Button size="sm" variant="outline" disabled={order.state !== 'paid' || left <= 0} loading={busy === file.pid} onClick={() => void download(item.pid, file.pid)}>
                        <HugeiconsIcon icon={Download04Icon} aria-hidden="true" />
                        {m.store_download()}
                      </Button>
                    </li>
                  )
                })}
              </ul>
            </li>
          ))}
        </ul>
      </Section>

      {order.receipts.length > 0 && (
        <Section title={m.store_receipts()}>
          <ul className="flex flex-wrap gap-2">
            {order.receipts.map((receipt) => (
              <li key={receipt.paymentPid}>
                <Button variant="outline" size="sm" render={<a href={paymentsSource.receiptUrl(org, order.projectPid, receipt.paymentPid)} />}>
                  {m.store_receipt_of({ date: formatDay(receipt.paidOn) })}
                </Button>
              </li>
            ))}
          </ul>
        </Section>
      )}
    </div>
  )
}
