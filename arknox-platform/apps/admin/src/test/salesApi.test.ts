import { afterEach, expect, test, vi } from 'vitest'
import { ApiError } from '../data'
import { salesApi } from '../data/salesApi'

type Call = { url: string; method: string; key: string | null; body?: unknown }

function serve(status: number, body: unknown) {
  const calls: Call[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, method: init?.method ?? 'GET', key: new Headers(init?.headers).get('Idempotency-Key'), body: init?.body && JSON.parse(init.body as string) })
    return new Response(JSON.stringify(body), { status })
  })
  return calls
}

afterEach(() => vi.unstubAllGlobals())

test('the client list sends only the filters that are set', async () => {
  const calls = serve(200, { items: [], total: 0, totalUnfiltered: 0 })
  await salesApi.salesClients({ account: 'no', search: ' asha ', sort: 'name', descending: false, page: 2, pageSize: 10 })
  expect(calls[0]!.url).toBe('/api/v1/admin/clients/list?account=no&q=asha&sort=name&dir=asc&page=2&pageSize=10')
})

test('saving a client creates it once and edits it by its public id', async () => {
  const input = { legalName: 'Asha Studio', contactName: '', email: 'a@example.org', phone: '', country: 'IN', state: '16', taxId: '', address: '' }
  let calls = serve(200, { pid: 'new-pid' })
  expect(await salesApi.saveSalesClient(input)).toBe('new-pid')
  expect(calls[0]).toMatchObject({ url: '/api/v1/admin/clients', method: 'POST', body: input })
  calls = serve(200, {})
  expect(await salesApi.saveSalesClient({ ...input, pid: 'abc' })).toBe('abc')
  expect(calls[0]).toMatchObject({ url: '/api/v1/admin/clients/abc', method: 'PUT', body: input })
})

test('an address only an unverified sign-up holds matches no client', async () => {
  serve(409, { error: 'email_unverified' })
  expect(await salesApi.findClient('new@example.org')).toBeNull()
  serve(409, { error: 'client_exists' })
  await expect(salesApi.saveSalesClient({ legalName: 'X', contactName: '', email: 'x@example.org', phone: '', country: '', state: '', taxId: '', address: '' })).rejects.toEqual(
    new ApiError('client_exists'),
  )
})

test('bank changes carry the authenticator code', async () => {
  const calls = serve(200, {})
  await salesApi.saveBankOnDocuments(false, '123456')
  expect(calls[0]).toMatchObject({ url: '/api/v1/admin/settings/bank-transfer', method: 'PATCH', body: { show: false, code: '123456' } })
})

test('a client page lists all of that client’s quotations', async () => {
  const calls = serve(200, { items: [], total: 0, totalUnfiltered: 0, counts: {} })
  await salesApi.quotations({ view: 'sent', search: ' Q-0001 ', page: 1, pageSize: 20 })
  expect(calls[0]!.url).toBe('/api/v1/admin/quotations?view=sent&q=Q-0001&page=1&pageSize=20')
  await salesApi.quotations({ view: 'draft', search: '', clientPid: 'c1', page: 1, pageSize: 20 })
  expect(calls[1]!.url).toBe('/api/v1/admin/quotations?client=c1&page=1&pageSize=20')
})

test('a new quotation is created once and its draft is saved with the revision', async () => {
  const document = { clientPid: 'c1' } as never
  const calls = serve(200, { pid: 'q1' })
  await salesApi.saveQuotation({ leadPid: 'l1', document })
  expect(calls[0]).toMatchObject({ url: '/api/v1/admin/quotations', method: 'POST', body: { leadPid: 'l1', document } })
  expect(calls[0]!.key).toMatch(/^[0-9a-f-]{36}$/)
  await salesApi.saveQuotation({ pid: 'q1', revision: 3, document })
  expect(calls[1]).toMatchObject({ url: '/api/v1/admin/quotations/q1/draft', method: 'PUT', body: { revision: 3, document } })
  expect(calls[1]!.key).toBeNull()
})

