import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { Session, Staff, StaffRole } from '../data'
import type { Order, Product } from '../data/store'
import { formatDate } from '../format'
import { m } from '../paraglide/messages'

const person = (role: StaffRole): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

type Call = { method: string; path: string; search: string; body?: unknown }
type Reply = { status?: number; body?: unknown }

function serve(role: StaffRole, routes: Record<string, Reply | ((call: Call) => Reply | Promise<Reply>)>) {
  const calls: Call[] = []
  const session: Session = { step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const [path, search = ''] = url.replace('/api/v1/admin', '').split('?')
    const call = { method: init?.method ?? 'GET', path: path!, search, body: init?.body && JSON.parse(init.body as string) }
    calls.push(call)
    const route = routes[`${call.method} ${path}`] ?? (path === '/auth/session' ? { body: session } : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? await route(call) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return (method: string, path: string) => calls.filter((call) => call.method === method && call.path === path)
}

function open(path: string) {
  window.history.pushState(null, '', path)
  render(<App />)
  return userEvent.setup()
}

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

afterEach(() => {
  cleanup()
  sessionStorage.clear()
  vi.unstubAllGlobals()
})

const product: Product = {
  pid: '7a000000-0000-4000-8000-000000000001',
  slug: 'seo-kit',
  title: { en: 'SEO starter kit' },
  summary: { en: '' },
  description: { en: '' },
  currency: 'INR',
  price: 100_000,
  status: 'inactive',
  downloadLimit: 5,
  downloadDays: 30,
  images: [],
  files: [],
  orders: 0,
  updatedAt: '2026-12-20T10:00:00Z',
}

const order: Order = {
  pid: '7b000000-0000-4000-8000-000000000001',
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
  projectPid: '7c000000-0000-4000-8000-000000000001',
  instalmentPid: '7d000000-0000-4000-8000-000000000001',
  items: [{ pid: '7e000000-0000-4000-8000-000000000001', productPid: product.pid, productSlug: 'seo-kit', title: 'SEO starter kit', price: 100_000, downloadLimit: 5, downloadDays: 30, files: [{ pid: '7f000000-0000-4000-8000-000000000001', name: 'kit.zip', size: 2048, downloads: 2 }] }],
  receipts: [],
  client: { pid: '70000000-0000-4000-8000-0000000000c1', name: 'Meher Works', email: 'meher@example.org', customer: true },
  placedBy: 'Meher',
  downloadLog: [{ pid: '71000000-0000-4000-8000-000000000001', at: '2026-12-21T10:00:00Z', file: 'kit.zip', by: 'client', name: 'Meher' }],
}

test('a product off sale without files explains why it cannot go on sale', async () => {
  const sent = serve('finance', {
    [`GET /store/products/${product.pid}`]: { body: product },
    'GET /store/categories': { body: [] },
    [`POST /store/products/${product.pid}/status`]: { status: 409, body: { error: 'no_files' } },
  })
  const user = open(`/store/products/${product.pid}`)
  expect(await screen.findByRole('heading', { name: 'SEO starter kit' }, { timeout: 5000 })).toBeDefined()
  expect(screen.getByText(m.store_no_files())).toBeDefined()
  await user.click(screen.getByRole('button', { name: m.store_put_on_sale_action() }))
  await waitFor(() => expect(sent('POST', `/store/products/${product.pid}/status`)).toHaveLength(1))
  // Still off sale: the refusal is shown as a toast and nothing changes.
  expect(screen.getByRole('button', { name: m.store_put_on_sale_action() })).toBeDefined()
})

test('a paid order can be marked refunded with a note, and shows its download log', async () => {
  const sent = serve('finance', {
    [`GET /store/orders/${order.pid}`]: { body: order },
    [`POST /store/orders/${order.pid}/status`]: { body: {} },
  })
  const user = open(`/store/orders/${order.pid}`)
  expect(await screen.findByRole('heading', { name: 'SO-00001' }, { timeout: 5000 })).toBeDefined()
  expect(screen.getByText(m.store_by_client({ name: 'Meher' }), { exact: false })).toBeDefined()
  expect(screen.getByText(m.store_downloads_used({ used: '2', limit: '5' }), { exact: false })).toBeDefined()
  await user.click(screen.getByRole('button', { name: m.store_mark_refunded() }))
  const dialog = await screen.findByRole('dialog')
  await user.type(within(dialog).getByRole('textbox'), 'Asked within 7 days')
  await user.click(within(dialog).getByRole('button', { name: m.store_mark_refunded() }))
  await waitFor(() => expect(sent('POST', `/store/orders/${order.pid}/status`)).toHaveLength(1))
  expect(sent('POST', `/store/orders/${order.pid}/status`)[0]!.body).toEqual({ status: 'refunded', note: 'Asked within 7 days' })
})

test('store editors use the same language tabs as the content editors', async () => {
  const sent = serve('owner', {
    'GET /store/categories': { body: [] },
    'POST /store/categories': { body: { pid: '7a000000-0000-4000-8000-0000000000c1' } },
    [`GET /store/products/${product.pid}`]: { body: product },
  })
  const user = open('/store?tab=categories')
  await user.click(await screen.findByRole('button', { name: m.store_new_category() }, { timeout: 5000 }))
  const dialog = within(await screen.findByRole('dialog'))
  const hindi = new Intl.DisplayNames(['hi'], { type: 'language' }).of('hi')!
  const arabic = new Intl.DisplayNames(['ar'], { type: 'language' }).of('ar')!
  expect(dialog.getByRole('tab', { name: hindi })).toBeDefined()
  expect(dialog.queryByRole('tab', { name: 'Hindi' })).toBeNull()
  // Panels stay mounted: one name field per language, in tab order.
  await user.type(dialog.getAllByLabelText(m.store_category_name())[0]!, 'SEO kits')
  await user.click(dialog.getByRole('tab', { name: arabic }))
  expect((await dialog.findAllByText(m.content_translation_hint())).length).toBeGreaterThan(0)
  await user.type(dialog.getAllByLabelText(m.store_category_name())[2]!, 'حزم')
  await user.click(dialog.getByRole('button', { name: m.save() }))
  await waitFor(() => expect(sent('POST', '/store/categories')).toHaveLength(1))
  expect(sent('POST', '/store/categories')[0]!.body).toMatchObject({ slug: 'seo-kits', name: { en: 'SEO kits', ar: 'حزم' } })
})

test('putting a product on sale keeps what is typed, and saving refreshes the header', async () => {
  let current = product
  const sent = serve('finance', {
    [`GET /store/products/${product.pid}`]: () => ({ body: current }),
    'GET /store/categories': { body: [] },
    [`POST /store/products/${product.pid}/status`]: () => {
      current = { ...current, status: 'active', updatedAt: '2026-12-21T10:00:00Z' }
      return { body: {} }
    },
    [`PUT /store/products/${product.pid}`]: ({ body }) => {
      current = { ...current, ...(body as object), updatedAt: '2026-12-21T11:00:00Z' }
      return { body: {} }
    },
  })
  const user = open(`/store/products/${product.pid}`)
  const title = (await screen.findAllByLabelText(m.store_title()))[0]!
  await user.type(title, ' 2')
  await user.click(screen.getByRole('button', { name: m.store_put_on_sale_action() }))
  expect(await screen.findByRole('button', { name: m.store_take_off_sale() })).toBeDefined()
  expect(screen.getAllByDisplayValue('SEO starter kit 2')).toHaveLength(1)
  await user.click(screen.getByRole('button', { name: m.save() }))
  expect(await screen.findByRole('heading', { name: 'SEO starter kit 2' })).toBeDefined()
  expect(sent('PUT', `/store/products/${product.pid}`)).toHaveLength(1)
})

test('a reload takes the changes someone else made and keeps the ones typed here', async () => {
  const hindi = { hi: '<p>पुराना</p>' }
  const before: Product = { ...product, title: { en: 'SEO starter kit', hi: 'किट' }, description: { en: '<p>Old text</p>', ...hindi } }
  let current = before
  const sent = serve('finance', {
    [`GET /store/products/${product.pid}`]: () => ({ body: current }),
    'GET /store/categories': { body: [] },
    [`POST /store/products/${product.pid}/status`]: () => {
      // Meanwhile someone else changed the price, the Hindi title and the English description.
      current = { ...before, status: 'active', price: 250_000, title: { en: 'SEO starter kit', hi: 'नई किट' }, description: { en: '<p>New text</p>', ...hindi }, updatedAt: '2026-12-21T10:00:00Z' }
      return { body: {} }
    },
    [`PUT /store/products/${product.pid}`]: { body: {} },
  })
  const user = open(`/store/products/${product.pid}`)
  await user.type((await screen.findAllByLabelText(m.store_title()))[0]!, ' 2')
  expect(await screen.findByText('Old text')).toBeDefined()
  await user.click(screen.getByRole('button', { name: m.store_put_on_sale_action() }))
  expect(await screen.findByText('New text')).toBeDefined()
  expect(screen.queryByText('Old text')).toBeNull()
  await user.click(screen.getByRole('button', { name: m.save() }))
  await waitFor(() => expect(sent('PUT', `/store/products/${product.pid}`)).toHaveLength(1))
  expect(sent('PUT', `/store/products/${product.pid}`)[0]!.body).toMatchObject({
    title: { en: 'SEO starter kit 2', hi: 'नई किट' },
    price: 250_000,
    description: { en: '<p>New text</p>', ...hindi },
  })
})

test('text typed while a save runs stays as a change', async () => {
  let answer = () => {}
  let current = product
  serve('finance', {
    [`GET /store/products/${product.pid}`]: () => ({ body: current }),
    'GET /store/categories': { body: [] },
    [`PUT /store/products/${product.pid}`]: async ({ body }) => {
      await new Promise<void>((resolve) => (answer = resolve))
      current = { ...current, ...(body as object), updatedAt: '2026-12-21T11:00:00Z' }
      return { body: {} }
    },
  })
  const user = open(`/store/products/${product.pid}`)
  const title = (await screen.findAllByLabelText<HTMLInputElement>(m.store_title()))[0]!
  await user.type(title, ' 2')
  await user.click(screen.getByRole('button', { name: m.save() }))
  await user.type(title, ' and more')
  answer()
  expect(await screen.findByRole('heading', { name: 'SEO starter kit 2' })).toBeDefined()
  expect(title.value).toBe('SEO starter kit 2 and more')
  expect(screen.getByRole<HTMLButtonElement>('button', { name: m.save() }).disabled).toBe(false)
})

test("an order shows its tax plainly and each item's own download end", async () => {
  serve('finance', { [`GET /store/orders/${order.pid}`]: { body: { ...order, items: [{ ...order.items[0]!, downloadsUntil: '2027-02-10T10:00:00Z' }] } } })
  open(`/store/orders/${order.pid}`)
  expect(await screen.findByText(m.tax())).toBeDefined()
  expect(screen.getByText(m.store_downloads_until({ date: formatDate('2027-02-10T10:00:00Z') }))).toBeDefined()
  expect(screen.queryByText(m.store_downloads_until({ date: formatDate(order.downloadsUntil!) }))).toBeNull()
})

test("an order of a deleted account says so instead of a missing name", async () => {
  serve('finance', { [`GET /store/orders/${order.pid}`]: { body: { ...order, placedBy: '', downloadLog: [{ ...order.downloadLog[0]!, name: '' }] } } })
  open(`/store/orders/${order.pid}`)
  expect(await screen.findByText(new RegExp(m.store_placed_by_deleted({ date: formatDate(order.placedAt) })))).toBeDefined()
  expect(screen.getByText(m.store_by_client({ name: m.deleted_account() }))).toBeDefined()
})
