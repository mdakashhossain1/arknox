import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { formatDateTime, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import type { StoreOrder, StoreProduct } from '../store/source'
import { serve } from './billing'

const kit: StoreProduct = {
  pid: '6a000000-0000-4000-8000-000000000001',
  slug: 'seo-kit',
  title: 'SEO starter kit',
  summary: 'Templates and checklists',
  currency: 'INR',
  price: 100_000,
  gross: 118_000,
  taxRateBp: 1800,
  images: [],
  files: 1,
  downloadLimit: 5,
  downloadDays: 30,
}
const ads: StoreProduct = { ...kit, pid: '6a000000-0000-4000-8000-000000000002', slug: 'ads-kit', title: 'Ads kit', price: 50_000, gross: 59_000 }

const paid: StoreOrder = {
  pid: '6b000000-0000-4000-8000-000000000001',
  number: 'SO-00001',
  placedAt: '2026-12-20T10:00:00Z',
  state: 'paid',
  currency: 'INR',
  subtotal: 100_000,
  tax: 18_000,
  total: 118_000,
  paid: 118_000,
  paidAt: '2026-12-20T10:00:00Z',
  projectPid: '6c000000-0000-4000-8000-000000000001',
  instalmentPid: '6d000000-0000-4000-8000-000000000001',
  items: [
    {
      pid: '6e000000-0000-4000-8000-000000000001',
      productPid: kit.pid,
      productSlug: kit.slug,
      title: kit.title,
      price: 100_000,
      downloadLimit: 5,
      downloadDays: 30,
      downloadsUntil: '2999-01-19T10:00:00Z',
      files: [{ pid: '6f000000-0000-4000-8000-000000000001', name: 'kit.zip', size: 2_048, downloads: 1 }],
    },
  ],
  receipts: [{ paymentPid: '70000000-0000-4000-8000-000000000001', paidOn: '2026-12-20' }],
}

function open(path: string, answers: Record<string, { status: number; body: unknown }>) {
  const served = serve('owner', { answers })
  window.history.pushState(null, '', path)
  render(<App />)
  return { user: userEvent.setup(), ...served }
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('the catalog marks owned products and checks out the cart from the balance', async () => {
  const { user, calls } = open('/o/o1/store', {
    'GET /store/products?lang=en': { status: 200, body: [kit, ads] },
    'GET /organizations/o1/store/orders?lang=en': { status: 200, body: [paid] },
    'POST /organizations/o1/store/orders': { status: 200, body: { pid: 'new-order' } },
    'GET /organizations/o1/store/orders/new-order?lang=en': { status: 200, body: { ...paid, pid: 'new-order', number: 'SO-00002' } },
  })
  const owned = (await screen.findByRole('heading', { name: 'SEO starter kit' })).closest('article')!
  expect(within(owned as HTMLElement).getByText(m.store_owned())).toBeTruthy()
  const other = screen.getByRole('heading', { name: 'Ads kit' }).closest('article') as HTMLElement
  await user.click(within(other).getByRole('button', { name: m.store_add_to_cart() }))
  const cart = screen.getByRole('heading', { name: m.store_cart() }).closest('section') as HTMLElement
  expect(within(cart).getByText(formatMoney(59_000, 'INR'), { selector: 'bdi.text-xl' })).toBeTruthy()
  expect(JSON.parse(localStorage.getItem('arknox.cart.o1')!)).toEqual([ads.pid])
  await user.click(within(cart).getByRole('button', { name: m.store_place_order() }))
  await waitFor(() => expect(calls.some((call) => call.method === 'POST' && call.path === '/organizations/o1/store/orders')).toBe(true))
  const placed = calls.find((call) => call.method === 'POST' && call.path === '/organizations/o1/store/orders')!
  expect(placed.body).toEqual({ products: [ads.pid], pay: 'later', expectedTotal: 59_000, currency: 'INR' })
  expect(placed.headers?.['Idempotency-Key']).toBeTruthy()
  expect(await screen.findByRole('heading', { name: m.store_order_title({ number: 'SO-00002' }) })).toBeTruthy()
  expect(JSON.parse(localStorage.getItem('arknox.cart.o1')!)).toEqual([])
  expect(await screen.findByText(m.store_order_placed())).toBeTruthy()
})

test('a paid order shows its files with downloads left and its receipt', async () => {
  const { user, calls } = open(`/o/o1/store/orders/${paid.pid}`, {
    [`GET /organizations/o1/store/orders/${paid.pid}?lang=en`]: { status: 200, body: paid },
    [`POST /organizations/o1/store/orders/${paid.pid}/items/${paid.items[0]!.pid}/files/${paid.items[0]!.files[0]!.pid}/link`]: {
      status: 409,
      body: { error: 'download_limit' },
    },
  })
  expect(await screen.findByText('kit.zip')).toBeTruthy()
  expect(screen.getByText(new RegExp(m.store_downloads_left({ count: '4' })))).toBeTruthy()
  expect(screen.getByRole('button', { name: new RegExp(m.store_receipt_of({ date: '' }).trim()) })).toBeTruthy()
  const reads = () => calls.filter((call) => call.path.startsWith(`/organizations/o1/store/orders/${paid.pid}?`))
  // The order is read once, not again on every render.
  await new Promise((resolve) => setTimeout(resolve, 300))
  expect(reads()).toHaveLength(1)
  await user.click(screen.getByRole('button', { name: m.store_download() }))
  expect((await screen.findByRole('alert')).textContent).toBe(m.store_error_limit())
  expect(reads()).toHaveLength(2)
})

const orderPath = `GET /organizations/o1/store/orders/${paid.pid}?lang=en`

test('each product has its own download time, and staff notes are not shown', async () => {
  const [item] = paid.items
  const over = { ...item!, pid: 'item-2', title: 'Ads kit', downloadsUntil: '2020-01-01T00:00:00Z', files: [{ ...item!.files[0]!, pid: 'file-2', name: 'ads.zip' }] }
  open(`/o/o1/store/orders/${paid.pid}`, { [orderPath]: { status: 200, body: { ...paid, note: 'Staff only', items: [item, over] } } })
  const line = (name: string) => screen.getByText(name).closest('li') as HTMLElement
  await screen.findByText('ads.zip')
  expect(within(line('kit.zip')).getByRole<HTMLButtonElement>('button').disabled).toBe(false)
  expect(within(line('ads.zip')).getByRole<HTMLButtonElement>('button').disabled).toBe(true)
  expect(screen.getByText(m.store_downloads_ended({ date: formatDateTime('2020-01-01T00:00:00Z') }))).toBeTruthy()
  expect(screen.queryByText('Staff only')).toBeNull()
})

test('an order that is not there is not found', async () => {
  open('/o/o1/store/orders/missing', { 'GET /organizations/o1/store/orders/missing?lang=en': { status: 404, body: { error: 'not_found' } } })
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
})

test('paying an order a transfer waits for says why beside the button', async () => {
  const { user } = open(`/o/o1/store/orders/${paid.pid}`, {
    [orderPath]: { status: 200, body: { ...paid, state: 'awaiting_payment', receipts: [] } },
    [`POST /organizations/o1/store/orders/${paid.pid}/pay`]: { status: 409, body: { error: 'transfer_pending' } },
  })
  await user.click(await screen.findByRole('button', { name: m.store_pay_balance() }))
  expect((await screen.findByRole('alert')).textContent).toBe(m.store_error_transfer())
})

test.each(['order_closed', 'not_found'])('paying an order that answers %s says it is closed, not that a download failed', async (code) => {
  const { user } = open(`/o/o1/store/orders/${paid.pid}`, {
    [orderPath]: { status: 200, body: { ...paid, state: 'awaiting_payment', receipts: [] } },
    [`POST /organizations/o1/store/orders/${paid.pid}/pay`]: { status: code === 'not_found' ? 404 : 409, body: { error: code } },
  })
  await user.click(await screen.findByRole('button', { name: m.store_pay_balance() }))
  expect((await screen.findByRole('alert')).textContent).toBe(m.store_order_closed())
})

test('downloading from an order closed meanwhile keeps the download text', async () => {
  const { user } = open(`/o/o1/store/orders/${paid.pid}`, {
    [orderPath]: { status: 200, body: paid },
    [`POST /organizations/o1/store/orders/${paid.pid}/items/${paid.items[0]!.pid}/files/${paid.items[0]!.files[0]!.pid}/link`]: { status: 409, body: { error: 'order_closed' } },
  })
  await user.click(await screen.findByRole('button', { name: m.store_download() }))
  expect((await screen.findByRole('alert')).textContent).toBe(m.store_error_closed())
})

test('the cart is taxed once on its sum, a changed price is said beside the button, and the key follows the order', async () => {
  const cheap = { ...kit, price: 50, gross: 59 }
  const other = { ...ads, price: 47, gross: 55 }
  localStorage.setItem('arknox.cart.o1', JSON.stringify([cheap.pid, other.pid]))
  const answers: Record<string, { status: number; body: unknown }> = {
    'GET /store/products?lang=en': { status: 200, body: [cheap, other] },
    'POST /organizations/o1/store/orders': { status: 409, body: { error: 'price_changed' } },
  }
  const { user, calls } = open('/o/o1/store', answers)
  const total = (amount: number) => screen.findByText(formatMoney(amount, 'INR'), { selector: 'bdi.text-xl' })
  // 97 and 17.46 of tax; the two rounded alone would make 114.
  expect(await total(114)).toBeTruthy()
  answers['GET /store/products?lang=en'] = { status: 200, body: [{ ...cheap, price: 75, gross: 89 }, { ...other, price: 75, gross: 89 }] }
  const place = screen.getByRole('button', { name: m.store_place_order() })
  await user.click(place)
  const alert = await screen.findByRole('alert')
  expect(alert.textContent).toBe(m.store_error_price())
  expect(alert.closest('section')).toBe(place.closest('section'))
  // 150 and 27 of tax, not 89 twice.
  expect(await total(177)).toBeTruthy()
  await user.click(place)
  const placed = () => calls.filter((call) => call.method === 'POST' && call.path === '/organizations/o1/store/orders')
  await waitFor(() => expect(placed()).toHaveLength(2))
  await user.click(screen.getByRole('button', { name: m.store_remove_named({ name: other.title }) }))
  await user.click(place)
  await waitFor(() => expect(placed()).toHaveLength(3))
  const keys = placed().map((call) => call.headers?.['Idempotency-Key'])
  expect(keys[1]).toBe(keys[0])
  expect(keys[2]).not.toBe(keys[0])
  expect(placed()[1]!.body).toMatchObject({ expectedTotal: 177, currency: 'INR' })
})

const catalog = { 'GET /store/products?lang=en': { status: 200, body: [kit, ads] } }

test('Buy on the website puts the product in the cart of an organization the person may buy for', async () => {
  const mine = { pid: 'o1', name: 'Asha Studio', role: 'owner' }
  const theirs = { pid: 'o2', name: 'Other Co', role: 'member' }
  localStorage.setItem('arknox.org', 'o2')
  open('/store/add/ads-kit', { ...catalog, 'GET /organizations': { status: 200, body: [theirs, mine] } })
  await waitFor(() => expect(window.location.pathname).toBe('/o/o1/store'))
  await waitFor(() => expect(JSON.parse(localStorage.getItem('arknox.cart.o1') ?? '[]')).toEqual([ads.pid]))
  cleanup()
  open('/store/add/ads-kit', { ...catalog, 'GET /organizations': { status: 200, body: [theirs] } })
  expect(await screen.findByText(m.store_managers_only())).toBeTruthy()
})

test('Buy without an organization explains it, and the product waits for the new one', async () => {
  const { user } = open('/store/add/ads-kit', {
    ...catalog,
    'GET /organizations': { status: 200, body: [] },
    'POST /organizations': { status: 200, body: { pid: 'o9', name: 'New Co', role: 'owner' } },
  })
  expect(await screen.findByText(m.store_needs_organization())).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.organization_new() }))
  await user.type(await screen.findByLabelText(m.organization_name()), 'New Co')
  await user.click(screen.getByRole('button', { name: m.organization_create() }))
  await waitFor(() => expect(JSON.parse(localStorage.getItem('arknox.cart.o9') ?? '[]')).toEqual([ads.pid]))
})

test('Buy says when the catalogue did not load or the product is gone', async () => {
  open('/store/add/old-kit', { 'GET /store/products?lang=en': { status: 500, body: null } })
  expect(await screen.findByRole('button', { name: m.retry() })).toBeTruthy()
  expect(window.location.pathname).toBe('/store/add/old-kit')
  cleanup()
  open('/store/add/old-kit', catalog)
  expect(await screen.findByText(m.store_product_gone())).toBeTruthy()
  expect(window.location.pathname).toBe('/o/o1/store')
})

test('a member does not see the store', async () => {
  serve('member', {})
  window.history.pushState(null, '', '/o/o1/store')
  render(<App />)
  expect(await screen.findByText(m.not_found_title())).toBeTruthy()
})
