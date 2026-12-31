import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { formatDay, formatMoney, isolate } from '../format'
import { m } from '../paraglide/messages'
import { gateways, offeredGateways } from '../projects/gateways'
import { projectsSource } from '../projects/source'
import { owedByCurrency, totals } from '../projects/totals'
import type { Instalment, Project } from '../projects/types'
import { brand, projects as sampleProjects, serve, shop } from './billing'

function open(path: string, role = 'owner', projects?: Project[]) {
  const served = serve(role, projects && { projects })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return { user, ...served }
}

/** The same projects with an online gateway on, so the pay screens can be checked. */
const payable = () => sampleProjects().map((project) => ({ ...project, gateways: ['cashfree', 'razorpay'] }))

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

test('totals count every part paid, before tax, per currency', () => {
  const projects = sampleProjects()
  expect(totals(projects[0])).toMatchObject({ total: 6_000_000, paid: 3_000_000, pending: 3_000_000, unscheduled: 1_000_000 })
  expect(owedByCurrency(projects).map(({ currency, pending }) => [currency, pending])).toEqual([
    ['INR', 3_000_000],
    ['USD', 120_000],
  ])
  const [first] = projects
  const cash = { ...first.instalments[2], covered: 500_000 }
  expect(totals({ ...first, instalments: [...first.instalments.slice(0, 2), cash] })).toMatchObject({ paid: 3_500_000, pending: 2_500_000 })
})

test('an instalment a waiting transfer reserved, even in part, is left out of what can be paid', () => {
  const [first] = sampleProjects()
  const development = first.instalments[2]
  const part = { instalmentPid: development.pid, title: 'Development', amount: 500_000, settles: false }
  const waiting = { ...first, transfers: [{ pid: 't1', amount: 500_000, reference: 'UTR 1', parts: [part] }] }
  const { dues, payable, pending } = totals(waiting)
  expect(dues).toMatchObject([{ pid: development.pid, waiting: 500_000, open: 0 }])
  // Only the part not scheduled yet is left to pay.
  expect(payable).toBe(1_000_000)
  expect(pending).toBe(3_000_000)
  const advance = { ...part, instalmentPid: null, amount: 200_000 }
  const both = [{ pid: 't2', amount: 700_000, reference: 'UTR 2', parts: [part, advance] }]
  expect(totals({ ...first, transfers: both }).payable).toBe(800_000)
})

test('a store order project and a monthly change are named in the reader language', async () => {
  const [first, ...rest] = sampleProjects()
  const change = { pid: 'c1', at: '2027-01-01T00:00:00Z', delta: 100_000, reason: 'Monthly SEO 2027-01', billPeriod: '2027-01' }
  const project = { ...first, name: 'Store order SO-00007', storeOrder: 'SO-00007', changes: [change] }
  open(`/o/o1/projects/${shop}`, 'owner', [project, ...rest])
  expect(await screen.findByRole('heading', { name: m.store_order_name({ number: 'SO-00007' }) })).toBeTruthy()
  expect(screen.getByText(m.bill_for({ month: 'January 2027' }))).toBeTruthy()
  expect(screen.queryByText('Monthly SEO 2027-01')).toBeNull()
})

test('a gateway is offered only when its registry entry can take the charge', () => {
  const entry = { name: 'PayPal', logo: '', currencies: ['USD'], domestic: false, international: true }
  const registry = { ...gateways, paypal: entry }
  const order = ['paypal', 'razorpay', 'unknown']
  expect(offeredGateways(order, { currency: 'USD', international: true }, registry)).toEqual(['paypal', 'razorpay'])
  expect(offeredGateways(order, { currency: 'INR', international: false }, registry)).toEqual(['razorpay'])
})

test('ongoing projects show first, completed ones apart', async () => {
  const { user } = open('/o/o1/projects')
  expect(await screen.findByRole('link', { name: /Shop website/ })).toBeTruthy()
  expect(screen.queryByText(m.sample_data())).toBeNull()
  expect(screen.queryByText('Landing page')).toBeNull()
  await user.click(screen.getByRole('tab', { name: new RegExp(m.project_status_completed()) }))
  expect(screen.getByRole('link', { name: /Landing page/ })).toBeTruthy()
})

