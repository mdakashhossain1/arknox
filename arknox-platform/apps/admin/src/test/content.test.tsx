import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'

vi.setConfig({ testTimeout: 15_000 })
import { ToastProvider } from '@/components/ui/toast'
import App from '../App'
import type { Session, Staff, StaffRole } from '../data'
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
const ready = (role: StaffRole = 'support'): Session => ({ step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 })

function serve(routes: Record<string, { status?: number; body?: unknown }>) {
  const calls: { method: string; path: string; body?: unknown }[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '')
    const method = init?.method ?? 'GET'
    calls.push({ method, path, body: typeof init?.body === 'string' ? JSON.parse(init.body) : undefined })
    const reply = routes[`${method} ${path}`] ?? { status: 404, body: { error: 'not_found' } }
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return calls
}

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

function open(path: string) {
  window.history.pushState(null, '', path)
  render(
    <ToastProvider>
      <App />
    </ToastProvider>,
  )
  return userEvent.setup()
}

const post = {
  pid: 'c0000000-0000-4000-8000-000000000001',
  slug: 'shipping-a-rust-api',
  title: 'Shipping a Rust API',
  languages: ['en', 'hi'],
  status: 'scheduled',
  category: null,
  author: 'Asha Rao',
  publishAt: '2027-01-05T04:30:00.000Z',
  updatedAt: '2026-12-20T10:00:00.000Z',
}

test('the blog list shows each post with its status and languages', async () => {
  serve({
    'GET /auth/session': { body: ready() },
    'GET /content/posts?': { body: { items: [post], deployHook: false } },
  })
  open('/content')
  expect(await screen.findByText('Shipping a Rust API', undefined, { timeout: 8000 })).toBeTruthy()
  expect(screen.getAllByText(m.content_status_scheduled()).length).toBeGreaterThan(0)
  expect(screen.getByText('/blog/post/shipping-a-rust-api')).toBeTruthy()
  // No deploy hook: staff are told the site updates on its next build.
  expect(screen.getByText(m.content_no_hook())).toBeTruthy()
})

test('a testimonial is saved with only the languages written in, and staff are told when the site shows it', async () => {
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /content/testimonials': { body: { items: [], deployHook: true } },
    'POST /content/testimonials': { body: { pid: 'd0000000-0000-4000-8000-000000000001', site: 'started' } },
  })
  const user = open('/content/testimonials')
  await user.click(await screen.findByRole('button', { name: m.content_testimonial_add() }, { timeout: 8000 }))
  const dialog = await screen.findByRole('dialog')
  await user.type(within(dialog).getByLabelText(m.content_person_name()), 'Ravi Kumar')
  await user.type(within(dialog).getAllByLabelText(m.content_quote())[0]!, 'Clear and on time.')
  await user.click(within(dialog).getByRole('switch'))
  await user.click(within(dialog).getByRole('button', { name: m.save() }))

  await waitFor(() => expect(calls.some((call) => call.path === '/content/testimonials' && call.method === 'POST')).toBe(true))
  expect(calls.find((call) => call.path === '/content/testimonials' && call.method === 'POST')?.body).toEqual({
    name: 'Ravi Kumar',
    texts: { en: { role: '', quote: 'Clear and on time.' } },
    photo: null,
    rating: null,
    shown: true,
  })
  expect(await screen.findByText(m.content_site_started())).toBeTruthy()
})

test('a portfolio item cannot be saved without a picture', async () => {
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /content/portfolio': { body: { items: [], deployHook: true } },
    'POST /content/portfolio': { status: 400, body: { error: 'image_required' } },
  })
  const user = open('/content/portfolio')
  await user.click(await screen.findByRole('button', { name: m.content_portfolio_add() }, { timeout: 8000 }))
  const dialog = await screen.findByRole('dialog')
  await user.type(within(dialog).getAllByLabelText(m.content_portfolio_title())[0]!, 'Steel website')
  await user.click(within(dialog).getByRole('button', { name: m.save() }))
  expect(await within(dialog).findByText(m.error_image_required())).toBeTruthy()
  expect(calls.find((call) => call.path === '/content/portfolio' && call.method === 'POST')?.body).toMatchObject({ images: [], link: null, texts: { en: { title: 'Steel website', description: '' } } })
})

