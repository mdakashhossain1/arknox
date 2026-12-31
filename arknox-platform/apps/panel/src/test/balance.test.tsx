import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { available, forecast, nextBill, overdueBills, shortfall } from '../balance/forecast'
import { balanceSource } from '../balance/source'
import type { Wallet } from '../balance/types'
import { formatMoney, isolate } from '../format'
import { hostingSource } from '../hosting/sample'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import type { Project } from '../projects/types'
import { projects as sampleProjects, serve, shop, wallet as sampleWallet } from './billing'

const path = '/o/o1/balance'

function open(at: string, role = 'owner', data: { wallet?: Wallet; projects?: Project[]; answers?: Record<string, { status: number; body: unknown }> } = {}) {
  const served = serve(role, data)
  window.history.pushState(null, '', at)
  const user = userEvent.setup()
  render(<App />)
  return { user, ...served }
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

/** Development (due 2027-01-05) made overdue, so turning auto-pay on would pay it at once. */
function overdueShop(dueOn = '2026-12-01') {
  const [first, ...rest] = sampleProjects()
  // The server marks it overdue when it is due before its billing day (2026-12-13 here).
  const instalments = first.instalments.map((item) => (item.paid ? item : { ...item, dueOn, overdue: dueOn < '2026-12-13' }))
  return [{ ...first, instalments }, ...rest]
}

test('the available balance is the server figure for each currency', () => {
  const wallet = sampleWallet()
  expect(available(wallet, 'INR')).toBe(wallet.entries[0].after)
  expect(available(wallet, 'USD')).toBe(0)
})

test('bills come oldest first, each paid only from the balance in its own currency', async () => {
  const wallet = { ...sampleWallet(), autoPay: { hosting: true, projects: true } }
  const sites = await hostingSource.sites('o1')
  const projects = overdueShop()
  const bills = forecast(wallet, sites, projects, '2026-12-13')
  expect(bills.map((bill) => bill.on)).toEqual(bills.map((bill) => bill.on).toSorted())
  const dollars = bills.filter((bill) => bill.currency === 'USD')
  expect(dollars.length).toBeGreaterThan(0)
  expect(dollars.every((bill) => bill.covered === 0)).toBe(true)
  const rupees = bills.filter((bill) => bill.currency === 'INR')
  expect(rupees.reduce((total, bill) => total + bill.covered, 0)).toBeLessThanOrEqual(available(wallet, 'INR'))
  expect(rupees[0].covered).toBe(Math.min(rupees[0].need, available(wallet, 'INR')))
  expect(nextBill(bills, '2026-12-13')!.on >= '2026-12-13').toBe(true)

  const broke = forecast({ ...wallet, balances: [] }, sites, projects, '2026-12-13')
  expect(shortfall(broke, '2026-12-13')).toMatchObject({ currency: 'INR', overdue: true })
})

test('undated and held instalments are never collected', () => {
  const wallet = sampleWallet()
  const [first] = sampleProjects()
  const due = first.instalments[2]
  const undated = [{ ...first, instalments: [{ ...due, dueOn: undefined }] }]
  expect(forecast(wallet, [], undated, '2026-12-13')).toHaveLength(0)
  const held = [{ ...first, instalments: [{ ...due, held: true, dueOn: '2026-12-13' }] }]
  expect(overdueBills(wallet, 'projects', [], held, '2026-12-13')).toHaveLength(0)
})

test('auto-pay counts a bill due today as payable at once, as the server does', () => {
  const wallet = sampleWallet()
  expect(overdueBills(wallet, 'projects', [], overdueShop('2026-12-13'), '2026-12-13')).toHaveLength(1)
  expect(overdueBills(wallet, 'projects', [], overdueShop('2026-12-14'), '2026-12-13')).toHaveLength(0)
})

test('project auto-pay skips only projects on hold', () => {
  const wallet = sampleWallet()
  const overdue = (status: 'completed' | 'on_hold') => {
    const [first] = sampleProjects()
    const instalment = { ...first.instalments[0], paid: undefined, covered: 0, dueOn: '2026-12-01' }
    return [{ ...first, status, instalments: [instalment] }]
  }
  const completed = overdueBills(wallet, 'projects', [], overdue('completed'), '2026-12-13')
  expect(completed).toHaveLength(1)
  expect(completed[0].covered).toBe(Math.min(completed[0].need, available(wallet, 'INR')))
  expect(overdueBills(wallet, 'projects', [], overdue('on_hold'), '2026-12-13')).toHaveLength(0)
})

test('the screen shows the server balance, history and auto-pay switches, with no sample marker', async () => {
  const { user, state, calls } = open(path)
  expect((await screen.findAllByText(formatMoney(1_112_273, 'INR'))).length).toBeGreaterThan(0)
  expect(screen.queryByText(m.sample_data())).toBeNull()
  expect(screen.getByText(isolate('Booking app: Test release'))).toBeTruthy()
  expect(screen.getAllByRole('row')).toHaveLength(state.wallet.entries.length + 1)
  expect(screen.queryByText(m.balance_converted())).toBeNull()
  const projects = screen.getByRole('switch', { name: m.menu_projects() })
  expect(projects.getAttribute('aria-checked')).toBe('true')
  await user.click(projects)
  await vi.waitFor(() => expect(state.wallet.autoPay.projects).toBe(false))
  await user.click(await screen.findByRole('switch', { name: m.menu_projects(), checked: false }))
  await vi.waitFor(() => expect(state.wallet.autoPay.projects).toBe(true))
  expect(screen.queryByRole('alertdialog')).toBeNull()
  const puts = calls.filter((call) => call.method === 'PUT')
  expect(puts.map((call) => [call.path, call.body])).toEqual([
    ['/organizations/o1/balance/auto-pay', { hosting: false, projects: false }],
    ['/organizations/o1/balance/auto-pay', { hosting: false, projects: true }],
  ])
})

test('adding money stays hidden while no gateway or bank transfer is offered', async () => {
  open(path)
  expect(await screen.findByText(m.balance_history())).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.balance_add() })).toBeNull()
  expect(await screen.findByText(m.balance_add_unavailable())).toBeTruthy()
})