test('the list shows loading, a retryable failure and an empty state', async () => {
  const projects = vi.spyOn(projectsSource, 'projects').mockRejectedValueOnce(new Error()).mockResolvedValue([])
  const { user } = open('/o/o1/projects')
  await user.click(await screen.findByRole('button', { name: m.retry() }))
  expect(await screen.findByText(m.projects_none())).toBeTruthy()

  cleanup()
  projects.mockReturnValue(new Promise(() => {}))
  open('/o/o1/projects')
  expect(await screen.findByRole('status', { name: m.loading() })).toBeTruthy()
})

test('paying shows tax, offers both gateways and never claims success', async () => {
  const { user } = open(`/o/o1/projects/${shop}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const dialog = within(await screen.findByRole('dialog'))
  // With both on, Cashfree is listed first and chosen.
  expect(dialog.getByRole('radio', { name: new RegExp('Cashfree') }).getAttribute('aria-checked')).toBe('true')
  expect(dialog.getByText(m.pay_gateway_opens({ gateway: 'Cashfree' }))).toBeTruthy()
  expect(dialog.getByText(m.pay_project_gateway_note())).toBeTruthy()
  await user.click(dialog.getByRole('radio', { name: new RegExp('Razorpay') }))
  expect(dialog.getByText(m.pay_gateway_opens({ gateway: 'Razorpay' }))).toBeTruthy()

  await user.click(dialog.getByRole('radio', { name: m.pay_part() }))
  await user.type(dialog.getByLabelText(m.pay_part_label({ currency: 'INR' })), '5000.50')
  expect(dialog.getByText(m.pay_remaining({ amount: formatMoney(1_499_950, 'INR') }))).toBeTruthy()
  const pay = dialog.getByRole('button', {
    name: m.pay_with_gateway({ amount: formatMoney(590_059, 'INR'), gateway: 'Razorpay' }),
  })
  expect((pay as HTMLButtonElement).disabled).toBe(false)

  await user.keyboard('{Escape}')
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
})

test('a completed project offers no online payment', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: false })
  const closed = payable().map((project) => (project.pid === shop ? { ...project, status: 'completed' as const } : project))
  open(`/o/o1/projects/${shop}`, 'owner', closed)
  expect(await screen.findByText('Development')).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.pay_named({ name: 'Development' }) })).toBeNull()
  expect(screen.queryByRole('button', { name: m.pay_balance() })).toBeNull()
})

test('a charge in another currency shows what was charged and credited', async () => {
  open(`/o/o1/projects/${brand}`)
  const charged = m.payment_charged({ charged: formatMoney(130_272, 'EUR'), credited: formatMoney(120_000, 'USD') })
  expect(await screen.findByText((text) => text.startsWith(charged))).toBeTruthy()
})

test('a converted rate carries the provider credit, and only where a rate is shown', async () => {
  open(`/o/o1/projects/${brand}`)
  const credit = await screen.findByRole('link', { name: m.payment_rate_credit() })
  expect(credit.getAttribute('href')).toBe('https://www.exchangerate-api.com')
  expect(credit.getAttribute('rel')).toBe('noopener')
  cleanup()
  open(`/o/o1/projects/${shop}`)
  expect(await screen.findByText('Development')).toBeTruthy()
  expect(screen.queryByRole('link', { name: m.payment_rate_credit() })).toBeNull()
})

test('overdue is what the server says, whatever the browser date', async () => {
  const withDevelopment = (change: Partial<Instalment>) => {
    const [first, ...rest] = sampleProjects()
    const instalments = first.instalments.map((item) => (item.title === 'Development' ? { ...item, ...change } : item))
    return [{ ...first, instalments }, ...rest]
  }
  open(`/o/o1/projects/${shop}`, 'owner', withDevelopment({ dueOn: '2020-01-01', overdue: false }))
  expect(await screen.findByText(m.payment_due_on({ date: formatDay('2020-01-01') }))).toBeTruthy()
  cleanup()
  open(`/o/o1/projects/${shop}`, 'owner', withDevelopment({ dueOn: '2999-01-01', overdue: true }))
  expect(await screen.findByText(m.payment_overdue_since({ date: formatDay('2999-01-01') }))).toBeTruthy()
})

test('paying the balance shows the split before anything is charged', async () => {
  const { user } = open(`/o/o1/projects/${shop}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  const dialog = within(await screen.findByRole('dialog'))
  const amount = dialog.getByLabelText(m.pay_balance_amount({ currency: 'INR' })) as HTMLInputElement
  expect(amount.value).toBe('20,000')
  const slider = dialog.getByLabelText(m.pay_slider_label())

  slider.focus()
  await user.keyboard('{End}')
  expect(amount.value).toBe('30,000')
  const split = () => dialog.getByRole('list', { name: m.pay_split_title() }).textContent
  expect(split()).toBe(
    `${m.pay_split_full({ title: isolate('Development') })}${formatMoney(2_000_000, 'INR')}${m.pay_split_balance()}${formatMoney(1_180_000, 'INR')}`,
  )
  expect(dialog.getByRole('button', { name: m.pay_with_gateway({ amount: formatMoney(3_540_000, 'INR'), gateway: 'Cashfree' }) })).toBeTruthy()

  await user.clear(amount)
  await user.type(amount, '500')
  expect(split()).toBe(`${m.pay_split_part({ title: isolate('Development') })}${formatMoney(50_000, 'INR')}`)
  await user.keyboard('{Escape}')
})

test('with no gateway or bank transfer offered, nothing offers to pay', async () => {
  open(`/o/o1/projects/${shop}`)
  expect(await screen.findByText('Development')).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.pay_named({ name: 'Development' }) })).toBeNull()
  expect(screen.queryByRole('button', { name: m.pay_balance() })).toBeNull()
})

