import { cleanup, screen, waitFor, within } from '@testing-library/react'
import { expect, test, vi } from 'vitest'
import type { Quotation, QuotationSummary, QuoteDocument, SalesClient, SalesDefaults } from '../data'
import { salesApi } from '../data/salesApi'
import { formatDueDate, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { open, prepare, serve } from './server'

prepare()

const pid = '9a1c2b3a-0000-4000-8000-0000000000a1'
const path = `/quotations/${pid}`
const page = `/sales/quotations/${pid}`

const client = (number: number): SalesClient => ({
  pid: `4d1c2b3a-0000-4000-8000-${String(number).padStart(12, '0')}`,
  legalName: `Client ${number}`,
  contactName: 'Meera Das',
  email: `c${number}@example.com`,
  phone: '',
  country: 'IN',
  state: '16',
  taxId: '',
  address: 'Agartala',
  account: false,
})

const document: QuoteDocument = {
  clientPid: client(1).pid,
  title: 'Shop website',
  currency: 'INR',
  validUntil: '2027-01-04',
  language: 'en',
  lines: [{ pid: 'l1', name: 'Design', sac: '', quantity: 1, unit: 'fixed', rate: 1_000_000, details: '' }],
  discount: 0,
  tax: 'auto',
  stages: [],
  sections: [],
  terms: '',
  show: { company: true, certificates: false, bank: false, signature: false },
}
const totals = { subtotal: 1_000_000, discount: 0, taxable: 1_000_000, taxes: [], tax: 0, total: 1_000_000 }
const version = (number: number) => ({ version: number, issuedAt: '2026-12-20T06:00:00Z', document, totals, pdfUrl: `/api/v1/admin${path}/versions/${number}/pdf` })

const quotation = (changes: Partial<Quotation> = {}): Quotation => ({
  pid,
  number: 'Q-0001',
  status: 'sent',
  revision: 1,
  client: client(1),
  versions: [version(1)],
  totals,
  opened: { count: 0 },
  activity: [],
  ...changes,
})
const defaults: SalesDefaults = { taxRate: 1800, seller: { country: 'IN', state: '16' }, terms: '', companyName: 'Arknox', today: '2026-12-20' }
const clientPage = (items: SalesClient[], total = items.length) => ({ body: { items, total, totalUnfiltered: total } })

const summary: QuotationSummary = { pid, number: 'Q-0001', version: 2, client: 'Client 1', clientPid: client(1).pid, title: 'Shop website', total: 1_000_000, currency: 'INR', status: 'sent', validUntil: '2027-01-04' }
const list = (items: QuotationSummary[], total = items.length) => ({ body: { items, total, totalUnfiltered: total, counts: { draft: 0, sent: total, accepted: 0, closed: 0 } } })

/** Collects what a click on a made-up link would download. */
function downloads() {
  const urls: string[] = []
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    urls.push(this.getAttribute('href') ?? '')
  })
  return urls
}

test('Continue draft opens the open draft instead of asking for another version', async () => {
  const sent = serve('finance', {
    [`GET ${path}`]: { body: quotation({ draft: document }) },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
    [`POST ${path}/versions`]: { status: 409, body: { error: 'locked' } },
  })
  const user = open(page)
  await user.click(await screen.findByRole('button', { name: m.row_actions({ name: 'Q-0001' }) }))
  await user.click(await screen.findByRole('menuitem', { name: m.quote_continue_draft() }))
  await waitFor(() => expect(window.location.pathname).toBe(`${page}/edit`))
  expect(sent('POST', `${path}/versions`)).toHaveLength(0)
})

test('the preview of a draft carries the draft version and total, not the issued ones', async () => {
  serve('finance', {
    [`GET ${path}`]: { body: quotation({ draft: { ...document, validUntil: '2027-02-01' }, totals: { ...totals, total: 7_700_000 } }) },
    'GET /quotations/defaults': { body: defaults },
    [`POST ${path}/preview`]: { status: 500, body: { error: 'pdf_failed' } },
  })
  const user = open(page)
  await user.click((await screen.findAllByRole('button', { name: m.quote_preview_short() }))[0]!)
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByRole('heading', { name: m.quote_preview_title({ name: 'Q-0001 v2' }) })).toBeTruthy()
})