test('the bank account card stays folded until asked for, and only while staff show it', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, holder: 'Sample Co', accountNumber: '123400004321' })
  const { user } = open(path)
  const show = await screen.findByRole('button', { name: m.balance_bank_show() })
  expect(screen.getByRole('heading', { name: m.balance_bank_title() })).toBeTruthy()
  expect(show.getAttribute('aria-expanded')).toBe('false')
  expect(screen.queryByText('123400004321')).toBeNull()
  await user.click(show)
  expect(await screen.findByText('123400004321')).toBeTruthy()
  expect(screen.getByRole('button', { name: m.bank_copy({ field: m.bank_account_number() }) })).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.balance_bank_hide() }))
  expect(await screen.findByRole('button', { name: m.balance_bank_show() })).toBeTruthy()
})

test('no bank account card while the account is not shown to clients', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: false })
  open(path)
  expect(await screen.findByText(m.balance_history())).toBeTruthy()
  expect(screen.queryByRole('heading', { name: m.balance_bank_title() })).toBeNull()
})

test('adding money by bank transfer only shows where to pay', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, holder: 'Sample Co', accountNumber: '123400004321' })
  const { user } = open(path)
  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(await dialog.findByRole('radio', { name: m.method_bank_transfer() }))
  expect(await dialog.findByText(m.pay_transfer_reaches_us())).toBeTruthy()
  expect(dialog.getByText('123400004321')).toBeTruthy()
  expect(dialog.queryByLabelText(m.pay_reference())).toBeNull()
  expect(dialog.queryByRole('button', { name: m.pay_submit_approval() })).toBeNull()
})

test('money added by bank transfer is reported for approval when staff take reports', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, transfers: true, accountNumber: '123400004321' })
  const { user, calls } = open(path)
  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(await dialog.findByRole('radio', { name: m.method_bank_transfer() }))
  await user.clear(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })))
  await user.type(dialog.getByLabelText(m.balance_add_label({ currency: 'INR' })), '2500')
  await user.type(dialog.getByLabelText(m.pay_reference()), 'NEFT 77')
  await user.click(dialog.getByRole('button', { name: m.pay_submit_approval() }))
  expect(await screen.findByText(m.pay_transfer_sent())).toBeTruthy()
  const sent = calls.find((call) => call.path === '/organizations/o1/balance/transfers')!
  expect(sent.body).toMatchObject({ amount: '250000', reference: 'NEFT 77' })
  expect((sent.body as Record<string, string>).currency).toMatch(/^[A-Z]{3}$/)
})

test('a rejected bank transfer shows why', async () => {
  const wallet = sampleWallet()
  wallet.deposits = [
    {
      pid: '4b1c9e2a-6d3f-4a8b-9c7e-1f2a3b4c5d6e',
      amount: 500_000,
      currency: 'INR',
      reference: 'NEFT 9',
      status: 'rejected',
      at: '2026-12-10T09:00:00Z',
      reason: 'Not received',
    },
  ]
  serve('owner', { wallet })
  window.history.pushState(null, '', path)
  render(<App />)
  expect(await screen.findByText(/Not received/)).toBeTruthy()
})