test('an instalment shows what was paid in cash, a missing date and a pause on auto-pay', async () => {
  const [first, ...rest] = sampleProjects()
  const [down, design, development] = first.instalments
  const changed = [down, design, { ...development, covered: 500_000, held: true, dueOn: undefined }]
  open(`/o/o1/projects/${shop}`, 'owner', [{ ...first, instalments: changed }, ...rest])
  expect(await screen.findByText(m.payment_paid_so_far({ amount: formatMoney(500_000, 'INR') }))).toBeTruthy()
  expect(screen.getByText(m.project_no_date())).toBeTruthy()
  expect(screen.getByText(m.payment_held())).toBeTruthy()
  expect(screen.getByText('Two more pages')).toBeTruthy()
})

test('an unknown project is not found', async () => {
  open('/o/o1/projects/missing')
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
})

test('the bell counts unread notifications and opening one marks it read', async () => {
  const { user, calls } = open('/o/o1')
  await user.click(await screen.findByRole('button', { name: m.notifications_unread({ count: '2' }) }))
  await user.click(await screen.findByRole('menuitem', { name: /changed from/ }))
  expect(window.location.pathname).toBe(`/o/o1/projects/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.notifications_unread({ count: '1' }) }))
  await user.click(await screen.findByRole('menuitem', { name: m.notifications_mark_read() }))
  expect(await screen.findByRole('button', { name: m.notifications(), hidden: true })).toBeTruthy()
  const reads = calls.filter((call) => call.path === '/organizations/o1/notifications/read')
  expect(reads.map((call) => call.body)).toEqual([
    { pids: ['9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c01'] },
    { pids: ['9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c02'] },
  ])
})

test('a reversed payment is explained in the bell', async () => {
  const reversed = {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c09',
    at: '2026-12-12T09:00:00Z',
    read: false,
    projectPid: shop,
    projectName: 'Shop website',
    currency: 'INR',
    kind: 'paymentReversed' as const,
    amount: 1_180_000,
  }
  serve('owner', { notifications: [reversed] })
  window.history.pushState(null, '', '/o/o1')
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.notifications_unread({ count: '1' }) }))
  const text = m.notification_payment_reversed({ project: isolate('Shop website'), amount: formatMoney(1_180_000, 'INR') })
  expect(await screen.findByText(text)).toBeTruthy()
})

test('a notice about a store order opens the order, as its project goes once it is closed', async () => {
  const reversed = {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c11',
    at: '2026-12-21T09:00:00Z',
    read: true,
    projectPid: shop,
    projectName: 'Store order SO-00001',
    storeOrder: 'SO-00001',
    storeOrderPid: 'b1',
    currency: 'INR',
    kind: 'paymentReversed' as const,
    amount: 1_180_000,
  }
  serve('owner', { notifications: [reversed] })
  window.history.pushState(null, '', '/o/o1')
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.notifications() }))
  await user.click(await screen.findByText(/SO-00001/))
  expect(window.location.pathname).toBe('/o/o1/store/orders/b1')
})

test('a new project is announced in the bell', async () => {
  const created = {
    pid: '9a2c4e6f-1b3d-4f5a-8c7e-0d2f4a6b8c10',
    at: '2026-12-21T09:00:00Z',
    read: false,
    projectPid: shop,
    projectName: 'Shop website',
    currency: 'INR',
    kind: 'projectCreated' as const,
    amount: 6_000_000,
  }
  serve('owner', { notifications: [created] })
  window.history.pushState(null, '', '/o/o1')
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.notifications_unread({ count: '1' }) }))
  const text = m.notification_project_created({ project: isolate('Shop website'), amount: formatMoney(6_000_000, 'INR') })
  expect(await screen.findByText(text)).toBeTruthy()
})

test('a member sees no projects or money anywhere', async () => {
  const projects = vi.spyOn(projectsSource, 'projects')
  const notifications = vi.spyOn(projectsSource, 'notifications')
  const { user } = open('/o/o1', 'member')

  expect(await screen.findByText('Booking')).toBeTruthy()
  expect(screen.queryByText(m.menu_projects())).toBeNull()

  await user.click(screen.getByRole('button', { name: m.notifications() }))
  expect(await screen.findByText(m.notifications_none())).toBeTruthy()
  await user.keyboard('{Escape}')

  await user.click(screen.getByRole('button', { name: m.organization_switch({ name: 'Asha Studio' }) }))
  expect(await screen.findByRole('menuitem', { name: m.organization_settings() })).toBeTruthy()
  expect(screen.queryByRole('menuitem', { name: m.menu_projects() })).toBeNull()
  await user.keyboard('{Escape}')

  await user.keyboard('{Control>}k{/Control}')
  expect(await screen.findByRole('option', { name: m.menu_home() })).toBeTruthy()
  expect(screen.queryByRole('option', { name: m.menu_projects() })).toBeNull()
  expect(screen.queryByRole('option', { name: /Shop website/ })).toBeNull()

  expect(projects).not.toHaveBeenCalled()
  expect(notifications).not.toHaveBeenCalled()
})

test.each(['/o/o1/projects', `/o/o1/projects/${shop}`])('a member gets not found at %s', async (path) => {
  open(path, 'member')
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
  expect(screen.queryByText('Shop website')).toBeNull()
})

test('an admin sees projects', async () => {
  open('/o/o1/projects', 'admin')
  expect(await screen.findByRole('link', { name: /Shop website/ })).toBeTruthy()
})

async function chooseTransfer() {
  const { user } = open(`/o/o1/projects/${brand}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await user.click(await screen.findByRole('radio', { name: m.method_bank_transfer() }))
  return user
}

test('bank transfer lists only the filled account fields, each copyable', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, holder: 'Sample Holder', accountNumber: '000000000000', ifsc: ' ' })
  const user = await chooseTransfer()
  const copy = vi.spyOn(navigator.clipboard, 'writeText')

  await user.click(await screen.findByRole('button', { name: m.bank_copy({ field: m.bank_account_number() }) }))
  expect(copy).toHaveBeenCalledWith('000000000000')
  expect(screen.getByRole('button', { name: m.bank_copy({ field: m.bank_holder() }) })).toBeTruthy()
  expect(screen.queryByText(m.bank_ifsc())).toBeNull()
  expect(screen.queryByText(m.bank_upi())).toBeNull()
})