test('the list downloads the issued version, and a first draft offers no download', async () => {
  const urls = downloads()
  const draft = { ...summary, pid: pid.replace('a1', 'a2'), number: undefined, status: 'draft' as const, title: 'New site' }
  serve('finance', { 'GET /quotations': list([summary, draft]) })
  const user = open('/sales/quotations')
  await user.click((await screen.findAllByRole('button', { name: m.row_actions({ name: 'Q-0001' }) }))[0]!)
  await user.click(await screen.findByRole('menuitem', { name: m.download() }))
  expect(urls).toEqual([`/api/v1/admin${path}/versions/2/pdf`])
  await user.click(screen.getAllByRole('button', { name: m.row_actions({ name: 'New site' }) })[0]!)
  expect(await screen.findByRole('menuitem', { name: m.edit() })).toBeTruthy()
  expect(screen.queryByRole('menuitem', { name: m.download() })).toBeNull()
})

test('copying the link of a quotation without one says so', async () => {
  serve('finance', { 'GET /quotations': list([summary]), [`GET ${path}`]: { body: quotation() } })
  const user = open('/sales/quotations')
  await user.click((await screen.findAllByRole('button', { name: m.row_actions({ name: 'Q-0001' }) }))[0]!)
  await user.click(await screen.findByRole('menuitem', { name: m.quote_copy_link() }))
  expect((await screen.findAllByText(m.quote_no_link())).length).toBeGreaterThan(0)
})

test('a page past the end moves to the last page', async () => {
  const sent = serve('finance', { 'GET /quotations': (call) => list(call.query.includes('page=2') ? [summary] : [], 11) })
  open('/sales/quotations?page=9')
  expect((await screen.findAllByText('Shop website')).length).toBeGreaterThan(0)
  expect(sent('GET', '/quotations').at(-1)!.query).toContain('page=2')
})

test('every page of clients is read', async () => {
  const all = Array.from({ length: 205 }, (_, index) => client(index + 1))
  const sent = serve('finance', {
    'GET /clients/list': (call) => {
      const number = Number(new URLSearchParams(call.query).get('page'))
      return clientPage(all.slice((number - 1) * 100, number * 100), all.length)
    },
  })
  expect(await salesApi.clientOptions()).toHaveLength(205)
  expect(sent('GET', '/clients/list')).toHaveLength(3)
})

test('a draft of a client missing from the list keeps that client and can be saved', async () => {
  const draft = { ...document, clientPid: client(500).pid }
  const quote = quotation({ status: 'draft', number: undefined, versions: [], client: client(500), draft })
  const sent = serve('finance', {
    [`GET ${path}`]: { body: quote },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
    [`PUT ${path}/draft`]: { body: quote },
  })
  const user = open(`${page}/edit`)
  expect(await screen.findByDisplayValue('Client 500')).toBeTruthy()
  await user.type(screen.getByLabelText(m.quote_column_title()), ' 2')
  await user.click(screen.getByRole('button', { name: m.quote_save_draft() }))
  await waitFor(() => expect(sent('PUT', `${path}/draft`)).toHaveLength(1))
  expect(sent('PUT', `${path}/draft`)[0]!.body).toMatchObject({ document: { clientPid: client(500).pid } })
})

test('a stage due on a date without a date is marked and not sent', async () => {
  const draft: QuoteDocument = { ...document, stages: [{ pid: 's1', title: 'Launch', basis: 'percent', percent: 50, amount: 0, due: 'date' }] }
  const quote = quotation({ status: 'draft', number: undefined, versions: [], draft })
  const sent = serve('finance', {
    [`GET ${path}`]: { body: quote },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
    [`PUT ${path}/draft`]: { status: 400, body: { error: 'invalid_request' } },
  })
  const user = open(`${page}/edit`)
  await user.type(await screen.findByLabelText(m.quote_column_title()), ' 2')
  expect(screen.queryByText(m.field_required())).toBeNull()
  await user.click(screen.getByRole('button', { name: m.quote_save_draft() }))
  expect(await screen.findByText(m.quote_check_marked())).toBeTruthy()
  expect(screen.getByText(m.field_required())).toBeTruthy()
  expect(sent('PUT', `${path}/draft`)).toHaveLength(0)
})

