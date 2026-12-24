import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import type { PublicQuote } from '../data/sales'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'

const token = 'tok_7f2c9d'

const quote = (changes: Partial<PublicQuote> = {}): PublicQuote => ({
  state: 'open',
  number: 'Q-0012',
  version: 2,
  title: 'Shop website',
  language: 'en',
  currency: 'INR',
  validUntil: '2027-01-05',
  linkExpiresOn: '2027-01-05',
  company: { name: 'ARKnox', lines: ['Sample street 1', 'Agartala'], taxId: '16ABCDE1234F1Z5', email: 'hello@example.org' },
  client: 'Asha Studio',
  lines: [
    { name: 'Shop website', details: '<p>Up to ten pages.</p>', quantity: 1, unit: 'fixed', rate: 4_000_000, amount: 4_000_000 },
    { name: 'Maintenance', details: '', quantity: 4, unit: 'month', rate: 500_000, amount: 2_000_000 },
  ],
  stages: [
    { title: 'Advance', amount: 3_000_000, due: 'acceptance' },
    { title: 'Delivery', amount: 4_080_000, due: 'date', date: '2027-02-01' },
  ],
  sections: [{ heading: 'About this work', body: '<p>Design, build and launch.</p>' }],
  terms: '<p>Work starts after the advance.</p>',
  totals: {
    subtotal: 6_000_000,
    discount: 0,
    taxable: 6_000_000,
    taxes: [{ kind: 'igst', rate: 1800, amount: 1_080_000 }],
    tax: 1_080_000,
    total: 7_080_000,
    sampleTax: true,
  },
  ...changes,
})

type Reply = [status: number, body?: unknown]
type Route = (body: Record<string, unknown>) => Reply | Promise<Reply>

function serve(routes: Record<string, Route>) {
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/sales/quotation-link', '')
    const route = init?.method === 'POST' ? routes[path] : undefined
    const [status, body] = route ? await route(JSON.parse(String(init?.body))) : [404, { error: 'not_found' }]
    if (path === '/pdf' && status === 200) return new Response('%PDF-1.7', { headers: { 'Content-Type': 'application/pdf' } })
    return new Response(JSON.stringify(body ?? null), { status })
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

const bodies = (fetch: ReturnType<typeof serve>, path: string) =>
  fetch.mock.calls
    .filter(([url]) => url === `/api/v1/sales/quotation-link${path}`)
    .map(([, init]) => JSON.parse(String(init?.body)))

function open(hash = token) {
  window.history.pushState(null, '', `/q#${hash}`)
  const user = userEvent.setup()
  render(<App />)
  return user
}

async function fillAndAccept(user: ReturnType<typeof userEvent.setup>, code = '482913') {
  await user.click((await screen.findAllByRole('button', { name: m.quote_accept_quotation() }))[0])
  const dialog = await screen.findByRole('dialog')
  await within(dialog).findByText(m.quote_code_sent({ email: 'm***@example.org' }))
  await user.type(within(dialog).getByLabelText(m.quote_your_name()), 'Meera Rao')
  await user.type(within(dialog).getByLabelText(m.quote_designation()), 'Director')
  const firstDigit = within(dialog).getAllByLabelText(m.quote_code()).find((element) => element.tagName === 'INPUT')!
  await user.type(firstDigit, code)
  await user.click(within(dialog).getByRole('checkbox'))
  await user.click(within(dialog).getByRole('button', { name: m.quote_accept() }))
  return dialog
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('each of the six code inputs has its own digit label', async () => {
  serve({ '/view': () => [200, quote()], '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }] })
  const user = open()
  await user.click((await screen.findAllByRole('button', { name: m.quote_accept_quotation() }))[0])
  const dialog = await screen.findByRole('dialog')
  for (let digit = 1; digit <= 6; digit++) {
    expect(within(dialog).getByRole('textbox', { name: new RegExp(m.digit_of({ digit: String(digit) })) })).toBeTruthy()
  }
})

test('the page loads the quotation with the token in the body, never in the address', async () => {
  const fetch = serve({ '/view': () => [200, quote()] })
  open()
  expect(await screen.findByRole('heading', { name: m.quote_heading({ number: 'Q-0012', version: '2' }) })).toBeTruthy()
  expect(screen.getByText(m.quote_for({ name: 'Asha Studio' }))).toBeTruthy()
  expect(screen.getAllByText(formatMoney(7_080_000, 'INR')).length).toBeGreaterThan(0)
  expect(screen.getByText(m.quote_sample_tax())).toBeTruthy()
  expect(screen.getByText('16ABCDE1234F1Z5')).toBeTruthy()
  expect(bodies(fetch, '/view')).toEqual([{ token }])
  for (const [url] of fetch.mock.calls) expect(url).not.toContain(token)
  expect(document.querySelector('meta[name="robots"]')?.getAttribute('content')).toContain('noindex')
})

test('an unknown link shows one neutral message', async () => {
  serve({ '/view': () => [404, { error: 'link_unavailable' }] })
  open('wrong')
  expect(await screen.findByRole('heading', { name: m.quote_unavailable() })).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.retry() })).toBeNull()
})

test('an expired quotation shows without Accept or Download', async () => {
  serve({ '/view': () => [200, quote({ state: 'expired', totals: { ...quote().totals, sampleTax: false } })] })
  open()
  expect(await screen.findByText(m.quote_expired({ date: new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date('2027-01-05')) }))).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.quote_accept_quotation() })).toBeNull()
  expect(screen.queryByRole('button', { name: m.quote_download() })).toBeNull()
  expect(screen.queryByText(m.quote_sample_tax())).toBeNull()
})

