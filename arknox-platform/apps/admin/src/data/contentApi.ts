import { request } from './staffApi'
import { ApiError, errorCodes, type TextLanguage } from './types'

// The website's content: see docs/specs/content.md. Every change answers what became of the
// website: rebuilding, not changed, or picked up on its next build.

export type SiteUpdate = 'unchanged' | 'started' | 'failed' | 'next_build'
export type Texts<T> = Partial<Record<TextLanguage, T>>

export type PostText = { title: string; excerpt: string; body: string; seoTitle: string; seoDescription: string }
export type NameText = { name: string }
export type FaqText = { question: string; answer: string }
export type TestimonialText = { role: string; quote: string }
export type PortfolioText = { title: string; description: string }
export type BannerText = { title: string; text: string; linkLabel: string }

export const postStatuses = ['draft', 'scheduled', 'published'] as const
export type PostStatus = (typeof postStatuses)[number]

export type PostSummary = {
  pid: string
  slug: string
  title: string
  languages: TextLanguage[]
  status: PostStatus
  category?: string | null
  author: string
  publishAt?: string | null
  updatedAt: string
}

export type PostInput = {
  slug: string
  texts: Texts<PostText>
  category: string | null
  tags: string[]
  cover: string | null
  author: string
  published: boolean
  publishAt: string | null
}

export type Post = PostInput & { pid: string; status: PostStatus; createdAt: string; updatedAt: string }

export type Category = { pid: string; slug: string; texts: Texts<NameText>; posts: number }
export type FaqItem = { pid: string; texts: Texts<FaqText>; shown: boolean }
export type FaqGroup = { pid: string; texts: Texts<NameText>; items: FaqItem[] }

export type TestimonialInput = { name: string; texts: Texts<TestimonialText>; photo: string | null; rating: number | null; shown: boolean }
export type Testimonial = TestimonialInput & { pid: string; updatedAt: string }

export type PortfolioImage = { pid: string; primary: boolean }
export type PortfolioInput = {
  slug: string
  texts: Texts<PortfolioText>
  client: string
  link: string | null
  tags: string[]
  images: PortfolioImage[]
  shown: boolean
}
export type PortfolioItem = PortfolioInput & { pid: string; updatedAt: string }

export type BannerInput = { texts: Texts<BannerText>; image: string | null; link: string | null; startsAt: string | null; endsAt: string | null; shown: boolean }
export type Banner = BannerInput & { pid: string; updatedAt: string }

type Changed = { site: SiteUpdate }
type Created = Changed & { pid: string }
type Listed<T> = { items: T[]; deployHook: boolean }

const at = (path: string, pid: string) => `/content${path}/${encodeURIComponent(pid)}`

/** The address staff see an uploaded website image at. */
export const contentImageUrl = (pid: string) => `/api/v1/admin/content/images/${encodeURIComponent(pid)}`

async function uploadImage(file: File): Promise<string> {
  const form = new FormData()
  form.set('file', file)
  let response: Response
  try {
    response = await fetch('/api/v1/admin/content/images', { method: 'POST', body: form })
  } catch {
    throw new ApiError('network')
  }
  const data = (await response.json().catch(() => undefined)) as { pid?: string; error?: string } | undefined
  if (response.ok && data?.pid) return data.pid
  throw new ApiError(errorCodes.find((known) => known === data?.error) ?? (response.status === 413 ? 'file_too_large' : 'network'))
}

