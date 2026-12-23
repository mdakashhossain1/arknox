import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { formatMoney } from '../format'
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
  downloadsUntil: '2027-01-19T10:00:00Z',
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
  expect(placed.body).toEqual({ products: [ads.pid], pay: 'later' })
  expect(placed.headers?.['Idempotency-Key']).toBeTruthy()
  expect(await screen.findByRole('heading', { name: m.store_order_title({ number: 'SO-00002' }) })).toBeTruthy()
  expect(JSON.parse(localStorage.getItem('arknox.cart.o1')!)).toEqual([])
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
  expect(screen.getByRole('link', { name: new RegExp(m.store_receipt_of({ date: '' }).trim()) }).getAttribute('href')).toContain(
    `/projects/${paid.projectPid}/payments/${paid.receipts[0]!.paymentPid}/receipt`,
  )
  await user.click(screen.getByRole('button', { name: m.store_download() }))
  await waitFor(() => expect(calls.some((call) => call.path.endsWith('/link'))).toBe(true))
})

test('a member does not see the store', async () => {
  serve('member', {})
  window.history.pushState(null, '', '/o/o1/store')
  render(<App />)
  expect(await screen.findByText(m.not_found_title())).toBeTruthy()
})
