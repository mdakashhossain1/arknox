import { Delete02Icon, Invoice01Icon, ShoppingBag02Icon, ShoppingCart01Icon, Tick02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Dialog, DialogDescription, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Label } from '@/components/ui/label'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { Skeleton } from '@/components/ui/skeleton'
import { ApiError } from '../api'
import { balanceSource } from '../balance/source'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { taxOn } from '../projects/totals'
import { useSource } from '../projects/useSource'
import { storeError } from '../store/errors'
import { readCart, storeSource, writeCart, type StoreProduct } from '../store/source'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Message, Page, surface } from '../shell/Page'
import { canManage, usePanel } from '../shell/panel'

const loadProducts = () => storeSource.products()

export function Store() {
  const { current, notify } = usePanel()
  const navigate = useNavigate()
  const org = current!.pid
  const { data, failed, reload } = useSource('catalog', loadProducts)
  const orders = useSource(org, storeSource.orders)
  const wallet = useSource(org, balanceSource.wallet)
  const [cart, setCart] = useState<string[]>(() => readCart(org))
  const [pay, setPay] = useState<'balance' | 'later'>('later')
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
  // One request key per cart and way to pay, so trying the same order again places one.
  const request = useRef<{ what: string; key: string } | undefined>(undefined)

  useEffect(() => writeCart(org, cart), [org, cart])

  const owned = useMemo(() => {
    const held = new Map<string, 'owned' | 'open'>()
    for (const order of orders.data ?? []) {
      if (order.state !== 'paid' && order.state !== 'awaiting_payment') continue
      for (const item of order.items) held.set(item.productPid, order.state === 'paid' ? 'owned' : 'open')
    }
    return held
  }, [orders.data])

  const chosen = (data ?? []).filter((product) => cart.includes(product.pid))
  const currency = chosen[0]?.currency
  const mixed = chosen.some((product) => product.currency !== currency)
  // Tax is worked out once, on the sum, as the server charges it.
  const beforeTax = chosen.reduce((sum, product) => sum + product.price, 0)
  const total = beforeTax + taxOn(beforeTax, chosen[0]?.taxRateBp ?? 0)
  const available = wallet.data?.balances.find((money) => money.currency === currency)?.amount ?? 0

  function toggle(pid: string) {
    setProblem('')
    setCart((items) => (items.includes(pid) ? items.filter((item) => item !== pid) : [...items, pid]))
  }

  function keyFor(what: string) {
    if (request.current?.what !== what) request.current = { what, key: crypto.randomUUID() }
    return request.current.key
  }

  async function checkout() {
    const products = chosen.map((product) => product.pid)
    setBusy(true)
    setProblem('')
    try {
      const placed = await storeSource.place(
        org,
        { products, pay, expectedTotal: total, currency: currency! },
        keyFor([pay, ...products.toSorted()].join()),
      )
      setCart([])
      await navigate(`/o/${org}/store/orders/${placed.pid}`)
      notify(m.store_order_placed(), 'success')
    } catch (cause) {
      setProblem(storeError(cause))
      const code = cause instanceof ApiError ? cause.code : undefined
      if (code === 'price_changed' || code === 'not_found') reload()
      if (code === 'idempotency_mismatch') request.current = undefined
      orders.reload()
      wallet.reload()
    } finally {
      setBusy(false)
    }
  }

  return (
    <Page
      title={m.menu_store()}
      description={m.store_description()}
      action={
        <Button variant="outline" render={<Link to={`/o/${org}/store/orders`} />}>
          <HugeiconsIcon icon={Invoice01Icon} aria-hidden="true" />
          {m.store_my_orders()}
        </Button>
      }
    >
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
          <Skeleton className="h-72 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-72 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <div className={surface}>
          <EmptyState icon={ShoppingBag02Icon} title={m.store_none()} description={m.store_none_text()} />
        </div>
      )}
      {!!data?.length && (
        <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
          <ul className="grid gap-4 sm:grid-cols-2 2xl:grid-cols-3">
            {data.map((product) => (
              <li key={product.pid}>
                <ProductCard product={product} held={owned.get(product.pid)} inCart={cart.includes(product.pid)} onToggle={() => toggle(product.pid)} />
              </li>
            ))}
          </ul>
          <section aria-labelledby="cart" className={`${surface} flex flex-col gap-4 p-5 xl:sticky xl:top-20`}>
            <h2 id="cart" className="flex items-center gap-2 text-lg font-bold">
              <HugeiconsIcon icon={ShoppingCart01Icon} className="size-5" aria-hidden="true" />
              {m.store_cart()}
            </h2>
            {chosen.length === 0 ? (
              <p className="text-muted-foreground">{m.store_cart_empty()}</p>
            ) : (
              <>
                <ul className="divide-y">
                  {chosen.map((product) => (
                    <li key={product.pid} className="flex items-center justify-between gap-3 py-2">
                      <bdi className="min-w-0 truncate font-semibold">{product.title}</bdi>
                      <span className="flex items-center gap-1">
                        <bdi className="tabular-nums">{formatMoney(product.gross, product.currency)}</bdi>
                        <Button variant="ghost" size="icon-sm" aria-label={m.store_remove_named({ name: product.title })} onClick={() => toggle(product.pid)}>
                          <HugeiconsIcon icon={Delete02Icon} aria-hidden="true" />
                        </Button>
                      </span>
                    </li>
                  ))}
                </ul>
                {mixed ? (
                  <p role="alert" className="text-sm font-semibold text-destructive-foreground">{m.store_error_currency()}</p>
                ) : (
                  <p className="flex items-baseline justify-between font-bold">
                    <span>{m.store_total_with_tax()}</span>
                    <bdi className="text-xl tabular-nums">{formatMoney(total, currency!)}</bdi>
                  </p>
                )}
                <RadioGroup
                  value={pay}
                  onValueChange={(value) => {
                    setPay(value as 'balance' | 'later')
                    setProblem('')
                  }}
                  className="gap-3"
                >
                  <Label className="flex items-start gap-2">
                    <Radio value="balance" disabled={available < total} />
                    <span className="flex flex-col gap-0.5">
                      {m.store_pay_balance()}
                      <span className="text-sm font-normal text-muted-foreground">
                        {m.store_balance_available({ amount: formatMoney(available, currency ?? 'INR') })}
                      </span>
                    </span>
                  </Label>
                  <Label className="flex items-start gap-2">
                    <Radio value="later" />
                    <span className="flex flex-col gap-0.5">
                      {m.store_pay_later()}
                      <span className="text-sm font-normal text-muted-foreground">{m.store_pay_later_hint()}</span>
                    </span>
                  </Label>
                </RadioGroup>
                <Button loading={busy} disabled={mixed || (pay === 'balance' && available < total)} onClick={() => void checkout()}>
                  {m.store_place_order()}
                </Button>
                <p className="text-xs text-muted-foreground">{m.store_tax_sample_note()}</p>
              </>
            )}
            {/* Beside the button: on a phone the top of the page is far out of sight. */}
            {problem && (
              <p role="alert" className="text-sm font-semibold text-destructive-foreground">
                {problem}
              </p>
            )}
          </section>
        </div>
      )}
    </Page>
  )
}

