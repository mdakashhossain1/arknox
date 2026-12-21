import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import type { RateHold, Session, Staff, StaffRole } from '../data'
import { formatMoney } from '../format'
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

const held: RateHold = {
  pid: '9a1c2b3a-0000-4000-8000-0000000000f1',
  currency: 'INR',
  rateMicros: 120_000_000,
  previousRateMicros: 95_000_000,
  changeBp: 2632,
  storedRateMicros: 95_000_000,
  storedRatedAt: '2026-12-18T00:00:01Z',
  source: 'exchangerate-api',
  ratedAt: '2026-12-19T00:00:01Z',
  heldAt: '2026-12-19T00:30:00Z',
  status: 'pending',
}
const rejected: RateHold = {
  ...held,
  pid: '9a1c2b3a-0000-4000-8000-0000000000f2',
  currency: 'EUR',
  rateMicros: 1_150_000,
  previousRateMicros: 900_000,
  changeBp: 2778,
  status: 'rejected',
  decidedAt: '2026-12-17T08:00:00Z',
  reason: 'Provider error',
}

const overview = {
  due: [],
  transfers: [],
  history: [],
  bankTransfer: { on: false, instructions: '', holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '' },
}

type Call = { method: string; path: string; body?: unknown }
type Reply = { status?: number; body?: unknown }

function serve(role: StaffRole, routes: Record<string, Reply | ((call: Call) => Reply)>) {
  const calls: Call[] = []
  const session: Session = { step: 'ready', staff: person(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '').split('?')[0]
    const call = { method: init?.method ?? 'GET', path, body: init?.body && JSON.parse(init.body as string) }
    calls.push(call)
    const route =
      routes[`${call.method} ${path}`] ??
      (path === '/auth/session'
        ? { body: session }
        : path === '/billing'
          ? { body: overview }
          : path === '/bank-transfers/deposits'
            ? { body: [] }
            : { status: 404, body: { error: 'not_found' } })
    const reply = typeof route === 'function' ? route(call) : route
    return new Response(JSON.stringify(reply.body ?? {}), { status: reply.status ?? 200 })
  })
  return (method: string, path: string) => calls.filter((call) => call.method === method && call.path === path)
}

function open() {
  window.history.pushState(null, '', '/billing?tab=approvals')
  render(<App />)
  return userEvent.setup()
}

const holdCard = async () => (await screen.findByText(m.rate_holds_title(), {}, { timeout: 5000 })).closest('section') as HTMLElement

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

afterEach(() => {
  cleanup()
  sessionStorage.clear()
  vi.unstubAllGlobals()
})

