import { afterEach, describe, expect, it, vi } from 'vitest'
import { identitySource } from '../identity/source'

afterEach(() => vi.unstubAllGlobals())

describe('identitySource', () => {
  it('starts a check on the organization with the consent version, and reads its status', async () => {
    const calls: { url: string; method?: string; body?: string }[] = []
    vi.stubGlobal(
      'fetch',
      vi.fn(async (url: string, init?: RequestInit) => {
        calls.push({ url, method: init?.method, body: init?.body as string | undefined })
        const body = { pid: 'proof-pid', status: 'pending', documents: [] }
        return new Response(JSON.stringify(body), { status: 200, headers: { 'Content-Type': 'application/json' } })
      }),
    )

    const proof = await identitySource.start('org pid', '2027-01')
    await identitySource.status('org pid')

    expect(proof.status).toBe('pending')
    expect(calls[0].url).toContain('/organizations/org%20pid/kyc/start')
    expect(calls[0].method).toBe('POST')
    expect(JSON.parse(calls[0].body!)).toEqual({ consentVersion: '2027-01' })
    expect(calls[1].url).toMatch(/\/organizations\/org%20pid\/kyc$/)
  })
})
