import { api } from '../api'
import { getLocale } from '../paraglide/runtime'

// The store of digital products (docs/specs/store.md). The catalog is public; orders belong
// to an organization and are paid through billing, on the order's own project.

export type StoreProduct = {
  pid: string
  slug: string
  title: string
  summary: string
  description?: string
  currency: string
  price: number
  /** With tax, as the checkout charges it. */
  gross: number
  /** The tax rate `gross` uses, in basis points. A cart is taxed once, on its sum. */
  taxRateBp: number
  category?: { slug: string; name: string }
  images: string[]
  files: number
  downloadLimit: number
  downloadDays: number
}

export type OrderState = 'awaiting_payment' | 'paid' | 'cancelled' | 'refunded'

export type StoreOrder = {
  pid: string
  number: string
  placedAt: string
  state: OrderState
  currency: string
  subtotal: number
  tax: number
  total: number
  paid: number
  paidAt?: string
  projectPid: string
  instalmentPid: string
  items: {
    pid: string
    productPid: string
    productSlug: string
    title: string
    price: number
    downloadLimit: number
    downloadDays: number
    /** Once paid, until when this item's files can be downloaded. */
    downloadsUntil?: string
    files: { pid: string; name: string; size: number; downloads: number }[]
  }[]
  receipts: { paymentPid: string; paidOn: string }[]
}

export type NewStoreOrder = {
  products: string[]
  pay: 'balance' | 'later'
  /** With tax, in minor units of `currency`. */
  expectedTotal: number
  currency: string
}

const enc = encodeURIComponent
const orders = (orgPid: string) => `/organizations/${enc(orgPid)}/store/orders`

export const storeSource = {
  products: () => api<StoreProduct[]>(`/store/products?lang=${getLocale()}`),
  // Lines show the product's title in the reader's language when it had one at the order.
  orders: (orgPid: string) => api<StoreOrder[]>(`${orders(orgPid)}?lang=${getLocale()}`),
  order: (orgPid: string, orderPid: string) => api<StoreOrder>(`${orders(orgPid)}/${enc(orderPid)}?lang=${getLocale()}`),
  /** Refused with `price_changed` when the server would charge another total than the one shown. */
  place: (orgPid: string, order: NewStoreOrder, key: string) =>
    api<{ pid: string }>(orders(orgPid), 'POST', order, { 'Idempotency-Key': key }),
  payFromBalance: async (orgPid: string, orderPid: string) => {
    await api(`${orders(orgPid)}/${enc(orderPid)}/pay`, 'POST', {})
  },
  cancel: async (orgPid: string, orderPid: string) => {
    await api(`${orders(orgPid)}/${enc(orderPid)}/cancel`, 'POST', {})
  },
  link: (orgPid: string, orderPid: string, itemPid: string, filePid: string) =>
    api<{ url: string; expiresAt: string }>(
      `${orders(orgPid)}/${enc(orderPid)}/items/${enc(itemPid)}/files/${enc(filePid)}/link`,
      'POST',
      {},
    ),
}

/** The cart: product pids in the browser, one list per organization. Prices are read again at checkout. */
const cartKey = (orgPid: string) => `arknox.cart.${orgPid}`

export function readCart(orgPid: string): string[] {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(cartKey(orgPid)) ?? '[]')
    return Array.isArray(value) ? value.filter((item): item is string => typeof item === 'string').slice(0, 20) : []
  } catch {
    return []
  }
}

export function writeCart(orgPid: string, pids: string[]) {
  localStorage.setItem(cartKey(orgPid), JSON.stringify([...new Set(pids)].slice(0, 20)))
}
