import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import type { BankTransfer, Company } from '../data'
import { Bank } from '../pages/settings/company/Signature'
import { joinParts } from '../format'
import { m } from '../paraglide/messages'
import { getLocale, overwriteGetLocale } from '../paraglide/runtime'

type Call = { method: string; path: string; body?: unknown }

const saved: BankTransfer = {
  on: true,
  holder: 'Arknox Technology',
  bankName: 'HDFC Bank',
  accountNumber: '50100012344321',
  ifsc: 'HDFC0001234',
  upiId: '',
  swift: '',
  instructions: 'Please quote the quotation number.',
}

const emptyBank: BankTransfer = { on: false, holder: '', bankName: '', accountNumber: '', ifsc: '', upiId: '', swift: '', instructions: '' }

const summary = (bank: BankTransfer): Company['bank'] => ({
  bankName: bank.bankName,
  accountEnding: bank.accountNumber.slice(-4),
  code: bank.ifsc || bank.swift,
  show: true,
  clients: false,
})

function serve(bank: BankTransfer) {
  const calls: Call[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const call = { method: init?.method ?? 'GET', path: url.replace('/api/v1/admin', ''), body: init?.body && JSON.parse(init.body as string) }
    calls.push(call)
    if (call.path !== '/settings/bank-transfer') return new Response(JSON.stringify({ error: 'not_found' }), { status: 404 })
    return new Response(JSON.stringify(call.method === 'GET' ? bank : {}))
  })
  return (method: string) => calls.filter((call) => call.method === method && call.path === '/settings/bank-transfer')
}

beforeAll(() => {
  Element.prototype.scrollTo = () => {}
  Element.prototype.scrollIntoView = () => {}
  Element.prototype.getAnimations ??= () => []
  window.matchMedia = (query) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

async function enterCode(user: ReturnType<typeof userEvent.setup>, submitLabel: string) {
  const dialog = await screen.findByRole('dialog', { name: (name) => name !== m.company_bank() })
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
  await user.click(within(dialog).getByRole('button', { name: submitLabel }))
}

test('with no bank account the card offers to add one', () => {
  render(<Bank bank={summary(emptyBank)} reload={() => {}} />)
  expect(screen.getByText(m.company_no_bank())).toBeTruthy()
  expect(screen.getByRole('button', { name: m.company_bank_add() })).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.edit() })).toBeNull()
  expect(screen.queryByText(m.company_show_on_documents())).toBeNull()
})

test('a saved bank account shows its summary, an Edit button and never the full number', () => {
  render(<Bank bank={summary(saved)} reload={() => {}} />)
  expect(screen.getByText('HDFC Bank')).toBeTruthy()
  expect(screen.getByText('HDFC0001234')).toBeTruthy()
  expect(screen.getByText(m.company_account_ending({ digits: '\u20664321\u2069' }), { exact: false })).toBeTruthy()
  expect(screen.getByRole('button', { name: m.edit() })).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.company_bank_add() })).toBeNull()
  expect(screen.queryByText(saved.accountNumber, { exact: false })).toBeNull()
})

test('saving sends the trimmed fields, the loaded "on" and the code', async () => {
  const sent = serve(saved)
  const reload = vi.fn()
  const user = userEvent.setup()
  render(<Bank bank={summary(saved)} reload={reload} />)
  await user.click(screen.getByRole('button', { name: m.edit() }))
  const sheet = await screen.findByRole('dialog', { name: m.company_bank() })
  const holder = await within(sheet).findByLabelText(m.company_bank_holder(), { exact: false })
  expect((holder as HTMLInputElement).value).toBe(saved.holder)
  // `on` has no server side yet, so the sheet does not show it.
  expect(within(sheet).queryByRole('switch')).toBeNull()
  await user.clear(holder)
  await user.type(holder, '  Arknox Tech  ')
  await user.type(within(sheet).getByLabelText(m.company_bank_upi()), 'arknox@hdfc')
  await user.click(within(sheet).getByRole('button', { name: m.company_bank_save() }))
  await enterCode(user, m.save())
  await waitFor(() => expect(sent('PUT')).toHaveLength(1))
  expect(sent('PUT')[0]!.body).toEqual({ ...saved, holder: 'Arknox Tech', upiId: 'arknox@hdfc', on: true, code: '123456' })
  await waitFor(() => expect(reload).toHaveBeenCalled())
  await waitFor(() => expect(screen.queryByRole('dialog', { name: m.company_bank() })).toBeNull())
})