function ProductCard({ product, held, inCart, onToggle }: { product: StoreProduct; held?: 'owned' | 'open'; inCart: boolean; onToggle: () => void }) {
  const [open, setOpen] = useState(false)
  const action =
    held === 'owned' ? (
      <Badge variant="success">{m.store_owned()}</Badge>
    ) : held === 'open' ? (
      <Badge variant="warning">{m.store_in_open_order()}</Badge>
    ) : (
      <Button size="sm" variant={inCart ? 'outline' : 'default'} onClick={onToggle} aria-pressed={inCart}>
        {inCart && <HugeiconsIcon icon={Tick02Icon} aria-hidden="true" />}
        {inCart ? m.store_in_cart() : m.store_add_to_cart()}
      </Button>
    )
  return (
    <article className={`${surface} flex h-full flex-col overflow-hidden`}>
      {product.images[0] ? (
        <img src={product.images[0]} alt="" className="aspect-video w-full bg-muted/40 object-cover" loading="lazy" />
      ) : (
        <div className="grid aspect-video place-items-center bg-muted/40 text-muted-foreground">
          <HugeiconsIcon icon={ShoppingBag02Icon} className="size-10" aria-hidden="true" />
        </div>
      )}
      <div className="flex flex-1 flex-col gap-3 p-5">
        <div className="flex flex-col gap-1">
          {product.category && <span className="text-xs font-semibold text-muted-foreground">{product.category.name}</span>}
          <h2 className="line-clamp-2 font-bold wrap-anywhere">
            <bdi>{product.title}</bdi>
          </h2>
          {product.summary && <p className="line-clamp-2 text-sm text-muted-foreground">{product.summary}</p>}
        </div>
        <p className="mt-auto text-sm text-muted-foreground">
          {m.store_downloads_per_file({ count: product.downloadLimit })} · {m.store_downloads_days({ count: product.downloadDays })}
        </p>
        <div className="flex items-center justify-between gap-3">
          <bdi className="text-lg font-bold tabular-nums">{formatMoney(product.gross, product.currency)}</bdi>
          <div className="flex items-center gap-2">
            <Button size="sm" variant="ghost" onClick={() => setOpen(true)}>
              {m.store_details()}
            </Button>
            {action}
          </div>
        </div>
      </div>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogPopup className="max-w-2xl">
          <DialogHeader>
            <DialogTitle>
              <bdi>{product.title}</bdi>
            </DialogTitle>
            {product.category && <DialogDescription>{product.category.name}</DialogDescription>}
          </DialogHeader>
          <DialogPanel className="flex flex-col gap-4">
            {product.images.length > 0 && (
              <div className="base-ui-disable-scrollbar flex snap-x gap-2 overflow-x-auto">
                {product.images.map((url) => (
                  <img key={url} src={url} alt="" className="aspect-video w-full max-w-md shrink-0 snap-start rounded-lg bg-muted/40 object-cover" loading="lazy" />
                ))}
              </div>
            )}
            {(product.description || product.summary) && (
              <p className="text-sm leading-relaxed whitespace-pre-line wrap-anywhere">{product.description || product.summary}</p>
            )}
            <ul className="flex flex-col gap-1 text-sm text-muted-foreground">
              <li>{m.store_details_files({ count: product.files })}</li>
              <li>
                {m.store_downloads_per_file({ count: product.downloadLimit })} · {m.store_downloads_days({ count: product.downloadDays })}
              </li>
            </ul>
            <div className="flex items-center justify-between gap-3">
              <bdi className="text-lg font-bold tabular-nums">{formatMoney(product.gross, product.currency)}</bdi>
              {action}
            </div>
          </DialogPanel>
        </DialogPopup>
      </Dialog>
    </article>
  )
}