test('PDF errors keep their reference and the API names map to the screens’ codes', async () => {
  serve(500, { error: 'pdf_failed', errors: { reference: 'ref-1' } })
  await expect(salesApi.issueQuotation('q1')).rejects.toEqual(new ApiError('build_failed', 'ref-1'))
  serve(503, { error: 'pdf_unavailable', errors: { reference: 'ref-2' } })
  await expect(salesApi.issueQuotation('q1')).rejects.toEqual(new ApiError('build_failed', 'ref-2'))
  serve(429, 'Too Many Requests! Wait for 1s')
  await expect(salesApi.issueQuotation('q1')).rejects.toEqual(new ApiError('too_many_attempts'))
  serve(409, { error: 'over_total' })
  await expect(salesApi.saveQuotation({ pid: 'q1', revision: 1, document: {} as never })).rejects.toEqual(new ApiError('over_schedule'))
  serve(409, { error: 'no_sender' })
  await expect(salesApi.sendQuotation('q1', { to: '', copyTo: '', subject: '', message: '', attachPdf: true, validUntil: '' })).rejects.toEqual(
    new ApiError('no_sender'),
  )
})

test('an acceptance is sent as a form with the proof file and answers the project', async () => {
  const sent: { method?: string; url?: string; form?: FormData } = {}
  class FakeRequest {
    status = 200
    response: unknown = { projectPid: 'p1' }
    responseType = ''
    upload = { onprogress: null }
    onload: (() => void) | null = null
    onerror: (() => void) | null = null
    open(method: string, url: string) {
      Object.assign(sent, { method, url })
    }
    send(form: FormData) {
      sent.form = form
      this.onload?.()
    }
  }
  vi.stubGlobal('XMLHttpRequest', FakeRequest)
  const proof = new File(['%PDF-1.4'], 'po.pdf', { type: 'application/pdf' })
  const project = await salesApi.recordAcceptance('q1', { version: 2, date: '2026-12-19', how: 'purchase_order', reference: 'PO-7', proof, note: '', projectName: 'ERP' })
  expect(project).toBe('p1')
  expect(sent).toMatchObject({ method: 'POST', url: '/api/v1/admin/quotations/q1/acceptance' })
  expect(sent.form!.get('version')).toBe('2')
  expect(sent.form!.get('method')).toBe('purchase_order')
  expect((sent.form!.get('file') as File).name).toBe('po.pdf')
})

test('sending carries an idempotency key and the API field names', async () => {
  const calls: { url: string; init?: RequestInit }[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, init })
    return new Response('{}', { status: 200 })
  })
  await salesApi.sendQuotation('q1', { to: 'a@example.org', copyTo: 'b@example.org', subject: 'S', message: '<p>Hi</p>', attachPdf: false, validUntil: '2027-01-05' })
  expect(calls[0]!.url).toBe('/api/v1/admin/quotations/q1/send')
  expect((calls[0]!.init!.headers as Record<string, string>)['Idempotency-Key']).toMatch(/^[0-9a-f-]{36}$/)
  expect(JSON.parse(calls[0]!.init!.body as string)).toEqual({
    to: 'a@example.org',
    cc: 'b@example.org',
    subject: 'S',
    message: '<p>Hi</p>',
    attach: false,
    linkExpiresOn: '2027-01-05',
  })
  await salesApi.revokeViewLink('q1')
  expect(calls[1]).toMatchObject({ url: '/api/v1/admin/quotations/q1/link', init: { method: 'DELETE' } })
})

test('sending again with the same key reuses it', async () => {
  const keys: string[] = []
  vi.stubGlobal('fetch', async (_url: string, init?: RequestInit) => {
    keys.push((init!.headers as Record<string, string>)['Idempotency-Key']!)
    return new Response('{}', { status: 200 })
  })
  const input = { to: 'a@example.org', copyTo: '', subject: 'S', message: '<p>Hi</p>', attachPdf: true, validUntil: '2027-01-05' }
  await salesApi.sendQuotation('q1', input, 'k-1')
  await salesApi.sendQuotation('q1', input, 'k-1')
  expect(keys).toEqual(['k-1', 'k-1'])
})