test('bank transfer is not offered while the account loads or after it failed to load', async () => {
  let answer: (account: { on: boolean; accountNumber?: string }) => void = () => {}
  vi.spyOn(projectsSource, 'bankAccount')
    .mockRejectedValueOnce(new Error())
    .mockImplementation(() => new Promise((resolve) => (answer = resolve)))
  const { user } = open(`/o/o1/projects/${brand}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  expect(await screen.findByRole('radio', { name: /Razorpay/ })).toBeTruthy()
  expect(screen.queryByRole('radio', { name: m.method_bank_transfer() })).toBeNull()
  answer({ on: true, accountNumber: '000000000000' })
  expect(await screen.findByRole('radio', { name: m.method_bank_transfer() })).toBeTruthy()
})

test('an account with nothing filled in says so', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true })
  await chooseTransfer()
  expect(await screen.findByText(m.bank_none())).toBeTruthy()
})

test('bank transfer only shows where to pay, with no reference to send', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, holder: 'Sample Holder', accountNumber: '000000000000' })
  await chooseTransfer()
  const dialog = within(screen.getByRole('dialog'))
  expect(await dialog.findByText(m.pay_transfer_reaches_us())).toBeTruthy()
  expect(dialog.queryByLabelText(m.pay_reference())).toBeNull()
  expect(dialog.queryByRole('button', { name: m.pay_submit_approval() })).toBeNull()
  expect(dialog.queryByText(m.pay_reference_sample())).toBeNull()
  expect(dialog.getAllByRole('button', { name: m.close() }).length).toBeGreaterThan(0)
})

test('a transfer is reported with its reference and file once staff take reports', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, transfers: true, accountNumber: '000000000000' })
  const { user, calls } = open(`/o/o1/projects/${brand}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await user.click(await screen.findByRole('radio', { name: m.method_bank_transfer() }))
  const dialog = within(screen.getByRole('dialog'))
  expect(dialog.getByText(m.pay_transfer_note())).toBeTruthy()
  await user.type(dialog.getByLabelText(m.pay_reference()), 'UTR 1234')
  const proof = new File(['%PDF-1.4'], 'proof.pdf', { type: 'application/pdf' })
  await user.upload(dialog.getByLabelText(m.pay_transfer_file()), proof)
  await user.click(dialog.getByRole('button', { name: m.pay_submit_approval() }))

  expect(await screen.findByText(m.pay_transfer_sent())).toBeTruthy()
  const sent = calls.find((call) => call.path === `/organizations/o1/projects/${brand}/transfers`)!
  expect(sent.method).toBe('POST')
  expect(sent.body).toMatchObject({ reference: 'UTR 1234' })
  expect((sent.body as Record<string, unknown>).file).toBeInstanceOf(File)
  expect(Number((sent.body as Record<string, string>).amount)).toBeGreaterThan(0)
  expect(sent.headers?.['Idempotency-Key']).toMatch(/^[0-9a-f-]{36}$/)
})

test('a transfer that already waits is explained', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, transfers: true, accountNumber: '000000000000' })
  const served = serve('owner', {
    projects: payable(),
    answers: { [`POST /organizations/o1/projects/${brand}/transfers`]: { status: 409, body: { error: 'transfer_pending' } } },
  })
  window.history.pushState(null, '', `/o/o1/projects/${brand}`)
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await user.click(await screen.findByRole('radio', { name: m.method_bank_transfer() }))
  const dialog = within(screen.getByRole('dialog'))
  await user.type(dialog.getByLabelText(m.pay_reference()), 'UTR 1234')
  await user.click(dialog.getByRole('button', { name: m.pay_submit_approval() }))
  expect(await dialog.findByText(m.pay_transfer_pending())).toBeTruthy()
  expect(served.calls.filter((call) => call.path.endsWith('/transfers'))).toHaveLength(1)
})