/**
 * Where the website's Buy button lands: the product goes in the cart of the current organization,
 * or of the first one the person may buy for.
 */
export function StoreAdd() {
  const { current, organizations, openNewOrganization, notify } = usePanel()
  const { slug } = useParams()
  const navigate = useNavigate()
  const { data, failed, reload } = useSource('catalog', loadProducts)
  const org = current && canManage(current) ? current : organizations.find(canManage)
  const orgPid = org?.pid

  useEffect(() => {
    if (!orgPid || !data) return
    const product = data.find((item) => item.slug === slug)
    if (product) writeCart(orgPid, [...readCart(orgPid), product.pid])
    void Promise.resolve(navigate(`/o/${orgPid}/store`, { replace: true })).then(() => {
      if (!product) notify(m.store_product_gone(), 'warning')
    })
  }, [orgPid, data, slug, navigate, notify])

  if (!org) {
    return (
      <Page title={m.menu_store()}>
        <div className={surface}>
          <Message icon={ShoppingBag02Icon} title={organizations.length ? m.store_managers_only() : m.organization_none()}>
            <p className="px-6 text-muted-foreground">
              {organizations.length ? m.store_managers_only_text() : m.store_needs_organization()}
            </p>
            <Button onClick={openNewOrganization}>{m.organization_new()}</Button>
          </Message>
        </div>
      </Page>
    )
  }
  if (failed) {
    return (
      <Page title={m.menu_store()}>
        <LoadFailure message={m.error_generic()} onRetry={reload} />
      </Page>
    )
  }
  return (
    <div role="status" aria-label={m.loading()} className="grid flex-1 place-items-center py-16">
      <Skeleton className="h-24 w-72 rounded-xl" />
    </div>
  )
}