test('numbers and details past their limits are marked and not sent', async () => {
  const [line] = document.lines
  const draft: QuoteDocument = {
    ...document,
    lines: [{ ...line!, quantity: 1_000_001, rate: 1, details: `<p>${'a'.repeat(2_001)}</p>` }],
    stages: [{ pid: 's1', title: 'All', basis: 'percent', percent: 100, amount: 0, due: 'acceptance' }],
  }
  const sent = serve('finance', {
    [`GET ${path}`]: { body: quotation({ status: 'draft', versions: [], draft }) },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
  })
  const user = open(`${page}/edit`)
  const title = await screen.findByLabelText(m.quote_column_title())
  // The details are open and marked before anything is saved.
  expect(await screen.findByText(m.quote_details_long({ limit: '2,000', count: '2,001' }))).toBeTruthy()
  await user.type(title, ' 2')
  const percent = screen.getByLabelText<HTMLInputElement>(m.quote_percent())
  await user.clear(percent)
  await user.type(percent, '150')
  await user.click(screen.getByRole('button', { name: m.quote_save_draft() }))
  expect(percent.value).toBe('150')
  expect(await screen.findByText(m.number_at_most({ limit: '1,000,000' }))).toBeTruthy()
  expect(screen.getByText(m.number_at_most({ limit: '100%' }))).toBeTruthy()
  expect(sent('PUT', `${path}/draft`)).toHaveLength(0)
})