test('the PDF downloads as a file named after the number', async () => {
  const fetch = serve({ '/view': () => [200, quote()], '/pdf': () => [200] })
  const objectUrl = vi.fn(() => 'blob:quote')
  // jsdom has no object addresses; this file runs in its own environment.
  Object.assign(URL, { createObjectURL: objectUrl, revokeObjectURL: vi.fn() })
  const click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    expect(this.download).toBe('Q-0012.pdf')
  })
  const user = open()
  await user.click(await screen.findByRole('button', { name: m.quote_download() }))
  await waitFor(() => expect(click).toHaveBeenCalled())
  expect(objectUrl).toHaveBeenCalled()
  expect(bodies(fetch, '/pdf')).toEqual([{ token }])
})

test('accepting sends the code, name and version, then shows the accepted page', async () => {
  let accepted = false
  const fetch = serve({
    '/view': () => [200, accepted ? quote({ state: 'accepted', accepted: { on: '2026-12-20', name: 'Meera Rao' } }) : quote()],
    '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }],
    '/accept': () => {
      accepted = true
      return [200, {}]
    },
  })
  const user = open()
  await fillAndAccept(user)
  expect(await screen.findByText(m.quote_thanks())).toBeTruthy()
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(screen.queryByRole('button', { name: m.quote_accept_quotation() })).toBeNull()
  expect(bodies(fetch, '/code')).toEqual([{ token }])
  expect(bodies(fetch, '/accept')).toEqual([
    { token, version: 2, code: '482913', ticket: 'tkt-1', name: 'Meera Rao', designation: 'Director', agreed: true },
  ])
})

test('a wrong code stays in the form with the input kept', async () => {
  serve({
    '/view': () => [200, quote()],
    '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }],
    '/accept': () => [422, { error: 'invalid_code' }],
  })
  const user = open()
  const dialog = await fillAndAccept(user, '000000')
  expect(await within(dialog).findByText(m.quote_code_wrong())).toBeTruthy()
  expect((within(dialog).getByLabelText(m.quote_your_name()) as HTMLInputElement).value).toBe('Meera Rao')
})

