import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import App from '../App'
import { available, forecast, nextBill, overdueBills, shortfall } from '../balance/forecast'
import { balanceSource } from '../balance/sample'
import { formatMoney } from '../format'
import { months } from '../hosting/months'
import { hostingSource } from '../hosting/sample'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/sample'

const path = '/o/o1/balance'

function open(at: string, role = 'owner') {
  vi.stubGlobal('fetch', async (url: string) => {
    const body = url.endsWith('/auth/current')
      ? { pid: 'u1', name: 'Asha', email: 'a@example.com', email_verified: true }
      : url.endsWith('/organizations')
        ? [{ pid: 'o1', name: 'Acme', role }]
        : []
    return new Response(JSON.stringify(body), { status: 200 })
  })
  window.history.pushState(null, '', at)
  const user = userEvent.setup()
  render(<App />)
  return user
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

const load = async () =>
  Promise.all([balanceSource.wallet('o1'), hostingSource.sites('o1'), projectsSource.projects('o1')])

test('the sample history agrees with the bills it paid', async () => {
  const [wallet, sites] = await load()
  const [shop, , , blog] = sites
  const amounts = (kind: string) => wallet.entries.filter((entry) => entry.kind === kind).map((entry) => entry.amount)
  expect(amounts('extra')).toEqual([months(blog).line(blog.payments[0].period)!.extra])
  expect(amounts('hosting')).toEqual([-shop.payments.find((payment) => payment.method === 'balance')!.charged.amount])
  let running = 0
  for (const entry of wallet.entries) {
    running += entry.amount
    expect(running).toBeGreaterThanOrEqual(0)
  }
  expect(available(wallet, 'INR')).toBe(running)
})

test('overdue bills come first, oldest first, and paid instalments are no longer owed', async () => {
  const [wallet, sites, projects] = await load()
  const release = projects[1].instalments[1]
  expect(release.paid?.method).toBe('balance')
  expect(wallet.entries.some((entry) => entry.amount === -release.paid!.charged.amount)).toBe(true)

  const bills = forecast(
    { ...wallet, autoPay: { hosting: true, projects: true } },
    sites,
    projects,
    '2026-12-13',
  )
  expect(bills.map((bill) => bill.on)).toEqual(bills.map((bill) => bill.on).toSorted())
  const [first] = bills
  expect(first.on < '2026-12-13').toBe(true)
  expect(first.covered).toBe(Math.min(first.need, available(wallet, 'INR')))
  expect(bills.some((bill) => bill.key === release.pid)).toBe(false)
  expect(nextBill(bills, '2026-12-13')!.on >= '2026-12-13').toBe(true)
  const broke = forecast({ ...wallet, entries: [], autoPay: { hosting: true, projects: true } }, sites, projects, '2026-12-13')
  expect(shortfall(broke, '2026-12-13')!.overdue).toBe(true)
})

test('the balance pays upcoming bills in date order and reports the first shortfall', async () => {
  const [wallet, sites, projects] = await load()
  const bills = forecast(wallet, sites, projects, '2026-12-13')
  expect(bills.reduce((total, bill) => total + bill.covered, 0)).toBeLessThanOrEqual(available(wallet, 'INR'))
  const short = shortfall(bills)!
  expect(bills.filter((bill) => bill.auto && bill.on < short.on).every((bill) => bill.covered === bill.need)).toBe(true)
  expect(nextBill(bills)!.on).toBe(bills[0].on)

  const off = forecast({ ...wallet, autoPay: { hosting: false, projects: false } }, sites, projects, '2026-12-13')
  expect(off.every((bill) => bill.covered === 0)).toBe(true)
  expect(shortfall(off)).toBeUndefined()
})

test('the screen shows the balance, warning, history and auto-pay switches', async () => {
  const user = open(path)
  const [wallet] = await load()
  const amount = formatMoney(available(wallet, 'INR'), 'INR')
  expect((await screen.findAllByText(amount)).length).toBeGreaterThan(0)
  expect(screen.getByRole('table')).toBeTruthy()
  expect(screen.getByText(/Booking app: Test release/)).toBeTruthy()
  expect(screen.getAllByRole('row')).toHaveLength(wallet.entries.length + 1)
  const projects = screen.getByRole('switch', { name: m.menu_projects() })
  expect(projects.getAttribute('aria-checked')).toBe('true')
  await user.click(projects)
  await vi.waitFor(async () => expect((await balanceSource.wallet('o1')).autoPay.projects).toBe(false))
  await user.click(await screen.findByRole('switch', { name: m.menu_projects(), checked: false }))
  await vi.waitFor(async () => expect((await balanceSource.wallet('o1')).autoPay.projects).toBe(true))
  expect(screen.queryByRole('alertdialog')).toBeNull()
})

test('adding money by bank transfer waits for approval and online payment stays off', async () => {
  const user = open(path)
  await user.click(await screen.findByRole('button', { name: m.balance_add() }))
  const dialog = within(await screen.findByRole('dialog'))
  const input = dialog.getByLabelText(m.balance_add_label({ currency: 'INR' }))
  await user.clear(input)
  await user.type(input, '2500')
  expect(dialog.queryByText(m.pay_breakdown_tax({ rate: '0%' }))).toBeNull()
  expect(
    dialog.getByRole('button', { name: m.pay_amount({ amount: formatMoney(250_000, 'INR') }) }).hasAttribute('disabled'),
  ).toBe(true)
  await user.click(dialog.getByRole('radio', { name: m.method_bank_transfer() }))
  await user.type(await dialog.findByLabelText(m.pay_reference()), 'REF-BAL-1')
  await user.click(dialog.getByRole('button', { name: m.pay_submit_approval() }))
  const waiting = m.balance_waiting({ amount: formatMoney(250_000, 'INR'), reference: 'REF-BAL-1' })
  expect(await screen.findByText(waiting)).toBeTruthy()
})

test('an empty balance explains itself', async () => {
  const wallet = await balanceSource.wallet('o1')
  vi.spyOn(balanceSource, 'wallet').mockResolvedValue({ ...wallet, entries: [], deposits: [] })
  open(path)
  expect(await screen.findByText(m.balance_empty())).toBeTruthy()
})

test('a failed load can be retried', async () => {
  vi.spyOn(balanceSource, 'wallet').mockRejectedValue(new Error('down'))
  open(path)
  expect(await screen.findByRole('button', { name: m.retry() })).toBeTruthy()
})

test('a member cannot see the balance', async () => {
  open(path, 'member')
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
  expect(screen.queryByText(m.balance_available())).toBeNull()
})

test('project auto-pay skips only projects on hold', async () => {
  const [wallet, sites, projects] = await load()
  const overdue = (status: 'completed' | 'onHold') => {
    const [first] = projects
    const instalment = { ...first.instalments[0], paid: undefined, dueOn: '2026-12-01' }
    return [{ ...first, status, transfers: [], instalments: [instalment] }]
  }
  const completed = overdueBills(wallet, 'projects', sites, overdue('completed'), '2026-12-13')
  expect(completed).toHaveLength(1)
  expect(completed[0].covered).toBe(Math.min(completed[0].need, available(wallet, 'INR')))
  expect(overdueBills(wallet, 'projects', sites, overdue('onHold'), '2026-12-13')).toHaveLength(0)

  const held = forecast(wallet, sites, projects, '2026-12-13').filter((bill) => bill.onHold)
  expect(held.length).toBeGreaterThan(0)
  expect(held.every((bill) => !bill.auto && bill.covered === 0)).toBe(true)
})

test('the dialog asks again when the amount changed before confirming', async () => {
  const set = vi.spyOn(balanceSource, 'setAutoPay').mockResolvedValue()
  const user = open(path)
  const [wallet] = await load()
  await user.click(await screen.findByRole('switch', { name: m.menu_hosting() }))
  const dialog = within(await screen.findByRole('alertdialog'))
  vi.spyOn(balanceSource, 'wallet').mockResolvedValue({ ...wallet, entries: [] })

  await user.click(dialog.getByRole('button', { name: m.balance_confirm_on() }))
  expect(await dialog.findByText(m.balance_confirm_changed())).toBeTruthy()
  expect(dialog.getByText(m.balance_confirm_now({ amount: formatMoney(0, 'INR') }))).toBeTruthy()
  expect(set).not.toHaveBeenCalled()

  await user.click(dialog.getByRole('button', { name: m.balance_confirm_on() }))
  await vi.waitFor(() => expect(set).toHaveBeenCalledOnce())
})

test('switching auto-pay on with overdue bills asks first, and cancel leaves it off', async () => {
  const user = open(path)
  const [wallet, sites, projects] = await load()
  const overdue = overdueBills(wallet, 'hosting', sites, projects)
  const now = overdue.reduce((total, bill) => total + bill.covered, 0)
  expect(now).toBeGreaterThan(0)

  await user.click(await screen.findByRole('switch', { name: m.menu_hosting() }))
  const dialog = within(await screen.findByRole('alertdialog'))
  expect(dialog.getByText(m.balance_confirm_now({ amount: formatMoney(now, 'INR') }))).toBeTruthy()
  await user.click(dialog.getByRole('button', { name: m.cancel() }))
  expect((await balanceSource.wallet('o1')).autoPay.hosting).toBe(false)
  expect((await balanceSource.wallet('o1')).entries).toHaveLength(wallet.entries.length)

  await user.click(screen.getByRole('switch', { name: m.menu_hosting() }))
  await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: m.balance_confirm_on() }))
  await vi.waitFor(async () => expect((await balanceSource.wallet('o1')).autoPay.hosting).toBe(true))

  const after = await balanceSource.wallet('o1')
  const added = after.entries.slice(wallet.entries.length)
  expect(added.map((entry) => -entry.amount)).toEqual(overdue.filter((bill) => bill.covered).map((bill) => bill.covered))
  expect(available(after, 'INR')).toBe(available(wallet, 'INR') - now)
  const paid = await hostingSource.sites('o1')
  const left = overdueBills(after, 'hosting', paid, projects).reduce((total, bill) => total + bill.need, 0)
  const before = overdue.reduce((total, bill) => total + bill.need, 0)
  expect(Math.abs(before - now - left)).toBeLessThanOrEqual(overdue.length)
})