test('a transfer refused for missing bank details says it is unavailable', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, transfers: true, accountNumber: '000000000000' })
  serve('owner', {
    projects: payable(),
    answers: { [`POST /organizations/o1/projects/${brand}/transfers`]: { status: 409, body: { error: 'bank_transfer_unavailable' } } },
  })
  window.history.pushState(null, '', `/o/o1/projects/${brand}`)
  const user = userEvent.setup()
  render(<App />)
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await user.click(await screen.findByRole('radio', { name: m.method_bank_transfer() }))
  const dialog = within(screen.getByRole('dialog'))
  await user.type(dialog.getByLabelText(m.pay_reference()), 'UTR 1234')
  await user.click(dialog.getByRole('button', { name: m.pay_submit_approval() }))
  expect(await dialog.findByText(m.pay_transfer_unavailable())).toBeTruthy()
})

test('bank transfer is not offered while the server hides the account', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: false })
  serve('owner', { projects: payable() })
  window.history.pushState(null, '', `/o/o1/projects/${brand}`)
  render(<App />)
  await screen.findByRole('button', { name: m.pay_balance() })
  expect(screen.queryByRole('radio', { name: m.method_bank_transfer() })).toBeNull()
})

test('the account is read from the server for the organization', async () => {
  const { calls } = serve('owner')
  await projectsSource.bankAccount('o1')
  expect(calls.map((call) => call.path)).toContain('/organizations/o1/bank-account')
})