test('a network error keeps the input', async () => {
  serve({
    '/view': () => [200, quote()],
    '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }],
    '/accept': () => Promise.reject(new TypeError('offline')),
  })
  const user = open()
  const dialog = await fillAndAccept(user)
  expect(await within(dialog).findByText(m.error_network())).toBeTruthy()
  expect((within(dialog).getByLabelText(m.quote_designation()) as HTMLInputElement).value).toBe('Director')
})

test('a newer version closes the form and asks for a review', async () => {
  let version = 2
  const fetch = serve({
    '/view': () => [200, quote({ version })],
    '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }],
    '/accept': () => {
      version = 3
      return [409, { error: 'version_changed' }]
    },
  })
  const user = open()
  await fillAndAccept(user)
  expect(await screen.findByText(m.quote_updated())).toBeTruthy()
  expect(screen.queryByText(m.quote_refused())).toBeNull()
  expect(screen.getByRole('heading', { name: m.quote_heading({ number: 'Q-0012', version: '3' }) })).toBeTruthy()
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  // The code mailed for version 2 ended with it: reopening asks for a new one.
  await user.click(screen.getAllByRole('button', { name: m.quote_accept_quotation() })[0])
  await within(await screen.findByRole('dialog')).findByText(m.quote_code_sent({ email: 'm***@example.org' }))
  expect(bodies(fetch, '/code')).toHaveLength(2)
})

test('reopening the form does not mail a second code', async () => {
  const fetch = serve({ '/view': () => [200, quote()], '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }] })
  const user = open()
  await user.click((await screen.findAllByRole('button', { name: m.quote_accept_quotation() }))[0])
  const dialog = await screen.findByRole('dialog')
  await within(dialog).findByText(m.quote_code_sent({ email: 'm***@example.org' }))
  await user.click(within(dialog).getByRole('button', { name: m.cancel() }))
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  await user.click(screen.getAllByRole('button', { name: m.quote_accept_quotation() })[0])
  expect(await within(await screen.findByRole('dialog')).findByText(m.quote_code_sent({ email: 'm***@example.org' }))).toBeTruthy()
  expect(bodies(fetch, '/code')).toHaveLength(1)
})

test('a refusal that leaves the quotation open is said on the page, until the form opens again', async () => {
  serve({
    '/view': () => [200, quote()],
    '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }],
    '/accept': () => [404, { error: 'link_unavailable' }],
  })
  const user = open()
  await fillAndAccept(user)
  const notice = (await screen.findByText(m.quote_refused())).closest('[role=alert]') as HTMLElement
  expect(within(notice).getByRole('link', { name: m.quote_refused_contact() }).getAttribute('href')).toContain('mailto:hello@example.org')
  await waitFor(() => expect(notice.contains(document.activeElement)).toBe(true))
  expect(screen.queryByRole('dialog')).toBeNull()
  await user.click(screen.getAllByRole('button', { name: m.quote_accept_quotation() })[0])
  await screen.findByRole('dialog')
  expect(screen.queryByText(m.quote_refused())).toBeNull()
})

test('a refused code request that leaves the quotation open is said too', async () => {
  serve({ '/view': () => [200, quote()], '/code': () => [404, { error: 'link_unavailable' }] })
  const user = open()
  await user.click((await screen.findAllByRole('button', { name: m.quote_accept_quotation() }))[0])
  expect(await screen.findByText(m.quote_refused())).toBeTruthy()
})

test('an expired or newer quotation shows its own text, not the general refusal', async () => {
  let refused = false
  serve({
    '/view': () => [200, quote(refused ? { state: 'expired' } : {})],
    '/code': () => [200, { email: 'm***@example.org', ticket: 'tkt-1' }],
    '/accept': () => {
      refused = true
      return [409, { error: 'expired' }]
    },
  })
  const user = open()
  await fillAndAccept(user)
  expect(await screen.findByText(m.quote_expired_ask())).toBeTruthy()
  expect(screen.queryByText(m.quote_refused())).toBeNull()
})