test('a reversal in the history says what it undid', async () => {
  const wallet = sampleWallet()
  const reversal = {
    pid: '2f6d1b84-5a0c-4e7b-9c13-7d4a8e2b6f09',
    at: '2026-12-11T09:00:00Z',
    kind: 'reversal' as const,
    amount: -102_273,
    after: 1_010_000,
    currency: 'INR',
    subject: 'Booking app',
  }
  open(path, 'owner', { wallet: { ...wallet, balances: [{ currency: 'INR', amount: 1_010_000 }], entries: [reversal, ...wallet.entries] } })
  expect(await screen.findByText(m.balance_entry_reversal({ name: isolate('Booking app') }))).toBeTruthy()
})

test('an empty balance explains itself', async () => {
  open(path, 'owner', { wallet: { ...sampleWallet(), balances: [], entries: [] } })
  expect(await screen.findByText(m.balance_empty())).toBeTruthy()
})

test('a failed load can be retried', async () => {
  vi.spyOn(balanceSource, 'wallet').mockRejectedValue(new Error('down'))
  open(path)
  expect(await screen.findByRole('button', { name: m.retry() })).toBeTruthy()
})

test('a member cannot see the balance', async () => {
  const { calls } = open(path, 'member')
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
  expect(screen.queryByText(m.balance_available())).toBeNull()
  expect(calls.some((call) => call.path.endsWith('/balance'))).toBe(false)
})

test('switching auto-pay on with an overdue bill asks first, and only the server deducts', async () => {
  const { user, state, calls } = open(path, 'owner', { wallet: { ...sampleWallet(), autoPay: { hosting: false, projects: false } }, projects: overdueShop() })
  const need = 2_000_000 + 360_000
  const now = Math.min(need, 1_112_273)

  await user.click(await screen.findByRole('switch', { name: m.menu_projects() }))
  const dialog = within(await screen.findByRole('alertdialog'))
  expect(dialog.getByText(m.balance_confirm_now({ amount: formatMoney(now, 'INR') }))).toBeTruthy()
  expect(dialog.getByText(m.balance_confirm_left({ amount: formatMoney(need - now, 'INR') }))).toBeTruthy()
  await user.click(dialog.getByRole('button', { name: m.cancel() }))
  expect(state.wallet.autoPay.projects).toBe(false)
  expect(calls.some((call) => call.method === 'PUT')).toBe(false)

  await user.click(screen.getByRole('switch', { name: m.menu_projects() }))
  await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: m.balance_confirm_on() }))
  await vi.waitFor(() => expect(state.wallet.autoPay.projects).toBe(true))
  expect(calls.filter((call) => call.method !== 'GET').map((call) => call.path)).toEqual(['/organizations/o1/balance/auto-pay'])
})

test('what auto-pay would pay at once goes by the server billing day, not the browser date', async () => {
  const off = { ...sampleWallet(), autoPay: { hosting: false, projects: false } }
  // Due after the server's day: nothing is paid at once, so no question, whatever the browser date.
  const { user } = open(path, 'owner', { wallet: off, projects: overdueShop('2026-12-15') })
  await user.click(await screen.findByRole('switch', { name: m.menu_projects() }))
  await vi.waitFor(() => expect(screen.getByRole('switch', { name: m.menu_projects(), checked: true })).toBeTruthy())
  expect(screen.queryByRole('alertdialog')).toBeNull()
  cleanup()
  // The server's day is past the due date, even though the browser's is not.
  const later = open(path, 'owner', { wallet: { ...off, billingDay: '2999-01-02' }, projects: overdueShop('2999-01-01') })
  await later.user.click(await screen.findByRole('switch', { name: m.menu_projects() }))
  expect(await screen.findByRole('alertdialog')).toBeTruthy()
})

test('the dialog asks again when the amount changed before confirming', async () => {
  const set = vi.spyOn(balanceSource, 'setAutoPay').mockResolvedValue(sampleWallet())
  const { user, state } = open(path, 'owner', { wallet: { ...sampleWallet(), autoPay: { hosting: false, projects: false } }, projects: overdueShop() })
  await user.click(await screen.findByRole('switch', { name: m.menu_projects() }))
  const dialog = within(await screen.findByRole('alertdialog'))
  state.wallet = { ...state.wallet, balances: [{ currency: 'INR', amount: 100_000 }] }

  await user.click(dialog.getByRole('button', { name: m.balance_confirm_on() }))
  expect(await dialog.findByText(m.balance_confirm_changed())).toBeTruthy()
  expect(dialog.getByText(m.balance_confirm_now({ amount: formatMoney(100_000, 'INR') }))).toBeTruthy()
  expect(set).not.toHaveBeenCalled()

  await user.click(dialog.getByRole('button', { name: m.balance_confirm_on() }))
  await vi.waitFor(() => expect(set).toHaveBeenCalledOnce())
})