test('bank transfer is hidden when staff switch it off', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: false, holder: 'Sample Holder' })
  const { user } = open(`/o/o1/projects/${brand}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await waitFor(() => expect(screen.queryByRole('radio', { name: m.method_bank_transfer() })).toBeNull())
  expect(screen.getByRole('radio', { name: /Razorpay/ })).toBeTruthy()
})

test('instructions are sanitised, links are safe and copy gives plain text', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({
    on: true,
    instructions:
      '<p onclick="x()">Pay <strong>today</strong>.</p><img src=x onerror="x()"><script>x()</script><ul><li><a href="https://example.com/a">Help</a></li><li><a href="javascript:x()">Bad</a></li></ul>',
  })
  const user = await chooseTransfer()
  const copy = vi.spyOn(navigator.clipboard, 'writeText')

  const link = await screen.findByRole('link', { name: 'Help' })
  expect(link.getAttribute('rel')).toBe('noopener noreferrer')
  const list = link.closest('dl')!
  expect(list.querySelector('img, script, [onclick]')).toBeNull()
  expect(within(list).getByText('Bad').getAttribute('href')).toBeNull()

  await user.click(screen.getByRole('button', { name: m.bank_copy({ field: m.bank_instructions() }) }))
  expect(copy).toHaveBeenCalledWith('Pay today.\nHelp\nBad')
})

test('an amount of the balance typed with a decimal comma keeps its value', async () => {
  const { user } = open(`/o/o1/projects/${shop}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  const dialog = within(await screen.findByRole('dialog'))
  const amount = dialog.getByLabelText(m.pay_balance_amount({ currency: 'INR' })) as HTMLInputElement
  await user.clear(amount)
  expect(amount.getAttribute('aria-invalid')).toBe('true')
  await user.type(amount, '12,50')
  expect(amount.value).toBe('12,50')
  expect(dialog.getByRole('list', { name: m.pay_split_title() }).textContent).toContain(formatMoney(1_250, 'INR'))
  await user.clear(amount)
  await user.type(amount, '1,250')
  expect(dialog.getByRole('list', { name: m.pay_split_title() }).textContent).toContain(formatMoney(125_000, 'INR'))
})

test('the transfer file is chosen with a translated button and can be removed', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: true, transfers: true, accountNumber: '000000000000' })
  const { user } = open(`/o/o1/projects/${brand}`, 'owner', payable())
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await user.click(await screen.findByRole('radio', { name: m.method_bank_transfer() }))
  const dialog = within(screen.getByRole('dialog'))
  const input = dialog.getByLabelText(m.pay_transfer_file()) as HTMLInputElement
  const opened = vi.spyOn(input, 'click').mockImplementation(() => {})
  await user.click(dialog.getByRole('button', { name: m.pay_transfer_file_choose() }))
  expect(opened).toHaveBeenCalledOnce()
  opened.mockRestore()
  await user.upload(input, new File(['%PDF-1.4'], 'proof.pdf', { type: 'application/pdf' }))
  expect(await dialog.findByText('proof.pdf')).toBeTruthy()
  await user.click(dialog.getByRole('button', { name: m.pay_transfer_file_remove() }))
  expect(dialog.queryByText('proof.pdf')).toBeNull()
})
