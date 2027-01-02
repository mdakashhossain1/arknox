import {
  ArrowRight01Icon,
  Cancel01Icon,
  Delete02Icon,
  EyeIcon,
  Invoice01Icon,
  Search01Icon,
  ShoppingBag02Icon,
  ShoppingCart01Icon,
  Tick02Icon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group'
import { Label } from '@/components/ui/label'
import { Radio, RadioGroup } from '@/components/ui/radio-group'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { cn } from '@/lib/utils'
import { ApiError } from '../api'
import { balanceSource } from '../balance/source'
import { formatMoney, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { taxOn } from '../projects/totals'
import { useSource } from '../projects/useSource'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Message, Page } from '../shell/Page'
import { canManage, usePanel } from '../shell/panel'
import { storeError } from '../store/errors'
import { readCart, storeSource, writeCart, type StoreProduct } from '../store/source'

const loadProducts = () => storeSource.products()
const ALL = '__all__'

export function Store() {
  const { current, notify } = usePanel()
  const navigate = useNavigate()
  const org = current!.pid
  const { data, failed, reload } = useSource('catalog', loadProducts)
  const orders = useSource(org, storeSource.orders)
  const wallet = useSource(org, balanceSource.wallet)
  const [cart, setCart] = useState<string[]>(() => readCart(org))
  const [pay, setPay] = useState<'balance' | 'later'>('later')
  const [category, setCategory] = useState<string>(ALL)
  const [query, setQuery] = useState('')
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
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

  const categories = useMemo(() => {
    const map = new Map<string, string>()
    for (const product of data ?? []) {
      if (product.category) map.set(product.category.slug, product.category.name)
    }
    return [...map.entries()]
  }, [data])

  const filteredProducts = useMemo(() => {
    const q = query.trim().toLowerCase()
    return (data ?? []).filter((product) => {
      if (category !== ALL && product.category?.slug !== category) return false
      if (!q) return true
      return (
        product.title.toLowerCase().includes(q) ||
        product.summary.toLowerCase().includes(q) ||
        (product.category?.name.toLowerCase().includes(q) ?? false)
      )
    })
  }, [data, category, query])

  const chosen = (data ?? []).filter((product) => cart.includes(product.pid) && !owned.has(product.pid))
  const currencies = [...new Set(chosen.map((product) => product.currency))]
  const mixed = currencies.length > 1
  const currency = currencies[0]
  const subtotal = chosen.reduce((sum, product) => sum + product.price, 0)
  const tax = chosen.length && !mixed ? taxOn(subtotal, chosen[0]!.taxRateBp) : 0
  const total = subtotal + tax
  const walletPrimary = wallet.data?.balances.find((entry) => entry.currency === (currency ?? 'INR')) ?? wallet.data?.balances[0]
  const available = wallet.data?.balances.find((entry) => entry.currency === currency)?.amount ?? 0

  function toggle(pid: string) {
    setCart((currentCart) => (currentCart.includes(pid) ? currentCart.filter((id) => id !== pid) : [...currentCart, pid]))
    setProblem('')
  }

  async function checkout() {
    if (!chosen.length || mixed || !currency) return
    setBusy(true)
    setProblem('')
    const products = chosen.map((product) => product.pid).sort()
    const what = `${products.join(',')}|${pay}|${total}|${currency}`
    if (request.current?.what !== what) request.current = { what, key: crypto.randomUUID() }
    try {
      const placed = await storeSource.place(org, { products, pay, expectedTotal: total, currency }, request.current.key)
      setCart([])
      await navigate(`/o/${org}/store/orders/${placed.pid}`)
      notify(m.store_order_placed(), 'success')
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'price_changed') {
        request.current = undefined
        reload()
      }
      if (cause instanceof ApiError && cause.code === 'already_owned') {
        orders.reload()
        setCart((currentCart) => currentCart.filter((id) => !chosen.some((product) => product.pid === id)))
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
      title={m.menu_store()}
      description={m.store_description()}
      action={
        <div className="flex flex-wrap items-center gap-2">
          {walletPrimary && (
            <Badge variant="outline" size="lg" className="gap-1.5 text-muted-foreground tabular-nums">
              <HugeiconsIcon icon={Wallet01Icon} className="size-3.5" aria-hidden="true" />
              {m.store_wallet_pill({ amount: formatMoney(walletPrimary.amount, walletPrimary.currency) })}
            </Badge>
          )}
          <Button variant="outline" render={<Link to={`/o/${org}/store/orders`} />}>
            <HugeiconsIcon icon={Invoice01Icon} aria-hidden="true" />
            {m.store_my_orders()}
          </Button>
        </div>
      }
    >
      {failed && <LoadFailure message={m.error_generic()} onRetry={reload} />}
      {!data && !failed && (
        <div role="status" aria-label={m.loading()} className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <Skeleton className="h-72 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-72 rounded-xl motion-reduce:animate-none" />
          <Skeleton className="h-72 rounded-xl motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <Card>
          <EmptyState icon={ShoppingBag02Icon} title={m.store_none()} description={m.store_none_text()} />
        </Card>
      )}
      {!!data?.length && (
        <div className="flex flex-col gap-5">
          <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <Tabs value={category} onValueChange={(value) => setCategory(String(value))} className="w-fit max-w-full gap-0">
              <TabsList className="w-fit max-w-full overflow-x-auto rounded-xl border border-border/70 bg-[#eef0f4] p-1 dark:bg-[#232630]">
                <TabsTab value={ALL} size="sm" className="px-3 text-xs font-semibold">
                  {m.store_all_categories({ count: formatNumber(data.length) })}
                </TabsTab>
                {categories.map(([slug, name]) => (
                  <TabsTab key={slug} value={slug} size="sm" className="px-3 text-xs font-semibold">
                    {name}
                  </TabsTab>
                ))}
              </TabsList>
            </Tabs>

            <InputGroup className="h-9 w-full rounded-xl border-border/80 bg-card sm:w-72 dark:bg-card">
              <InputGroupAddon align="inline-start">
                <HugeiconsIcon icon={Search01Icon} className="size-4 text-muted-foreground" aria-hidden="true" />
              </InputGroupAddon>
              <InputGroupInput
                type="search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder={m.store_search_placeholder()}
                aria-label={m.store_search_placeholder()}
                className="text-sm"
              />
              {query && (
                <InputGroupAddon align="inline-end">
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon-xs"
                    aria-label={m.close()}
                    onClick={() => setQuery('')}
                  >
                    <HugeiconsIcon icon={Cancel01Icon} className="size-3.5" aria-hidden="true" />
                  </Button>
                </InputGroupAddon>
              )}
            </InputGroup>
          </div>

          <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
            {filteredProducts.length === 0 ? (
              <Card className="p-10 text-center text-sm text-muted-foreground">{m.store_no_matches()}</Card>
            ) : (
              <ul className="grid gap-4 sm:grid-cols-2">
                {filteredProducts.map((product) => (
                  <li key={product.pid}>
                    <ProductCard
                      org={org}
                      product={product}
                      held={owned.get(product.pid)}
                      inCart={cart.includes(product.pid)}
                      onToggle={() => toggle(product.pid)}
                    />
                  </li>
                ))}
              </ul>
            )}

            <Card className="overflow-hidden xl:sticky xl:top-20">
              <div className="flex items-center justify-between gap-2 border-b bg-muted/20 px-5 py-3.5">
                <h2 id="cart" className="flex items-center gap-2 text-base font-semibold">
                  <HugeiconsIcon icon={ShoppingCart01Icon} className="size-4.5 text-muted-foreground" aria-hidden="true" />
                  {m.store_cart()}
                </h2>
                {chosen.length > 0 && (
                  <Badge variant="default" size="sm" className="tabular-nums">
                    {formatNumber(chosen.length)}
                  </Badge>
                )}
              </div>
              <div className="flex flex-col gap-4 p-5">
                {chosen.length === 0 ? (
                  <p className="py-4 text-center text-sm text-muted-foreground">{m.store_cart_empty()}</p>
                ) : (
                  <>
                    <ul className="divide-y">
                      {chosen.map((product) => (
                        <li key={product.pid} className="flex items-center justify-between gap-3 py-2.5 first:pt-0">
                          <div className="min-w-0">
                            <bdi className="block truncate text-sm font-semibold">{product.title}</bdi>
                            <span className="text-xs text-muted-foreground">{m.store_details_files({ count: product.files })}</span>
                          </div>
                          <span className="flex items-center gap-1">
                            <bdi className="text-sm font-semibold tabular-nums">{formatMoney(product.price, product.currency)}</bdi>
                            <Button
                              variant="ghost"
                              size="icon-sm"
                              aria-label={m.store_remove_named({ name: product.title })}
                              onClick={() => toggle(product.pid)}
                            >
                              <HugeiconsIcon icon={Delete02Icon} className="size-4" aria-hidden="true" />
                            </Button>
                          </span>
                        </li>
                      ))}
                    </ul>

                    {mixed ? (
                      <p role="alert" className="text-sm font-semibold text-destructive-foreground">
                        {m.store_error_currency()}
                      </p>
                    ) : (
                      <dl className="flex flex-col gap-1.5 rounded-xl border bg-muted/30 p-3.5 text-sm">
                        <div className="flex justify-between gap-3 text-muted-foreground">
                          <dt>{m.store_before_tax()}</dt>
                          <dd className="tabular-nums">
                            <bdi>{formatMoney(subtotal, currency!)}</bdi>
                          </dd>
                        </div>
                        <div className="flex justify-between gap-3 text-muted-foreground">
                          <dt>{m.store_tax_sample()}</dt>
                          <dd className="tabular-nums">
                            <bdi>{formatMoney(tax, currency!)}</bdi>
                          </dd>
                        </div>
                        <div className="flex items-baseline justify-between gap-3 border-t pt-2 font-bold">
                          <dt>{m.store_total_with_tax()}</dt>
                          <dd className="text-lg tabular-nums">
                            <bdi>{formatMoney(total, currency!)}</bdi>
                          </dd>
                        </div>
                      </dl>
                    )}

                    <RadioGroup
                      value={pay}
                      onValueChange={(value) => {
                        setPay(value as 'balance' | 'later')
                        setProblem('')
                      }}
                      className="gap-2"
                    >
                      <Label className="flex cursor-pointer items-start gap-2.5 rounded-lg border bg-background p-3 hover:bg-muted/30">
                        <Radio value="balance" disabled={available < total} />
                        <span className="flex flex-col gap-0.5">
                          <span className="text-sm font-semibold">{m.store_pay_balance()}</span>
                          <span className="text-xs font-normal text-muted-foreground">
                            {m.store_balance_available({ amount: formatMoney(available, currency ?? 'INR') })}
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

                    <Button
                      size="lg"
                      className="w-full font-semibold"
                      loading={busy}
                      disabled={mixed || (pay === 'balance' && available < total)}
                      onClick={() => void checkout()}
                    >
                      {m.store_place_order()}
                      <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" aria-hidden="true" />
                    </Button>
                    <p className="text-center text-xs text-muted-foreground">{m.store_tax_sample_note()}</p>
                  </>
                )}
                {problem && (
                  <p role="alert" className="text-sm font-semibold text-destructive-foreground">
                    {problem}
                  </p>
                )}
              </div>
            </Card>
          </div>
        </div>
      )}
    </Page>
  )
}

function ProductCard({ org, product, held, inCart, onToggle }: { org: string; product: StoreProduct; held?: 'owned' | 'open'; inCart: boolean; onToggle: () => void }) {
  const detailsUrl = `/o/${org}/store/${product.slug}`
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
    <Card className={cn('group flex h-full flex-col overflow-hidden transition-colors hover:border-primary/35', inCart && 'border-primary/40')}>
      <Link to={detailsUrl} className="relative block overflow-hidden border-b">
        {product.images[0] ? (
          <img
            src={product.images[0]}
            alt=""
            className="aspect-video w-full bg-muted/40 object-cover transition-transform duration-300 group-hover:scale-[1.02]"
            loading="lazy"
          />
        ) : (
          <div className="grid aspect-video place-items-center bg-gradient-to-br from-muted/60 via-muted/30 to-accent/25 text-primary/75">
            <HugeiconsIcon icon={ShoppingBag02Icon} className="size-10" aria-hidden="true" />
          </div>
        )}
        {product.category && (
          <span className="absolute start-3 top-3 rounded-full border border-border/80 bg-background/85 px-2.5 py-0.5 text-[0.6875rem] font-semibold text-foreground backdrop-blur-xs">
            {product.category.name}
          </span>
        )}
      </Link>
      <div className="flex flex-1 flex-col gap-3 p-5">
        <div className="flex flex-col gap-1">
          <h2 className="line-clamp-2 text-base font-bold wrap-anywhere">
            <Link to={detailsUrl} className="hover:text-primary">
              <bdi>{product.title}</bdi>
            </Link>
          </h2>
          {product.summary && <p className="line-clamp-2 text-sm text-muted-foreground">{product.summary}</p>}
        </div>
        <p className="mt-auto text-xs text-muted-foreground">
          {m.store_details_files({ count: product.files })} · {m.store_downloads_per_file({ count: product.downloadLimit })} ·{' '}
          {m.store_downloads_days({ count: product.downloadDays })}
        </p>
        <div className="flex items-center justify-between gap-3 border-t pt-3.5">
          <bdi className="text-lg font-bold tracking-tight tabular-nums">{formatMoney(product.gross, product.currency)}</bdi>
          <div className="flex items-center gap-2">
            <Button size="sm" variant="outline" render={<Link to={detailsUrl} />}>
              <HugeiconsIcon icon={EyeIcon} className="size-4" aria-hidden="true" />
              {m.store_details()}
            </Button>
            {action}
          </div>
        </div>
      </div>
    </Card>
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
  const target = (current && canManage(current) ? current : organizations.find(canManage)) ?? undefined
  const orgPid = target?.pid

  useEffect(() => {
    if (!data || !orgPid || !slug) return
    const product = data.find((entry) => entry.slug === slug)
    if (product) writeCart(orgPid, [...readCart(orgPid), product.pid])
    void Promise.resolve(navigate(`/o/${orgPid}/store`, { replace: true })).then(() => {
      if (!product) notify(m.store_product_gone(), 'warning')
    })
  }, [data, orgPid, slug, navigate, notify])

  if (!target) {
    return (
      <Page title={m.menu_store()}>
        <Card>
          <Message icon={ShoppingBag02Icon} title={organizations.length ? m.store_managers_only() : m.organization_none()}>
            <p className="px-6 text-muted-foreground">
              {organizations.length ? m.store_managers_only_text() : m.store_needs_organization()}
            </p>
            <Button onClick={openNewOrganization}>{m.organization_new()}</Button>
          </Message>
        </Card>
      </Page>
    )
  }

  return (
    <Page title={m.menu_store()}>
      {failed ? <LoadFailure message={m.error_generic()} onRetry={reload} /> : <Skeleton role="status" aria-label={m.loading()} className="h-48 rounded-xl motion-reduce:animate-none" />}
    </Page>
  )
}