export const contentApi = {
  settings: () => request<{ deployHook: boolean }>('GET', '/content/settings'),
  uploadImage,

  categories: () => request<Category[]>('GET', '/content/categories'),
  saveCategory: (pid: string | undefined, input: { slug: string; texts: Texts<NameText> }) =>
    pid ? request<Changed>('PUT', at('/categories', pid), input) : request<Created>('POST', '/content/categories', input),
  removeCategory: (pid: string) => request<Changed>('DELETE', at('/categories', pid)),
  orderCategories: (pids: string[]) => request<Changed>('PUT', '/content/categories/order', { pids }),

  posts: (filter: { status?: PostStatus; q?: string }) => {
    const query = new URLSearchParams(Object.entries(filter).filter((entry): entry is [string, string] => !!entry[1]))
    return request<Listed<PostSummary>>('GET', `/content/posts?${query}`)
  },
  post: (pid: string) => request<Post>('GET', at('/posts', pid)),
  savePost: (pid: string | undefined, input: PostInput) =>
    pid ? request<Changed>('PUT', at('/posts', pid), input) : request<Created>('POST', '/content/posts', input),
  removePost: (pid: string) => request<Changed>('DELETE', at('/posts', pid)),

  faq: () => request<{ groups: FaqGroup[]; deployHook: boolean }>('GET', '/content/faq'),
  saveGroup: (pid: string | undefined, texts: Texts<NameText>) =>
    pid ? request<Changed>('PUT', at('/faq/groups', pid), { texts }) : request<Created>('POST', '/content/faq/groups', { texts }),
  removeGroup: (pid: string) => request<Changed>('DELETE', at('/faq/groups', pid)),
  saveFaq: (pid: string | undefined, input: { group: string; texts: Texts<FaqText>; shown: boolean }) =>
    pid ? request<Changed>('PUT', at('/faq/items', pid), input) : request<Created>('POST', '/content/faq/items', input),
  removeFaq: (pid: string) => request<Changed>('DELETE', at('/faq/items', pid)),
  orderFaq: (groups: { pid: string; items: string[] }[]) => request<Changed>('PUT', '/content/faq/order', { groups }),

  testimonials: () => request<Listed<Testimonial>>('GET', '/content/testimonials'),
  saveTestimonial: (pid: string | undefined, input: TestimonialInput) =>
    pid ? request<Changed>('PUT', at('/testimonials', pid), input) : request<Created>('POST', '/content/testimonials', input),
  removeTestimonial: (pid: string) => request<Changed>('DELETE', at('/testimonials', pid)),
  orderTestimonials: (pids: string[]) => request<Changed>('PUT', '/content/testimonials/order', { pids }),

  portfolio: () => request<Listed<PortfolioItem>>('GET', '/content/portfolio'),
  savePortfolio: (pid: string | undefined, input: PortfolioInput) =>
    pid ? request<Changed>('PUT', at('/portfolio', pid), input) : request<Created>('POST', '/content/portfolio', input),
  removePortfolio: (pid: string) => request<Changed>('DELETE', at('/portfolio', pid)),
  orderPortfolio: (pids: string[]) => request<Changed>('PUT', '/content/portfolio/order', { pids }),

  banners: () => request<Listed<Banner>>('GET', '/content/banners'),
  saveBanner: (pid: string | undefined, input: BannerInput) =>
    pid ? request<Changed>('PUT', at('/banners', pid), input) : request<Created>('POST', '/content/banners', input),
  removeBanner: (pid: string) => request<Changed>('DELETE', at('/banners', pid)),
  orderBanners: (pids: string[]) => request<Changed>('PUT', '/content/banners/order', { pids }),
}

/** Only the languages with something written in them; English always. */
export function writtenTexts<T extends Record<string, string>>(texts: Texts<T>): Texts<T> {
  const kept: Texts<T> = {}
  for (const [code, text] of Object.entries(texts) as [TextLanguage, T][]) {
    const blank = Object.values(text).every((value) => !value.replace(/<p><\/p>|<p><br><\/p>/g, '').trim())
    if (code === 'en' || !blank) kept[code] = text
  }
  return kept
}

/** A time from a `datetime-local` field, as the API takes it. */
export const fromLocalInput = (value: string) => (value ? new Date(value).toISOString() : null)

/** A stored time for a `datetime-local` field, in this browser's time zone. */
export function toLocalInput(value?: string | null) {
  if (!value) return ''
  const date = new Date(value)
  const pad = (number: number) => String(number).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`
}

/** Tags typed as one line, separated by commas. */
export const parseTags = (value: string) =>
  value
    .split(',')
    .map((tag) => tag.trim())
    .filter(Boolean)