test('a second switch keeps what the first one just saved', async () => {
  const { user, state, calls } = open(path, 'owner', { wallet: { ...sampleWallet(), autoPay: { hosting: false, projects: false } } })
  // The balance is read again slowly after the first switch; its answer to the switch counts at once.
  const wallet = vi.spyOn(balanceSource, 'wallet')
  await screen.findByRole('switch', { name: m.menu_hosting() })
  wallet.mockReturnValue(new Promise(() => {}))
  await user.click(screen.getByRole('switch', { name: m.menu_hosting() }))
  await user.click(await screen.findByRole('switch', { name: m.menu_projects(), checked: false }))
  await vi.waitFor(() => expect(calls.filter((call) => call.method === 'PUT')).toHaveLength(2))
  expect(state.wallet.autoPay).toEqual({ hosting: true, projects: true })
})

test('the auto-pay question cannot be closed while the server is asked', async () => {
  let save = (_: Wallet) => {}
  vi.spyOn(balanceSource, 'setAutoPay').mockReturnValue(new Promise((resolve) => (save = resolve)))
  const off = { ...sampleWallet(), autoPay: { hosting: false, projects: false } }
  const { user } = open(path, 'owner', { wallet: off, projects: overdueShop() })
  await user.click(await screen.findByRole('switch', { name: m.menu_projects() }))
  const dialog = within(await screen.findByRole('alertdialog'))
  await user.click(dialog.getByRole('button', { name: m.balance_confirm_on() }))
  expect((dialog.getByRole('button', { name: m.cancel() }) as HTMLButtonElement).disabled).toBe(true)
  await user.keyboard('{Escape}')
  expect(screen.getByRole('alertdialog')).toBeTruthy()
  save({ ...off, autoPay: { hosting: false, projects: true } })
  await vi.waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull())
})

test('a monthly bill and a store order are named in the reader language in the history', async () => {
  const wallet = sampleWallet()
  const entries = [
    { ...wallet.entries[1], pid: 'e1', subject: 'Search work: Monthly SEO 2026-12', billPeriod: '2026-12' },
    { ...wallet.entries[1], pid: 'e2', subject: 'Store order SO-00001: SO-00001', storeOrder: 'SO-00001' },
  ]
  open(path, 'owner', { wallet: { ...wallet, entries } })
  expect(await screen.findByText(isolate('Search work: Monthly SEO December 2026'))).toBeTruthy()
  expect(screen.getByText(isolate(m.store_order_name({ number: 'SO-00001' })))).toBeTruthy()
})

test('money paid from the balance is not shown as waiting for approval', async () => {
  const [first] = sampleProjects()
  const instalment = { ...first.instalments[2], covered: 500_000, fromBalance: { amount: 500_000, charged: 590_000 } }
  open(`/o/o1/projects/${shop}`, 'owner', { projects: [{ ...first, instalments: [instalment] }] })
  expect(await screen.findByText(m.balance_paid_from({ amount: formatMoney(500_000, 'INR') }))).toBeTruthy()
  expect(screen.queryByText(m.payment_waiting_part({ amount: formatMoney(500_000, 'INR') }))).toBeNull()
  expect(screen.queryByText(m.payment_paid_so_far({ amount: formatMoney(500_000, 'INR') }))).toBeNull()
})

test('an empty balance never shows a number without a currency', async () => {
  const empty = { ...sampleWallet(), balances: [], entries: [] }
  open(path, 'owner', { wallet: empty })
  const label = await screen.findByText(m.balance_available())
  const list = label.closest('dl')!
  const amount = within(list).getAllByRole('definition')[0]
  expect(amount.textContent).not.toBe('0')
  expect([formatMoney(0, 'INR'), m.balance_none()]).toContain(amount.textContent)
})

test('the ledger follows the chosen range with opening, money in, money out and closing, while the balance stays live', async () => {
  const wallet: Wallet = {
    ...sampleWallet(),
    range: { from: null, to: '2026-12-13', preset: 'all_time' },
    summary: [{ currency: 'INR', opening: 0, moneyIn: 7_500_000, out: 6_490_000, closing: 1_010_000 }],
  }
  const answers = {
    'GET /organizations/o1/balance?range=last_year': {
      status: 200,
      body: { ...wallet, entries: [], summary: [], range: { from: '2025-01-01', to: '2025-12-31', preset: 'last_year' } },
    },
  }
  const { user, calls } = open(path, 'owner', { wallet, answers })
  expect(await screen.findByText(m.balance_closing())).toBeTruthy()
  expect(screen.getByText(formatMoney(6_490_000, 'INR'))).toBeTruthy()
  expect(calls.some((call) => call.path === '/organizations/o1/balance?range=all_time')).toBe(true)

  await user.click(await screen.findByRole('button', { name: /^Range:/ }))
  await user.click(await screen.findByRole('radio', { name: m.range_last_year() }))
  expect(await screen.findByText(m.balance_empty_range(), {}, { timeout: 3000 })).toBeTruthy()
  expect(calls.some((call) => call.path === '/organizations/o1/balance?range=last_year')).toBe(true)
})
