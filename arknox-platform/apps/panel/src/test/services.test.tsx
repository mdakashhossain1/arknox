import { cleanup, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import type { Service } from '../services/source'
import { serve } from './billing'

const service: Service = {
  pid: '5e0c2b3a-0000-4000-8000-0000000000a1',
  name: 'Monthly SEO',
  currency: 'INR',
  monthlyAmount: 1_000_000,
  taxRateBp: 1800,
  billingDay: 5,
  nextBillOn: '2027-01-05',
  status: 'active',
  projectPid: '5e0c2b3a-0000-4000-8000-0000000000b1',
  owed: 1_180_000,
  openBills: 1,
  bills: [
    { pid: 'b2', period: '2026-12-01', billOn: '2026-12-05', dueOn: '2026-12-12', amount: 1_000_000, gross: 1_180_000, paid: 0, status: 'open', instalmentPid: 'i2' },
    { pid: 'b1', period: '2026-11-01', billOn: '2026-11-05', dueOn: '2026-11-12', amount: 1_000_000, gross: 1_180_000, paid: 1_000_000, status: 'paid', instalmentPid: 'i1' },
  ],
}

function open(role = 'owner', services: Service[] = [service]) {
  serve(role, { answers: { 'GET /organizations/o1/services': { status: 200, body: services } } })
  window.history.pushState(null, '', '/o/o1/services')
  render(<App />)
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('a service shows its monthly cost with tax and each bill, with Pay on the open one', async () => {
  open()
  const card = within((await screen.findByRole('heading', { name: 'Monthly SEO' })).closest('section')!)
  expect(card.getByText(m.service_owed({ amount: formatMoney(1_180_000, 'INR') }))).toBeTruthy()
  expect(card.getAllByText(formatMoney(1_180_000, 'INR')).length).toBe(2)
  const pay = card.getAllByRole('link', { name: m.service_pay() })
  expect(pay).toHaveLength(1)
  expect(pay[0]!.getAttribute('href')).toBe(`/o/o1/projects/${service.projectPid}`)
  expect(card.getByText(m.service_bill_paid())).toBeTruthy()
})

test('an organization without services is told when bills will appear', async () => {
  open('owner', [])
  expect(await screen.findByText(m.services_none())).toBeTruthy()
})

test('a member cannot open the services page', async () => {
  open('member')
  expect(await screen.findByText(m.not_found_title())).toBeTruthy()
})