test('what an incomplete quotation lacks is listed in words', async () => {
  const draft = { ...summary, number: undefined, status: 'draft' as const }
  serve('finance', {
    'GET /quotations': list([draft]),
    [`POST ${path}/issue`]: { status: 409, body: { error: 'incomplete', errors: { missing: ['client_region', 'company'] } } },
  })
  const user = open('/sales/quotations?view=draft')
  await user.click((await screen.findAllByRole('button', { name: m.row_actions({ name: 'Shop website' }) }))[0]!)
  await user.click(await screen.findByRole('menuitem', { name: m.quote_issue_copy() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(dialog.getByRole('button', { name: m.quote_issue_copy() }))
  const items = `${m.quote_missing_region()} and ${m.quote_missing_company()}`
  expect(await dialog.findByText(m.quote_still_needed_list({ items }))).toBeTruthy()
})

test('only the current version can be mailed again', async () => {
  const mail = (activity: string, number: number, to: string) => ({ pid: activity, at: '2026-12-20T06:00:00Z', kind: 'sent' as const, version: number, to, delivery: 'failed' as const })
  serve('finance', {
    [`GET ${path}`]: { body: quotation({ versions: [version(1), version(2)], activity: [mail('m2', 2, 'new@example.com'), mail('m1', 1, 'old@example.com')] }) },
    'GET /quotations/defaults': { body: defaults },
  })
  const user = open(page)
  await user.click(await screen.findByRole('tab', { name: m.tab_activity() }))
  const row = (email: string) => within(screen.getByText(m.quote_activity_sent({ email })).closest('li')!)
  expect(row('new@example.com').getByRole('button', { name: m.quote_resend() })).toBeTruthy()
  expect(row('old@example.com').queryByRole('button', { name: m.quote_resend() })).toBeNull()
})

test('an acceptance names the version on screen and shows a newer one when it was issued meanwhile', async () => {
  let newer = false
  serve('finance', {
    [`GET ${path}`]: () => ({ body: quotation(newer ? { versions: [version(1), { ...version(2), totals: { ...totals, taxable: 2_000_000 } }] } : {}) }),
    'GET /quotations/defaults': { body: defaults },
  })
  const versions: unknown[] = []
  vi.stubGlobal(
    'XMLHttpRequest',
    class {
      status = 409
      response: unknown = { error: 'version_changed' }
      upload = {}
      onload?: () => void
      open() {}
      send(form: FormData) {
        versions.push(form.get('version'))
        newer = true
        this.onload?.()
      }
    },
  )
  const user = open(page)
  await user.click((await screen.findAllByRole('button', { name: m.quote_record_acceptance() }))[0]!)
  const dialog = within(await screen.findByRole('dialog'))
  await user.type(dialog.getByLabelText(m.quote_reference()), 'PO-7')
  await user.click(dialog.getByRole('button', { name: m.quote_accept_submit() }))
  expect(await dialog.findByText(m.error_version_changed())).toBeTruthy()
  expect(await dialog.findByText(m.quote_accept_title({ name: 'Q-0001 v2' }))).toBeTruthy()
  expect(dialog.getByText(m.quote_amount_plus_tax({ amount: formatMoney(2_000_000, 'INR') }))).toBeTruthy()
  await user.click(dialog.getByRole('button', { name: m.quote_accept_submit() }))
  await waitFor(() => expect(versions).toEqual(['1', '2']))
})

test('a won lead shows its status without offering to change it', async () => {
  const lead = { pid, title: 'Shop website', source: 'website', tenderNumber: '', contactName: 'Meera Das', email: 'm@example.com', phone: '', country: 'IN', value: 0, currency: 'INR', status: 'won', requirements: '', files: [], quotations: [], updatedAt: '2026-12-20T06:00:00Z' }
  serve('finance', { [`GET /leads/${pid}`]: { body: lead } })
  open(`/sales/leads/${pid}`)
  const status = await screen.findByRole('combobox', { name: m.column_status() })
  expect(status.hasAttribute('data-disabled')).toBe(true)
  expect(status.getAttribute('title')).toBe(m.lead_won_locked())
})

const plainLead = { pid, title: 'Shop website', source: 'website', tenderNumber: '', contactName: 'Meera Das', email: 'm@example.com', phone: '', country: 'IN', value: 0, status: 'new', requirements: '', files: [], quotations: [], updatedAt: '2026-12-20T06:00:00Z' }

test.each([['empty', { currency: '' }], ['missing', {}]])('a lead without a value, its currency %s, can be edited and quoted', async (_, currency) => {
  serve('finance', {
    [`GET /leads/${pid}`]: { body: { ...plainLead, ...currency } },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
  })
  const user = open(`/sales/leads/${pid}`)
  await user.click(await screen.findByRole('button', { name: m.edit() }))
  const dialog = within(await screen.findByRole('dialog'))
  expect(dialog.getByLabelText<HTMLInputElement>(m.lead_value()).value).toBe('₹0.00')
  cleanup()
  open(`/sales/quotations/new?lead=${pid}`)
  expect((await screen.findByLabelText<HTMLInputElement>(m.quote_discount())).value).toBe('₹0.00')
})

test('money without a currency is a plain number', () => {
  expect([formatMoney(0, ''), formatMoney(125_050, undefined)]).toEqual(['0.00', '1,250.50'])
})

test('a new version nobody has opened yet shows so, and its issue is in the activity', async () => {
  const activity = [
    { pid: 'a2', at: '2026-12-21T06:00:00Z', kind: 'issued' as const, version: 2 },
    { pid: 'a1', at: '2026-12-20T06:00:00Z', kind: 'numbered' as const, version: 1 },
  ]
  serve('finance', {
    [`GET ${path}`]: { body: quotation({ versions: [version(1), version(2)], opened: { count: 3 }, activity }) },
    'GET /quotations/defaults': { body: defaults },
  })
  const user = open(page)
  expect(await screen.findByText(m.quote_not_opened())).toBeTruthy()
  await user.click(screen.getByRole('tab', { name: m.tab_activity() }))
  expect(screen.getByText(m.quote_activity_issued({ version: '2' }))).toBeTruthy()
  expect(screen.getByText(m.quote_activity_numbered())).toBeTruthy()
})

test("the client's own acceptance is not shown as recorded by staff", async () => {
  const acceptance = { at: '2026-12-21', version: 1, by: 'Amrita Sen', designation: 'Partner' }
  const signer = { name: m.quote_signer_with_designation({ name: 'Amrita Sen', designation: 'Partner' }), date: formatDueDate('2026-12-21') }
  for (const [how, text] of [['link', m.quote_accepted_by_client(signer)], ['email', m.quote_accepted_by(signer)]] as const) {
    serve('finance', { [`GET ${path}`]: { body: quotation({ status: 'accepted', acceptance: { ...acceptance, how } }) }, 'GET /quotations/defaults': { body: defaults } })
    open(page)
    expect(await screen.findByText(text)).toBeTruthy()
    cleanup()
  }
})

test('every wrong field is marked on the first try, also when the discount is too large', async () => {
  const draft: QuoteDocument = { ...document, discount: 2_000_000, lines: [{ ...document.lines[0]!, quantity: 1.005 }] }
  const sent = serve('finance', {
    [`GET ${path}`]: { body: quotation({ status: 'draft', number: undefined, versions: [], draft }) },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
  })
  const user = open(`${page}/edit`)
  await user.type(await screen.findByLabelText(m.quote_column_title()), ' 2')
  expect(screen.getByText(m.quote_discount_too_large())).toBeTruthy()
  expect(screen.queryByText(m.number_two_decimals())).toBeNull()
  await user.click(screen.getByRole('button', { name: m.quote_save_draft() }))
  expect(await screen.findByText(m.number_two_decimals())).toBeTruthy()
  expect(screen.getByText(m.quote_check_marked())).toBeTruthy()
  expect(sent('PUT', `${path}/draft`)).toHaveLength(0)
})

test('the new quotation page renders and an item opens its folded details', async () => {
  serve('finance', { 'GET /quotations/defaults': { body: defaults }, 'GET /clients/list': clientPage([client(1)]) })
  const user = open('/sales/quotations/new')
  expect(await screen.findByRole('heading', { name: m.quote_new() })).toBeTruthy()
  const details = screen.getByRole('button', { name: m.quote_details() })
  expect(details.getAttribute('aria-expanded')).toBe('false')
  await user.click(details)
  expect(details.getAttribute('aria-expanded')).toBe('true')
})
test('saving a new quotation again keeps its key until the document changes', async () => {
  const sent = serve('finance', {
    [`GET /leads/${pid}`]: { body: { ...plainLead, client: { pid: client(1).pid, name: 'Client 1' } } },
    'GET /quotations/defaults': { body: defaults },
    'GET /clients/list': clientPage([client(1)]),
    'POST /quotations': { status: 500, body: { error: 'internal' } },
  })
  const user = open(`/sales/quotations/new?lead=${pid}`)
  const item = await screen.findByLabelText(m.quote_item())
  await user.type(item, 'Design')
  const save = screen.getByRole('button', { name: m.quote_save_draft() })
  const posts = () => sent('POST', '/quotations')
  await user.click(save)
  await waitFor(() => expect(posts()).toHaveLength(1))
  await waitFor(() => expect(save.hasAttribute('disabled')).toBe(false))
  await user.click(save)
  await waitFor(() => expect(posts()).toHaveLength(2))
  await waitFor(() => expect(save.hasAttribute('disabled')).toBe(false))
  await user.type(item, ' work')
  await user.click(save)
  await waitFor(() => expect(posts()).toHaveLength(3))
  const [first, again, changed] = posts().map((call) => call.key)
  expect(first).toMatch(/^[0-9a-f-]{36}$/)
  expect(again).toBe(first)
  expect(changed).not.toBe(first)
})

test('sending a new quotation that was made before and changed since opens it instead', async () => {
  const draft = { ...document, title: 'Changed by a colleague' }
  const made = { body: quotation({ status: 'draft', number: undefined, versions: [], revision: 2, draft }) }
  const sent = serve('finance', {
    [`GET /leads/${pid}`]: { body: { ...plainLead, client: { pid: client(1).pid, name: 'Client 1' } } },
    [`GET ${path}`]: made,
    'GET /quotations/defaults': { body: { ...defaults, sender: { fromName: 'Arknox', fromAddress: 'sales@example.com' } } },
    'GET /clients/list': clientPage([client(1)]),
    'POST /quotations': made,
  })
  const user = open(`/sales/quotations/new?lead=${pid}`)
  await user.type(await screen.findByLabelText(m.quote_item()), 'Design')
  const rate = screen.getByLabelText(m.quote_rate())
  await user.clear(rate)
  await user.type(rate, '10000')
  await user.click(screen.getAllByRole('button', { name: m.quote_send() })[0]!)
  await waitFor(() => expect(window.location.pathname).toBe(`${page}/edit`))
  expect(await screen.findByDisplayValue('Changed by a colleague')).toBeTruthy()
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(sent('POST', '/quotations')).toHaveLength(1)
})

test('sending from a new quotation goes to its page, not through the editor', async () => {
  let issued = false
  const draft = { ...document, lines: document.lines }
  const sent = serve('finance', {
    [`GET /leads/${pid}`]: { body: { ...plainLead, client: { pid: client(1).pid, name: 'Client 1' } } },
    [`GET ${path}`]: () => ({ body: quotation(issued ? {} : { status: 'draft', number: undefined, versions: [], draft }) }),
    'GET /quotations/defaults': { body: { ...defaults, sender: { fromName: 'Arknox', fromAddress: 'sales@example.com' } } },
    'GET /clients/list': clientPage([client(1)]),
    'POST /quotations': { body: quotation({ status: 'draft', number: undefined, versions: [], draft }) },
    [`POST ${path}/send`]: () => {
      issued = true
      return {}
    },
  })
  const user = open(`/sales/quotations/new?lead=${pid}`)
  await user.type(await screen.findByLabelText(m.quote_item()), 'Design')
  const rate = screen.getByLabelText(m.quote_rate())
  await user.clear(rate)
  await user.type(rate, '10000')
  const visited: string[] = []
  const replaceState = window.history.replaceState.bind(window.history)
  vi.spyOn(window.history, 'replaceState').mockImplementation((state, unused, url) => {
    if (url) visited.push(new URL(url, window.location.href).pathname)
    replaceState(state, unused, url)
  })
  await user.click(screen.getAllByRole('button', { name: m.quote_send() })[0]!)
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(await dialog.findByRole('button', { name: m.quote_send() }))
  await waitFor(() => expect(sent('POST', `${path}/send`)).toHaveLength(1))
  expect(await screen.findByRole('tab', { name: m.quote_versions() })).toBeTruthy()
  expect(visited).toContain(page)
  expect(visited).not.toContain(`${page}/edit`)
})
