import { Add01Icon, Folder01Icon, Invoice01Icon, ShoppingBag02Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { Button } from '@/components/ui/button'
import { MenuItem } from '@/components/ui/menu'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { DataTable } from '../../components/DataTable'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { PageHeader } from '../../components/PageHeader'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState, LoadFailure } from '../../components/states'
import { storeApi, type Category, type Order, type Product } from '../../data/store'
import { formatDate, formatMoney, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { CategoryDialog, NewProductDialog } from './dialogs'
import { OrderStateBadge, ProductStatusBadge } from './parts'

const tabs = ['products', 'orders', 'categories'] as const
const tabLabel = { products: m.store_products, orders: m.store_orders, categories: m.store_categories }

export function Store() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

const money = (amount: number, currency: string) => <bdi className="tabular-nums">{formatMoney(amount, currency)}</bdi>

function Page() {
  usePageTitle(m.nav_store())
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const tab = tabs.find((value) => value === params.get('tab')) ?? 'products'

  return (
    <>
      <PageHeader title={m.nav_store()} description={m.store_description()} />
      <Tabs value={tab} onValueChange={(value) => void navigate(`/store?tab=${value as string}`, { replace: true })} className="gap-4">
        <div className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {tabs.map((value) => (
              <TabsTab key={value} value={value}>
                {tabLabel[value]()}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        <TabsPanel value="products">
          <Products />
        </TabsPanel>
        <TabsPanel value="orders">
          <Orders />
        </TabsPanel>
        <TabsPanel value="categories">
          <Categories />
        </TabsPanel>
      </Tabs>
    </>
  )
}

function Products() {
  const navigate = useNavigate()
  const [creating, setCreating] = useState(false)
  const { data, error, reload } = useLoad(storeApi.products, 'store-products')
  const columns: ColumnDef<Product>[] = [
    {
      id: 'title',
      accessorFn: (row) => row.title.en,
      header: m.store_product(),
      cell: ({ row }) => (
        <Link to={`/store/products/${row.original.pid}`} className="truncate font-semibold hover:underline">
          {row.original.title.en}
        </Link>
      ),
    },
    { id: 'price', accessorKey: 'price', header: m.store_price(), cell: ({ row }) => money(row.original.price, row.original.currency) },
    { id: 'files', accessorFn: (row) => row.files.length, header: m.store_files(), cell: ({ row }) => formatNumber(row.original.files.length) },
    { id: 'orders', accessorKey: 'orders', header: m.store_orders(), cell: ({ row }) => formatNumber(row.original.orders) },
    { id: 'status', accessorKey: 'status', header: m.column_status(), cell: ({ row }) => <ProductStatusBadge status={row.original.status} /> },
  ]
  const newButton = (
    <Button onClick={() => setCreating(true)}>
      <Icon icon={Add01Icon} />
      {m.store_new_product()}
    </Button>
  )
  return (
    <div className="flex flex-col gap-3">
      <div className="flex justify-end">{newButton}</div>
      <DataTable
        label={m.store_products()}
        columns={columns}
        rows={data}
        rowId={(row) => row.pid}
        onOpen={(row) => void navigate(`/store/products/${row.pid}`)}
        failure={error && <LoadFailure error={error} onRetry={reload} />}
        empty={
          <EmptyState icon={ShoppingBag02Icon} title={m.store_no_products()} description={m.store_no_products_hint()}>
            {newButton}
          </EmptyState>
        }
        renderCard={(product) => (
          <div className="flex items-start justify-between gap-3">
            <div className="flex min-w-0 flex-col">
              <Link to={`/store/products/${product.pid}`} className="truncate font-semibold hover:underline">
                {product.title.en}
              </Link>
              <span className="text-muted-foreground text-xs">{money(product.price, product.currency)}</span>
            </div>
            <ProductStatusBadge status={product.status} />
          </div>
        )}
      />
      {creating && <NewProductDialog onClose={() => setCreating(false)} />}
    </div>
  )
}

function Orders() {
  const navigate = useNavigate()
  const { data, error, reload } = useLoad(storeApi.orders, 'store-orders')
  const columns: ColumnDef<Order>[] = [
    {
      id: 'number',
      accessorKey: 'number',
      header: m.store_order(),
      cell: ({ row }) => (
        <Link to={`/store/orders/${row.original.pid}`} className="font-semibold tabular-nums hover:underline" dir="ltr">
          {row.original.number}
        </Link>
      ),
    },
    { id: 'client', accessorFn: (row) => row.client?.name ?? '', header: m.column_client(), cell: ({ row }) => <span className="text-muted-foreground">{row.original.client?.name}</span> },
    { id: 'placedAt', accessorKey: 'placedAt', header: m.store_placed(), cell: ({ row }) => formatDate(row.original.placedAt) },
    { id: 'total', accessorKey: 'total', header: m.store_total_with_tax(), cell: ({ row }) => money(row.original.total, row.original.currency) },
    { id: 'state', accessorKey: 'state', header: m.column_status(), cell: ({ row }) => <OrderStateBadge state={row.original.state} /> },
  ]
  return (
    <DataTable
      label={m.store_orders()}
      columns={columns}
      rows={data}
      rowId={(row) => row.pid}
      onOpen={(row) => void navigate(`/store/orders/${row.pid}`)}
      failure={error && <LoadFailure error={error} onRetry={reload} />}
      empty={<EmptyState icon={Invoice01Icon} title={m.store_no_orders()} description={m.store_no_orders_hint()} />}
      renderCard={(order) => (
        <div className="flex items-start justify-between gap-3">
          <div className="flex min-w-0 flex-col">
            <Link to={`/store/orders/${order.pid}`} className="font-semibold hover:underline" dir="ltr">
              {order.number}
            </Link>
            <span className="truncate text-muted-foreground text-xs">{order.client?.name}</span>
          </div>
          <div className="flex flex-col items-end gap-1">
            {money(order.total, order.currency)}
            <OrderStateBadge state={order.state} />
          </div>
        </div>
      )}
    />
  )
}

function Categories() {
  const { data, error, reload } = useLoad(storeApi.categories, 'store-categories')
  const [editing, setEditing] = useState<Category | 'new'>()
  const [removing, setRemoving] = useState<Category>()
  const columns: ColumnDef<Category>[] = [
    { id: 'name', accessorFn: (row) => row.name.en, header: m.store_category(), cell: ({ row }) => <span className="font-semibold">{row.original.name.en}</span> },
    { id: 'slug', accessorKey: 'slug', header: m.store_slug(), cell: ({ row }) => <bdi className="text-muted-foreground">{row.original.slug}</bdi> },
    { id: 'products', accessorKey: 'products', header: m.store_products(), cell: ({ row }) => formatNumber(row.original.products) },
    {
      id: 'actions',
      header: '',
      cell: ({ row }) => (
        <RowMenu name={row.original.name.en}>
          <MenuItem onClick={() => setEditing(row.original)}>{m.store_edit()}</MenuItem>
          <MenuItem variant="destructive" onClick={() => setRemoving(row.original)}>
            {m.store_delete()}
          </MenuItem>
        </RowMenu>
      ),
    },
  ]
  const newButton = (
    <Button onClick={() => setEditing('new')}>
      <Icon icon={Add01Icon} />
      {m.store_new_category()}
    </Button>
  )
  return (
    <div className="flex flex-col gap-3">
      <div className="flex justify-end">{newButton}</div>
      <DataTable
        label={m.store_categories()}
        columns={columns}
        rows={data}
        rowId={(row) => row.pid}
        onOpen={(row) => setEditing(row)}
        failure={error && <LoadFailure error={error} onRetry={reload} />}
        empty={<EmptyState icon={Folder01Icon} title={m.store_no_categories()} description={m.store_no_categories_hint()}>{newButton}</EmptyState>}
        renderCard={(category) => (
          <div className="flex items-center justify-between gap-3">
            <span className="font-semibold">{category.name.en}</span>
            <span className="text-muted-foreground text-xs">{formatNumber(category.products)}</span>
          </div>
        )}
      />
      {editing && <CategoryDialog category={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />}
      {removing && (
        <FormDialog
          title={m.store_delete_category()}
          description={m.store_delete_category_hint({ name: removing.name.en })}
          submitLabel={m.store_delete()}
          destructive
          done={m.store_deleted()}
          onClose={() => setRemoving(undefined)}
          onSubmit={async () => {
            await storeApi.deleteCategory(removing.pid)
            reload()
          }}
        />
      )}
    </div>
  )
}
