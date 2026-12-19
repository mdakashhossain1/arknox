import { afterEach, expect, test, vi } from 'vitest'
import { ApiError } from '../data'
import { salesApi } from '../data/salesApi'

type Call = { url: string; method: string; body?: unknown }

function serve(status: number, body: unknown) {
  const calls: Call[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, method: init?.method ?? 'GET', body: init?.body && JSON.parse(init.body as string) })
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
