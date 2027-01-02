import {
  ArrowRight01Icon,
  CheckmarkCircle02Icon,
  Download04Icon,
  File02Icon,
  Invoice01Icon,
  ShoppingBag02Icon,
  ShoppingCart01Icon,
  Tick02Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Label } from '@/components/ui/label'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { Skeleton } from '@/components/ui/skeleton'
import { ApiError } from '../api'
import { balanceSource } from '../balance/source'
import { formatMoney, formatPercent } from '../format'
import { m } from '../paraglide/messages'
import { taxOn } from '../projects/totals'
import { useSource } from '../projects/useSource'
import { LoadFailure, NotFound, Page } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { storeError } from '../store/errors'
import { readCart, storeSource, writeCart } from '../store/source'

const loadProducts = () => storeSource.products()

export function StoreProductPage() {
  const { current, notify } = usePanel()
  const { slug = '' } = useParams()
  const navigate = useNavigate()
  const org = current!.pid
  const back = { to: `/o/${org}/store`, label: m.menu_store() }

  const catalog = useSource('catalog', loadProducts)
  const orders = useSource(org, storeSource.orders)
  const wallet = useSource(org, balanceSource.wallet)

  const [activeImage, setActiveImage] = useState(0)
  const [cart, setCart] = useState<string[]>(() => readCart(org))
  const [pay, setPay] = useState<'balance' | 'later'>('later')
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
  const request = useRef<{ what: string; key: string } | undefined>(undefined)

  const product = catalog.data?.find((item) => item.slug === slug)
  const heldOrder = product
    ? (() => {
        for (const order of orders.data ?? []) {
          if (order.state !== 'paid' && order.state !== 'awaiting_payment') continue
          if (order.items.some((item) => item.productPid === product.pid)) {
            return { state: order.state === 'paid' ? ('owned' as const) : ('open' as const), pid: order.pid }
          }
        }
        return undefined
      })()
    : undefined

  if (catalog.data && !product) return <NotFound />

  if (!product) {
    return (
      <Page title={m.menu_store()} back={back}>
        {catalog.failed ? (
          <LoadFailure message={m.error_generic()} onRetry={catalog.reload} />
        ) : (
          <div role="status" aria-label={m.loading()} className="grid gap-6 lg:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
            <Skeleton className="aspect-video rounded-xl motion-reduce:animate-none" />
            <Skeleton className="h-96 rounded-xl motion-reduce:animate-none" />
          </div>
        )}
      </Page>
    )
  }

  const inCart = cart.includes(product.pid)
  const tax = taxOn(product.price, product.taxRateBp)
  const total = product.price + tax
  const available = wallet.data?.balances.find((entry) => entry.currency === product.currency)?.amount ?? 0
  const images = product.images ?? []
  const shownImage = images[activeImage] ?? images[0]

  const toggleCart = () => {
    const next = inCart ? cart.filter((id) => id !== product.pid) : [...cart, product.pid]
    setCart(next)
    writeCart(org, next)
    notify(inCart ? m.store_cart() : m.store_in_cart(), 'info')
  }

  async function buyNow() {
    if (!product) return
    setBusy(true)
    setProblem('')
    const what = `${product.pid}|${pay}|${total}|${product.currency}`
    if (request.current?.what !== what) request.current = { what, key: crypto.randomUUID() }
    try {
      const placed = await storeSource.place(
        org,
        { products: [product.pid], pay, expectedTotal: total, currency: product.currency },
        request.current.key,
      )
      if (inCart) {
        const next = cart.filter((id) => id !== product.pid)
        setCart(next)
        writeCart(org, next)
      }
      notify(m.store_order_placed(), 'success')
      await navigate(`/o/${org}/store/orders/${placed.pid}`)
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'price_changed') {
        request.current = undefined
        catalog.reload()
      }
      const message = storeError(cause)
      setProblem(message)
      notify(message, 'error')
    } finally {
      setBusy(false)
    }
  }

  return (
    <Page
      title={product.title}
      description={product.category?.name}
      back={back}
      action={
        <Button variant="outline" size="sm" render={<Link to={`/o/${org}/store/orders`} />}>
          <HugeiconsIcon icon={Invoice01Icon} className="size-4" aria-hidden="true" />
          {m.store_my_orders()}
        </Button>
      }
    >
      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
        <div className="flex min-w-0 flex-col gap-6">
          <Card className="overflow-hidden">
            {shownImage ? (
              <img src={shownImage} alt={product.title} className="aspect-video w-full bg-muted/40 object-cover" />
            ) : (
              <div className="grid aspect-video w-full place-items-center bg-muted/40 text-muted-foreground">
                <HugeiconsIcon icon={ShoppingBag02Icon} className="size-14" aria-hidden="true" />
              </div>
            )}
            {images.length > 1 && (
              <div className="flex gap-2 overflow-x-auto border-t bg-muted/20 p-3">
                {images.map((url, idx) => (
                  <button
                    key={url}
                    type="button"
                    onClick={() => setActiveImage(idx)}
                    className={`relative h-14 w-24 shrink-0 cursor-pointer overflow-hidden rounded-lg border-2 transition-colors ${
                      idx === activeImage ? 'border-primary' : 'border-transparent opacity-75 hover:opacity-100'
                    }`}
                  >
                    <img src={url} alt="" className="size-full object-cover" />
                  </button>
                ))}
              </div>
            )}
          </Card>

          <Card className="flex flex-col gap-5 p-5 sm:p-6">
            <div className="flex flex-col gap-2">
              <h2 className="text-base font-semibold">{m.store_details()}</h2>
              <p className="text-sm leading-relaxed whitespace-pre-line text-muted-foreground wrap-anywhere">
                {product.description || product.summary}
              </p>
            </div>

            <div className="border-t pt-4">
              <h3 className="mb-3 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
                {m.store_included_title()}
              </h3>
              <ul className="grid gap-2.5 text-sm sm:grid-cols-2">
                <li className="flex items-center gap-2.5">
                  <HugeiconsIcon icon={File02Icon} className="size-4 shrink-0 text-primary" aria-hidden="true" />
                  <span>{m.store_details_files({ count: product.files })}</span>
                </li>
                <li className="flex items-center gap-2.5">
                  <HugeiconsIcon icon={Download04Icon} className="size-4 shrink-0 text-primary" aria-hidden="true" />
                  <span>{m.store_downloads_per_file({ count: product.downloadLimit })}</span>
                </li>
                <li className="flex items-center gap-2.5">
                  <HugeiconsIcon icon={CheckmarkCircle02Icon} className="size-4 shrink-0 text-success-foreground" aria-hidden="true" />
                  <span>{m.store_downloads_days({ count: product.downloadDays })}</span>
                </li>
                <li className="flex items-center gap-2.5">
                  <HugeiconsIcon icon={Invoice01Icon} className="size-4 shrink-0 text-success-foreground" aria-hidden="true" />
                  <span>{m.store_receipt_included()}</span>
                </li>
              </ul>
            </div>
          </Card>
        </div>

        <Card className="flex flex-col gap-5 p-5 sm:p-6 lg:sticky lg:top-20">
          <div className="flex flex-col gap-2">
            {product.category && (
              <Badge variant="secondary" size="sm" className="self-start">
                {product.category.name}
              </Badge>
            )}
            <h2 className="text-xl font-bold tracking-tight wrap-anywhere">
              <bdi>{product.title}</bdi>
            </h2>
            {product.summary && <p className="text-sm text-muted-foreground">{product.summary}</p>}
          </div>

          <dl className="flex flex-col gap-2 rounded-xl border bg-muted/30 p-4 text-sm">
            <div className="flex items-center justify-between gap-3">
              <dt className="text-muted-foreground">{m.store_before_tax()}</dt>
              <dd className="font-medium tabular-nums">
                <bdi>{formatMoney(product.price, product.currency)}</bdi>
              </dd>
            </div>
            <div className="flex items-center justify-between gap-3">
              <dt className="text-muted-foreground">{m.store_tax_line({ rate: formatPercent(product.taxRateBp / 10_000) })}</dt>
              <dd className="font-medium tabular-nums">
                <bdi>{formatMoney(tax, product.currency)}</bdi>
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3 border-t pt-2.5">
              <dt className="font-semibold">{m.store_total_with_tax()}</dt>
              <dd className="text-2xl font-bold tracking-tight tabular-nums">
                <bdi>{formatMoney(total, product.currency)}</bdi>
              </dd>
            </div>
          </dl>

          {heldOrder ? (
            <div className="flex flex-col gap-3 rounded-xl border bg-muted/25 p-4">
              <Badge variant={heldOrder.state === 'owned' ? 'success' : 'warning'} size="lg" className="self-start">
                {heldOrder.state === 'owned' ? m.store_owned() : m.store_in_open_order()}
              </Badge>
              <Button variant="outline" render={<Link to={`/o/${org}/store/orders/${heldOrder.pid}`} />}>
                {m.store_view_orders()}
                <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" aria-hidden="true" />
              </Button>
            </div>
          ) : (
            <div className="flex flex-col gap-4">
              <RadioGroup
                value={pay}
                onValueChange={(value) => {
                  setPay(value as 'balance' | 'later')
                  setProblem('')
                }}
                className="gap-2.5"
              >
                <Label className="flex cursor-pointer items-start gap-2.5 rounded-lg border bg-background p-3 hover:bg-muted/30">
                  <Radio value="balance" disabled={available < total} />
                  <span className="flex flex-col gap-0.5">
                    <span className="text-sm font-semibold">{m.store_pay_balance()}</span>
                    <span className="text-xs font-normal text-muted-foreground">
                      {m.store_balance_available({ amount: formatMoney(available, product.currency) })}
                    </span>
                  </span>
                </Label>
                <Label className="flex cursor-pointer items-start gap-2.5 rounded-lg border bg-background p-3 hover:bg-muted/30">
                  <Radio value="later" />
                  <span className="flex flex-col gap-0.5">
                    <span className="text-sm font-semibold">{m.store_pay_later()}</span>
                    <span className="text-xs font-normal text-muted-foreground">{m.store_pay_later_hint()}</span>
                  </span>
                </Label>
              </RadioGroup>

              {problem && (
                <p role="alert" className="text-sm font-medium text-destructive-foreground">
                  {problem}
                </p>
              )}

              <div className="flex flex-col gap-2">
                <Button size="lg" className="w-full font-semibold" loading={busy} disabled={pay === 'balance' && available < total} onClick={() => void buyNow()}>
                  {m.store_buy_now()}
                  <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" aria-hidden="true" />
                </Button>
                <Button variant={inCart ? 'outline' : 'secondary'} className="w-full" onClick={toggleCart} aria-pressed={inCart}>
                  <HugeiconsIcon icon={inCart ? Tick02Icon : ShoppingCart01Icon} className="size-4" aria-hidden="true" />
                  {inCart ? m.store_in_cart() : m.store_add_to_cart()}
                </Button>
              </div>
            </div>
          )}

          <p className="border-t pt-3 text-center text-xs text-muted-foreground">
            {m.store_instant_delivery()} · {m.store_tax_sample_note()}
          </p>
        </Card>
      </div>
    </Page>
  )
}