test('the account holder and number are required to save', async () => {
  const sent = serve(emptyBank)
  const user = userEvent.setup()
  render(<Bank bank={summary(emptyBank)} reload={() => {}} />)
  await user.click(screen.getByRole('button', { name: m.company_bank_add() }))
  const sheet = await screen.findByRole('dialog', { name: m.company_bank() })
  await within(sheet).findByLabelText(m.company_bank_holder(), { exact: false })
  // Nothing saved yet, so there is nothing to remove.
  expect(within(sheet).queryByRole('button', { name: m.company_bank_remove() })).toBeNull()
  await user.click(within(sheet).getByRole('button', { name: m.company_bank_save() }))
  expect(screen.queryByLabelText(m.your_code())).toBeNull()
  expect(sent('PUT')).toHaveLength(0)
})

test('removing sends every field empty, keeps "on" and needs the code', async () => {
  const sent = serve(saved)
  const user = userEvent.setup()
  render(<Bank bank={summary(saved)} reload={() => {}} />)
  await user.click(screen.getByRole('button', { name: m.edit() }))
  const sheet = await screen.findByRole('dialog', { name: m.company_bank() })
  await user.click(await within(sheet).findByRole('button', { name: m.company_bank_remove() }))
  expect(await screen.findByText(m.company_bank_remove_title())).toBeTruthy()
  await enterCode(user, m.remove())
  await waitFor(() => expect(sent('PUT')).toHaveLength(1))
  expect(sent('PUT')[0]!.body).toEqual({ ...emptyBank, on: true, code: '123456' })
})

test('the switch that shows the account to clients needs the code and says where clients see it', async () => {
  const calls: Call[] = []
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ method: init?.method ?? 'GET', path: url.replace('/api/v1/admin', ''), body: init?.body && JSON.parse(init.body as string) })
    return new Response(JSON.stringify({}))
  })
  const reload = vi.fn()
  const user = userEvent.setup()
  render(<Bank bank={summary(saved)} reload={reload} />)
  expect(screen.getByText(m.company_show_to_clients_hint())).toBeTruthy()
  const toClients = screen.getByRole('switch', { name: m.company_show_to_clients() })
  expect(toClients.getAttribute('aria-checked')).toBe('false')
  await user.click(toClients)
  await enterCode(user, m.save())
  await waitFor(() => expect(calls.filter((call) => call.method === 'PATCH')).toHaveLength(1))
  expect(calls.find((call) => call.method === 'PATCH')).toEqual({
    method: 'PATCH',
    path: '/settings/bank-transfer/clients',
    body: { show: true, code: '123456' },
  })
  await waitFor(() => expect(reload).toHaveBeenCalled())
})

test('with no bank account there is nothing to show to clients', () => {
  render(<Bank bank={summary(emptyBank)} reload={() => {}} />)
  expect(screen.queryByRole('switch', { name: m.company_show_to_clients() })).toBeNull()
})

test('the summary joins its parts with the language own separator, "، " in Arabic, with no "and"', () => {
  render(<Bank bank={summary(saved)} reload={() => {}} />)
  expect(screen.getByText('HDFC Bank').closest('p')?.textContent).toBe(
    `HDFC Bank, ${m.company_account_ending({ digits: '\u20664321\u2069' })}, HDFC0001234`,
  )
  cleanup()
  const before = getLocale
  overwriteGetLocale(() => 'ar')
  try {
    expect(joinParts(['HDFC Bank', 'B', 'HDFC0001234'])).toEqual(['HDFC Bank', '، ', 'B', '، ', 'HDFC0001234'])
    render(<Bank bank={summary(saved)} reload={() => {}} />)
    const text = screen.getByText('HDFC Bank').closest('p')?.textContent ?? ''
    expect(text).not.toContain('و')
    expect(text.endsWith('، HDFC0001234')).toBe(true)
    // Each Latin value keeps its own direction.
    expect(screen.getByText('HDFC0001234').closest('bdi')?.getAttribute('dir')).toBe('ltr')
  } finally {
    overwriteGetLocale(before)
  }
})