test('a currency with no rate is skipped instead of failing', async () => {
  const [wallet, sites, projects] = await load()
  const rateless = { ...wallet, localPerUsd: undefined, autoPay: { hosting: true, projects: true } }
  const bills = forecast(rateless, sites, projects, '2026-12-13')
  const dollars = projects.filter((project) => project.currency === 'USD').flatMap((project) => project.instalments)
  expect(bills.some((bill) => bill.kind === 'hosting')).toBe(false)
  expect(bills.some((bill) => dollars.some((item) => item.pid === bill.target))).toBe(false)
  expect(bills.length).toBeGreaterThan(0)
})

test('money paid from the balance is not shown as waiting for approval', async () => {
  const [, , projects] = await load()
  const [first] = projects
  const instalment = { ...first.instalments[0], paid: undefined, dueOn: '2027-01-05', fromBalance: { amount: 500_000, charged: 590_000 } }
  vi.spyOn(projectsSource, 'projects').mockResolvedValue([{ ...first, transfers: [], instalments: [instalment] }])
  open(`/o/o1/projects/${first.pid}`)
  expect(await screen.findByText(m.balance_paid_from({ amount: formatMoney(500_000, 'INR') }))).toBeTruthy()
  expect(screen.queryByText(m.payment_waiting_part({ amount: formatMoney(500_000, 'INR') }))).toBeNull()
})
