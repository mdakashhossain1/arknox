import { ArrowRight02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Link } from 'react-router'
import { balanceSource } from '../balance/source'
import { formatMoney, formatNumber, formatList } from '../format'
import { m } from '../paraglide/messages'
import { hostingSource } from '../hosting/sample'
import { projectsSource } from '../projects/source'
import { useSource } from '../projects/useSource'
import { servicesSource } from '../services/source'
import { storeSource } from '../store/source'
import { productGroups, type Product, type ProductId } from '../products'
import { canManage, usePanel } from '../shell/panel'

const columns: Record<number, string> = {
  1: 'grid-cols-1',
  2: 'grid-cols-2',
  3: 'grid-cols-3',
  4: 'grid-cols-2 md:grid-cols-4',
}

export function ProductMap() {
  const { current } = usePanel()
  const hidden: ProductId[] = current && !canManage(current) ? ['projects', 'services', 'store', 'hosting', 'balance'] : []
  const groups = productGroups.map((group) => ({
    ...group,
    products: group.products.filter((product) => !hidden.includes(product.id)),
  }))

  return (
    <div className="flex flex-col gap-7 sm:gap-10">
      {groups.map((group) => (
        <section key={group.id} aria-labelledby={`group-${group.id}`}>
          <h2 id={`group-${group.id}`} className="mb-3 font-semibold text-muted-foreground sm:mb-5">
            {group.label()}
          </h2>
          <ul
            className={`grid gap-2.5 sm:gap-4.5 ${columns[group.products.length] ?? columns[4]}`}
          >
            {group.products.map((product) => (
              <li key={product.id} className="min-w-0">
                <Place product={product} />
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  )
}

const place = 'flex h-full min-h-22 flex-col items-start gap-2 rounded-[10px] border p-3 sm:flex-row sm:gap-4 sm:p-5'
const openPlace = `${place} group bg-window shadow-[0_1px_2px_rgb(0_0_0/0.05),0_10px_28px_-14px_rgb(0_0_0/0.22)] transition-[translate,box-shadow,border-color] duration-200 hover:-translate-y-0.5 hover:border-primary/40 hover:shadow-[0_2px_4px_rgb(0_0_0/0.05),0_18px_36px_-16px_rgb(0_0_0/0.3)] motion-reduce:transition-none motion-reduce:hover:translate-y-0`

function Contents({ product, state, live }: { product: Product; state: string; live?: boolean }) {
  return (
    <>
      <HugeiconsIcon
        icon={product.icon}
        className={`mt-px size-6 shrink-0 ${live ? 'text-primary' : 'text-muted-foreground'}`}
        aria-hidden="true"
      />
      <span className="flex min-w-0 flex-1 flex-col gap-1">
        <span className="font-semibold break-words">{product.label()}</span>
        <span className="text-sm text-muted-foreground">{state}</span>
      </span>
    </>
  )
}

function Place({ product }: { product: Product }) {
  if (product.id === 'keys') return <KeysPlace product={product} />
  if (product.id === 'projects') return <ProjectsPlace product={product} />
  if (product.id === 'services') return <ServicesPlace product={product} />
  if (product.id === 'store') return <StorePlace product={product} />
  if (product.id === 'hosting') return <HostingPlace product={product} />
  if (product.id === 'balance') return <BalancePlace product={product} />
  return <Planned product={product} />
}

function Planned({ product }: { product: Product }) {
  return (
    <div className={`${place} border-dashed border-foreground/22`}>
      <Contents product={product} state={m.planned()} />
    </div>
  )
}

function KeysPlace({ product }: { product: Product }) {
  const { current, keys } = usePanel()
  if (!current) return <Planned product={product} />

  if (!canManage(current)) {
    return (
      <div className={`${place} bg-window/60`}>
        <Contents product={product} state={m.keys_managers_only()} />
      </div>
    )
  }

  const count = keys?.data?.length
  let state = keys?.error ? m.load_failed() : m.loading()
  if (count !== undefined) state = count ? m.keys_active({ count: formatNumber(count) }) : m.keys_none()

  return <OpenPlace to={`/o/${current.pid}/keys`} product={product} state={state} />
}

function ProjectsPlace({ product }: { product: Product }) {
  const { current } = usePanel()
  const { data, failed } = useSource(current?.pid, projectsSource.projects)
  if (!current) return <Planned product={product} />

  let state = failed ? m.load_failed() : m.loading()
  if (data) {
    const ongoing = data.filter((project) => project.status === 'ongoing').length
    state = m.projects_ongoing({ count: formatNumber(ongoing) })
  }

  return <OpenPlace to={`/o/${current.pid}/projects`} product={product} state={state} />
}

function ServicesPlace({ product }: { product: Product }) {
  const { current } = usePanel()
  const { data, failed } = useSource(current?.pid, servicesSource.services)
  if (!current) return <Planned product={product} />

  let state = failed ? m.load_failed() : m.loading()
  if (data) state = m.services_active({ count: formatNumber(data.filter((service) => service.status === 'active').length) })

  return <OpenPlace to={`/o/${current.pid}/services`} product={product} state={state} />
}

const loadCatalog = () => storeSource.products()

function StorePlace({ product }: { product: Product }) {
  const { current } = usePanel()
  const { data, failed } = useSource('catalog', loadCatalog)
  if (!current) return <Planned product={product} />

  let state = failed ? m.load_failed() : m.loading()
  if (data) state = m.store_products_count({ count: data.length })

  return <OpenPlace to={`/o/${current.pid}/store`} product={product} state={state} />
}

function HostingPlace({ product }: { product: Product }) {
  const { current } = usePanel()
  const { data, failed } = useSource(current?.pid, hostingSource.sites)
  if (!current) return <Planned product={product} />

  let state = failed ? m.load_failed() : m.loading()
  if (data) state = m.hosting_sites_sample({ count: formatNumber(data.length) })

  return <OpenPlace to={`/o/${current.pid}/hosting`} product={product} state={state} />
}

function BalancePlace({ product }: { product: Product }) {
  const { current } = usePanel()
  const { data, failed } = useSource(current?.pid, balanceSource.wallet)
  if (!current) return <Planned product={product} />

  let state = failed ? m.load_failed() : m.loading()
  const held = data?.balances.filter((balance) => balance.amount > 0)
  if (held) {
    state = held.length
      ? m.balance_available_list({ amount: formatList(held.map(({ amount, currency }) => formatMoney(amount, currency))) })
      : m.balance_empty()
  }

  return <OpenPlace to={`/o/${current.pid}/balance`} product={product} state={state} />
}

function OpenPlace({ to, product, state }: { to: string; product: Product; state: string }) {
  return (
    <Link to={to} data-tour={product.id} className={openPlace}>
      <Contents product={product} state={state} live />
      <HugeiconsIcon
        icon={ArrowRight02Icon}
        className="hidden size-5 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 sm:block rtl:-scale-x-100 rtl:group-hover:-translate-x-0.5"
        aria-hidden="true"
      />
    </Link>
  )
}