test('FAQ questions are put in order within their group', async () => {
  const group = {
    pid: 'e0000000-0000-4000-8000-000000000001',
    texts: { en: { name: 'General' } },
    items: [
      { pid: 'f0000000-0000-4000-8000-000000000001', texts: { en: { question: 'First?', answer: 'Yes.' } }, shown: true },
      { pid: 'f0000000-0000-4000-8000-000000000002', texts: { en: { question: 'Second?', answer: 'No.' } }, shown: false },
    ],
  }
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /content/faq': { body: { groups: [group], deployHook: true } },
    'PUT /content/faq/order': { body: { site: 'started' } },
  })
  const user = open('/content/faq')
  await user.click(await screen.findByRole('button', { name: m.content_move_up({ name: 'Second?' }) }, { timeout: 8000 }))
  await waitFor(() => expect(calls.some((call) => call.method === 'PUT')).toBe(true))
  expect(calls.find((call) => call.method === 'PUT')?.body).toEqual({
    groups: [{ pid: group.pid, items: ['f0000000-0000-4000-8000-000000000002', 'f0000000-0000-4000-8000-000000000001'] }],
  })
})

test('finance staff have no content area', async () => {
  serve({ 'GET /auth/session': { body: ready('finance') } })
  open('/content')
  expect(await screen.findByText(m.not_found_hint(), undefined, { timeout: 8000 })).toBeTruthy()
  expect(screen.queryByRole('link', { name: m.nav_content() })).toBeNull()
})

const stored = {
  ...post,
  texts: { en: { title: 'Shipping a Rust API', excerpt: '', body: '<p>Hello</p>', seoTitle: '', seoDescription: '' } },
  tags: [],
  cover: null,
  published: false,
  status: 'draft' as string,
  publishAt: null as string | null,
}

test('a post keeps its first publishing date when it is saved again', async () => {
  const path = `/content/posts/${post.pid}`
  const routes = {
    'GET /auth/session': { body: ready() },
    'GET /content/categories': { body: [] },
    [`GET ${path}`]: { body: stored },
    [`PUT ${path}`]: { body: { site: 'started' } },
  }
  const calls = serve(routes)
  const user = open(path)
  await user.click(await screen.findByRole('combobox', { name: m.content_status() }))
  await user.click(await screen.findByRole('option', { name: m.content_status_published() }))
  await user.click(screen.getByRole('button', { name: m.content_publish() }))
  const saves = () => calls.filter((call) => call.method === 'PUT').map((call) => call.body as { publishAt: string | null })
  await waitFor(() => expect(saves()).toHaveLength(1))
  // Published for the first time: the server dates it.
  expect(saves()[0]!.publishAt).toBeNull()
  routes[`GET ${path}`] = { body: { ...stored, published: true, status: 'published', publishAt: '2026-12-22T08:00:00.000Z' } }
  await user.type(screen.getAllByLabelText(m.content_post_title())[0]!, '!')
  await user.click(await screen.findByRole('button', { name: m.content_update() }))
  await waitFor(() => expect(saves()).toHaveLength(2))
  expect(saves()[1]!.publishAt).toBe('2026-12-22T08:00:00.000Z')
})

test('saving opens the language tab whose required field is empty', async () => {
  const path = `/content/posts/${post.pid}`
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /content/categories': { body: [] },
    [`GET ${path}`]: { body: { ...stored, texts: { ...stored.texts, hi: { title: '', excerpt: 'सार', body: '<p>नमस्ते</p>', seoTitle: '', seoDescription: '' } } } },
  })
  const user = open(path)
  await user.type((await screen.findAllByLabelText(m.content_post_title()))[0]!, '!')
  const hindi = screen.getByRole('tab', { name: new RegExp(new Intl.DisplayNames(['hi'], { type: 'language' }).of('hi')!) })
  expect(hindi.getAttribute('aria-selected')).toBe('false')
  await user.click(screen.getByRole('button', { name: m.content_save_draft() }))
  expect(hindi.getAttribute('aria-selected')).toBe('true')
  expect(calls.some((call) => call.method === 'PUT')).toBe(false)
})

test('a post without its text is stopped before it is sent', async () => {
  const path = `/content/posts/${post.pid}`
  const calls = serve({
    'GET /auth/session': { body: ready() },
    'GET /content/categories': { body: [] },
    [`GET ${path}`]: { body: { ...stored, texts: { en: { ...stored.texts.en, body: '' } } } },
  })
  const user = open(path)
  // The editor is lazy: wait for it. Nothing is marked before the post is sent.
  await screen.findAllByRole('textbox', { name: m.content_post_body() })
  await user.type(screen.getAllByLabelText(m.content_post_title())[0]!, '!')
  expect(screen.queryByText(m.field_required())).toBeNull()
  await user.click(screen.getByRole('button', { name: m.content_save_draft() }))
  expect(await screen.findByText(m.field_required())).toBeTruthy()
  expect(calls.some((call) => call.method === 'PUT')).toBe(false)
})