test('an Owner sees a held rate above the transfers and confirms it with a code', async () => {
  let holds = [held, rejected]
  const sent = serve('owner', {
    'GET /exchange-rates/holds': () => ({ body: holds }),
    [`POST /exchange-rates/holds/${held.pid}/confirm`]: () => {
      holds = [{ ...held, status: 'confirmed', decidedAt: '2026-12-19T09:00:00Z' }, rejected]
      return { body: {} }
    },
  })
  const user = open()
  const section = await holdCard()
  expect(within(section).getByText(m.rate_per_usd({ rate: '95.000000' }))).toBeDefined()
  expect(within(section).getByText(m.rate_per_usd({ rate: '120.000000' }))).toBeDefined()
  expect(within(section).getByText('+26.32%')).toBeDefined()
  expect(within(section).getByText('ExchangeRate-API')).toBeDefined()
  expect(within(section).getByText('Provider error')).toBeDefined()
  expect(within(section).getByRole('link', { name: m.rate_credit() }).getAttribute('href')).toBe('https://www.exchangerate-api.com')
  // The rates come before the bank transfers.
  const transfers = screen.getByText(m.transfers_hint())
  expect(section.compareDocumentPosition(transfers) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()

  await user.click(within(section).getByRole('button', { name: m.rate_hold_confirm() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(m.rate_hold_example_was({ bill: formatMoney(10_000, 'USD'), amount: formatMoney(1_200_000, 'INR'), was: formatMoney(950_000, 'INR') }))).toBeDefined()
  const submit = within(dialog).getByRole('button', { name: m.rate_hold_confirm() })
  expect((submit as HTMLButtonElement).disabled).toBe(true)
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
  await user.click(submit)
  await waitFor(() => expect(sent('POST', `/exchange-rates/holds/${held.pid}/confirm`)).toHaveLength(1))
  expect(sent('POST', `/exchange-rates/holds/${held.pid}/confirm`)[0].body).toEqual({ code: '123456' })
  await waitFor(() => expect(screen.queryByText(m.rate_holds_title())).toBeNull())
  expect(screen.getAllByText(m.rate_hold_confirmed()).length).toBeGreaterThan(0)
})

test('rejecting needs a reason of three characters and a code', async () => {
  const sent = serve('owner', {
    'GET /exchange-rates/holds': { body: [held] },
    [`POST /exchange-rates/holds/${held.pid}/reject`]: { body: {} },
  })
  const user = open()
  const section = await holdCard()
  await user.click(within(section).getByRole('button', { name: m.rate_hold_reject() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(m.rate_hold_reject_hint({ rate: '95.000000' }))).toBeDefined()
  const submit = within(dialog).getByRole('button', { name: m.rate_hold_reject() }) as HTMLButtonElement
  await user.type(within(dialog).getByRole('textbox', { name: m.reason() }), 'no')
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
  expect(submit.disabled).toBe(true)
  await user.type(within(dialog).getByRole('textbox', { name: m.reason() }), 't right')
  expect(submit.disabled).toBe(false)
  await user.click(submit)
  await waitFor(() => expect(sent('POST', `/exchange-rates/holds/${held.pid}/reject`)).toHaveLength(1))
  expect(sent('POST', `/exchange-rates/holds/${held.pid}/reject`)[0].body).toEqual({ reason: 'not right', code: '123456' })
})

test('a decision someone else already made is explained and the list is read again', async () => {
  let holds = [held]
  const sent = serve('owner', {
    'GET /exchange-rates/holds': () => ({ body: holds }),
    [`POST /exchange-rates/holds/${held.pid}/confirm`]: () => {
      holds = [{ ...held, status: 'rejected', decidedAt: '2026-12-19T09:00:00Z', reason: 'Wrong answer' }]
      return { status: 409, body: { error: 'already_decided' } }
    },
  })
  const user = open()
  const section = await holdCard()
  await user.click(within(section).getByRole('button', { name: m.rate_hold_confirm() }))
  const dialog = await screen.findByRole('dialog')
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
  await user.click(within(dialog).getByRole('button', { name: m.rate_hold_confirm() }))
  expect(await within(dialog).findByText(m.error_already_decided())).toBeDefined()
  await waitFor(() => expect(sent('GET', '/exchange-rates/holds').length).toBeGreaterThan(1))
  expect(await screen.findByText('Wrong answer')).toBeDefined()
})

test('a rate that fell is measured from the day rate when that is what moved', async () => {
  const fell: RateHold = { ...held, rateMicros: 70_000_000, previousRateMicros: 90_000_000, changeBp: -2222, storedRateMicros: 80_000_000 }
  serve('owner', { 'GET /exchange-rates/holds': { body: [fell] } })
  open()
  const section = await holdCard()
  expect(within(section).getByText(m.rate_hold_change_from({ change: '-22.22%', rate: '90.000000' }))).toBeDefined()
})

test('the recently decided list shows five until asked for all', async () => {
  const decided = Array.from({ length: 7 }, (_, index) => ({ ...rejected, pid: `9a1c2b3a-0000-4000-8000-00000000010${index}`, reason: `Reason ${index}` }))
  serve('owner', { 'GET /exchange-rates/holds': { body: decided } })
  const user = open()
  expect(await screen.findByText(m.rate_holds_decided(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.queryByText(m.rate_holds_title())).toBeNull()
  expect(screen.getByText('Reason 4')).toBeDefined()
  expect(screen.queryByText('Reason 5')).toBeNull()
  await user.click(screen.getByRole('button', { name: m.rate_holds_show_all() }))
  expect(screen.getByText('Reason 6')).toBeDefined()
})

test('Finance sees held rates but cannot decide them', async () => {
  serve('finance', { 'GET /exchange-rates/holds': { body: [held] } })
  open()
  const section = await holdCard()
  expect(within(section).getByText(m.rate_holds_owner_only())).toBeDefined()
  expect(within(section).queryByRole('button', { name: m.rate_hold_confirm() })).toBeNull()
  expect(within(section).queryByRole('button', { name: m.rate_hold_reject() })).toBeNull()
})

test('a currency first rate has nothing to compare with', async () => {
  const first: RateHold = { ...held, previousRateMicros: undefined, changeBp: undefined, storedRateMicros: undefined, storedRatedAt: undefined }
  serve('owner', { 'GET /exchange-rates/holds': { body: [first] } })
  const user = open()
  const section = await holdCard()
  expect(within(section).getByText(m.rate_hold_first())).toBeDefined()
  expect(within(section).queryByText(m.rate_hold_change())).toBeNull()
  await user.click(within(section).getByRole('button', { name: m.rate_hold_reject() }))
  expect(await screen.findByText(m.rate_hold_reject_hint_none({ currency: 'INR' }))).toBeDefined()
})

test('a failed list of held rates does not hide the transfers', async () => {
  serve('owner', { 'GET /exchange-rates/holds': { status: 500, body: { error: 'network' } } })
  open()
  expect(await screen.findByText(m.transfers_hint(), {}, { timeout: 5000 })).toBeDefined()
  expect(screen.queryByText(m.rate_holds_title())).toBeNull()
})
