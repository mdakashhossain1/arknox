import type { Uploading } from './sales'
import { request } from './staffApi'
import { ApiError, errorCodes, type Client } from './types'

// The store of digital products (docs/specs/store.md).

export type Localized = { en: string; hi?: string; ar?: string }

export type Category = { pid: string; slug: string; name: Localized; position: number; products: number }

export type ProductStatus = 'active' | 'inactive'

export type ProductFile = { pid: string; name: string; contentType: string; size: number; addedAt: string }

export type Product = {
  pid: string
  slug: string
  categoryPid?: string
  title: Localized
  summary: Localized
  description: Localized
  currency: string
  /** Before tax, in minor units. */
  price: number
  status: ProductStatus
  downloadLimit: number
  downloadDays: number
  images: { pid: string; url: string }[]
  files: ProductFile[]
  orders: number
  updatedAt: string
}

export type ProductInput = Omit<Product, 'pid' | 'status' | 'images' | 'files' | 'orders' | 'updatedAt'>

export const orderStates = ['awaiting_payment', 'paid', 'cancelled', 'refunded'] as const
export type OrderState = (typeof orderStates)[number]

export type OrderItem = {
  pid: string
  productPid: string
  productSlug: string
  title: string
  price: number
  downloadLimit: number
  downloadDays: number
  files: { pid: string; name: string; size: number; downloads: number }[]
}

export type Order = {
  pid: string
  number: string
  placedAt: string
  state: OrderState
  note?: string
  currency: string
  subtotal: number
  tax: number
  total: number
  paid: number
  paidAt?: string
  downloadsUntil?: string
  projectPid: string
  instalmentPid: string
  items: OrderItem[]
  receipts: { paymentPid: string; paidOn: string }[]
  client?: Client
  placedBy?: string
  downloadLog: { pid: string; at: string; file: string; by: 'client' | 'staff'; name: string }[]
}

const enc = encodeURIComponent
const base = '/store'
const product = (pid: string) => `${base}/products/${enc(pid)}`

function upload<T>(path: string, file: File, onProgress: Uploading): Promise<T> {
  const form = new FormData()
  form.set('file', file)
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open('POST', `/api/v1/admin${path}`)
    xhr.responseType = 'json'
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) onProgress(Math.min(99, Math.round((event.loaded / event.total) * 100)))
    }
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        onProgress(100)
        resolve(xhr.response as T)
        return
      }
      const code = errorCodes.find((known) => known === (xhr.response as { error?: string } | null)?.error)
      reject(new ApiError(code ?? (xhr.status === 413 ? 'file_too_large' : 'network')))
    }
    xhr.onerror = () => reject(new ApiError('network'))
    xhr.send(form)
  })
}

/** A file of a paid order as an object URL; the server logs the download. */
async function fileUrl(path: string): Promise<string> {
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`)
  } catch {
    throw new ApiError('network')
  }
  if (!response.ok) {
    const body = (await response.json().catch(() => undefined)) as { error?: string } | undefined
    throw new ApiError(errorCodes.find((known) => known === body?.error) ?? 'network')
  }
  return URL.createObjectURL(await response.blob())
}

const done = async (call: Promise<unknown>) => void (await call)

export const storeApi = {
  categories: () => request<Category[]>('GET', `${base}/categories`),
  saveCategory: async (input: { slug: string; name: Localized; position: number }, pid?: string) =>
    (await request<{ pid: string }>(pid ? 'PUT' : 'POST', pid ? `${base}/categories/${enc(pid)}` : `${base}/categories`, input)).pid,
  deleteCategory: (pid: string) => done(request('DELETE', `${base}/categories/${enc(pid)}`)),

  products: () => request<Product[]>('GET', `${base}/products`),
  product: (pid: string) => request<Product>('GET', product(pid)),
  createProduct: async (input: ProductInput) => (await request<{ pid: string }>('POST', `${base}/products`, input)).pid,
  saveProduct: (pid: string, input: ProductInput) => done(request('PUT', product(pid), input)),
  setProductStatus: (pid: string, status: ProductStatus) => done(request('POST', `${product(pid)}/status`, { status })),
  addImage: (pid: string, file: File, onProgress: Uploading) => done(upload(`${product(pid)}/images`, file, onProgress)),
  removeImage: (pid: string, image: string) => done(request('DELETE', `${product(pid)}/images/${enc(image)}`)),
  addFile: (pid: string, file: File, onProgress: Uploading) => done(upload(`${product(pid)}/files`, file, onProgress)),
  removeFile: (pid: string, file: string) => done(request('DELETE', `${product(pid)}/files/${enc(file)}`)),

  orders: () => request<Order[]>('GET', `${base}/orders`),
  order: (pid: string) => request<Order>('GET', `${base}/orders/${enc(pid)}`),
  setOrderStatus: (pid: string, status: 'open' | 'cancelled' | 'refunded', note: string) =>
    done(request('POST', `${base}/orders/${enc(pid)}/status`, { status, note })),
  downloadFile: (pid: string, item: string, file: string) =>
    fileUrl(`${base}/orders/${enc(pid)}/items/${enc(item)}/files/${enc(file)}/download`),
}

/** A slug made from English text: lowercase words joined by hyphens. */
export const slugOf = (text: string) =>
  text
    .normalize('NFKD')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 80)
