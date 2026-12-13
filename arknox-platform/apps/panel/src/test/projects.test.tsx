import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { gateways, offeredGateways } from '../projects/gateways'
import { projectsSource } from '../projects/sample'
import { owedByCurrency, totals } from '../projects/totals'

const shop = '7c0f4a52-3c1e-4a8e-9a43-1f6f0f0a9b11'

function open(path: string, role = 'owner') {
  vi.stubGlobal('fetch', async (url: string) => {
    const body = url.endsWith('/auth/current')
      ? { pid: 'u1', name: 'Asha Sharma', email: 'asha@example.com', email_verified: true }
      : url.endsWith('/organizations')
        ? [{ pid: 'o1', name: 'Asha Studio', role }]
        : []
    return new Response(JSON.stringify(body), { status: 200 })
  })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return user
}

beforeEach(() => localStorage.clear())
afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

test('totals are calculated from the records, per currency', async () => {
  const projects = await projectsSource.projects('o1')
  expect(totals(projects[0])).toMatchObject({ total: 6_000_000, paid: 3_000_000, pending: 3_000_000, unscheduled: 1_000_000 })
  expect(owedByCurrency(projects).map(({ currency, pending }) => [currency, pending])).toEqual([
    ['INR', 3_000_000],
    ['USD', 120_000],
  ])
})

test('a gateway is offered only when its registry entry can take the charge', () => {
  const entry = { name: 'PayPal', logo: '', currencies: ['USD'], domestic: false, international: true }
  const registry = { ...gateways, paypal: entry }
  const order = ['paypal', 'razorpay', 'unknown']
  expect(offeredGateways(order, { currency: 'USD', international: true }, registry)).toEqual(['paypal', 'razorpay'])
  expect(offeredGateways(order, { currency: 'INR', international: false }, registry)).toEqual(['razorpay'])
})

test('ongoing projects show first, completed ones apart', async () => {
  const user = open('/o/o1/projects')
  expect(await screen.findByRole('link', { name: /Shop website/ })).toBeTruthy()
  expect(screen.getByText(m.sample_data())).toBeTruthy()
  expect(screen.queryByText('Landing page')).toBeNull()
  await user.click(screen.getByRole('tab', { name: new RegExp(m.project_status_completed()) }))
  expect(screen.getByRole('link', { name: /Landing page/ })).toBeTruthy()
})

test('the list shows loading, a retryable failure and an empty state', async () => {
  const projects = vi.spyOn(projectsSource, 'projects').mockRejectedValueOnce(new Error()).mockResolvedValue([])
  const user = open('/o/o1/projects')
  await user.click(await screen.findByRole('button', { name: m.retry() }))
  expect(await screen.findByText(m.projects_none())).toBeTruthy()

  cleanup()
  projects.mockReturnValue(new Promise(() => {}))
  open('/o/o1/projects')
  expect(await screen.findByRole('status', { name: m.loading() })).toBeTruthy()
})

test('paying shows tax, offers both gateways and never claims success', async () => {
  const user = open(`/o/o1/projects/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const dialog = within(await screen.findByRole('dialog'))
  expect(dialog.getByRole('radio', { name: new RegExp('Razorpay') }).getAttribute('aria-checked')).toBe('true')
  expect(dialog.getByRole('radio', { name: 'Cashfree' })).toBeTruthy()
  expect(dialog.getByText(m.pay_coming())).toBeTruthy()

  await user.click(dialog.getByRole('radio', { name: m.pay_part() }))
  await user.type(dialog.getByLabelText(m.pay_part_label({ currency: 'INR' })), '5000.50')
  expect(dialog.getByText(m.pay_remaining({ amount: formatMoney(1_499_950, 'INR') }))).toBeTruthy()
  const pay = dialog.getByRole('button', { name: m.pay_amount({ amount: formatMoney(590_059, 'INR') }) })
  expect((pay as HTMLButtonElement).disabled).toBe(true)

  await user.keyboard('{Escape}')
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
})

test('a charge in another currency shows what was charged and credited', async () => {
  open('/o/o1/projects/e58c2b17-9f43-4c7a-a1d5-6d3b8e2f7c33')
  const charged = m.payment_charged({ charged: formatMoney(130_272, 'EUR'), credited: formatMoney(120_000, 'USD') })
  expect(await screen.findByText((text) => text.startsWith(charged))).toBeTruthy()
})

test('paying the balance shows the split before anything is charged', async () => {
  const user = open(`/o/o1/projects/${shop}`)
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
    `${m.pay_split_full({ title: 'Development' })}${formatMoney(2_000_000, 'INR')}${m.pay_split_balance()}${formatMoney(1_180_000, 'INR')}`,
  )
  expect(dialog.getByRole('button', { name: m.pay_amount({ amount: formatMoney(3_540_000, 'INR') }) })).toBeTruthy()

  await user.clear(amount)
  await user.type(amount, '500')
  expect(split()).toBe(`${m.pay_split_part({ title: 'Development' })}${formatMoney(50_000, 'INR')}`)
  await user.keyboard('{Escape}')
})

test('a bank transfer waits for approval and is not counted as paid', async () => {
  const user = open(`/o/o1/projects/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.pay_named({ name: 'Development' }) }))
  const dialog = within(await screen.findByRole('dialog'))
  await user.click(dialog.getByRole('radio', { name: m.method_bank_transfer() }))
  await user.type(dialog.getByLabelText(m.pay_reference()), 'UTR123{Enter}')

  const note = m.payment_transfer_submitted({ amount: formatMoney(2_000_000, 'INR'), reference: 'UTR123' })
  expect(await screen.findByText(note)).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.pay_named({ name: 'Development' }) })).toBeNull()
  await waitFor(() => expect(document.activeElement?.textContent).toBe(m.pay_reference_sample()))
  const [project] = await projectsSource.projects('o1')
  expect(totals(project).paid).toBe(3_000_000)
})

test('money waiting for approval leaves the balance that can be paid', async () => {
  const user = open(`/o/o1/projects/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  const dialog = within(await screen.findByRole('dialog'))
  expect(dialog.getByText(m.pay_due_amount({ amount: formatMoney(1_000_000, 'INR') }))).toBeTruthy()
  await user.click(dialog.getByRole('radio', { name: m.method_bank_transfer() }))
  await user.type(dialog.getByLabelText(m.pay_reference()), 'ADV1{Enter}')

  await waitFor(() => expect(screen.queryByRole('button', { name: m.pay_balance() })).toBeNull())
  const [project] = await projectsSource.projects('o1')
  expect(totals(project)).toMatchObject({ pending: 3_000_000, waiting: 3_000_000, payable: 0 })
  expect(project.transfers.at(-1)!.parts).toMatchObject([{ instalmentPid: null, amount: 1_000_000 }])
})

test('an unknown project is not found', async () => {
  open('/o/o1/projects/missing')
  expect(await screen.findByRole('heading', { name: m.not_found_title() })).toBeTruthy()
})

test('the bell counts unread notifications and opening one marks it read', async () => {
  const user = open('/o/o1')
  await user.click(await screen.findByRole('button', { name: m.notifications_unread({ count: '2' }) }))
  await user.click(await screen.findByRole('menuitem', { name: /changed from/ }))
  expect(window.location.pathname).toBe(`/o/o1/projects/${shop}`)
  await user.click(await screen.findByRole('button', { name: m.notifications_unread({ count: '1' }) }))
  await user.click(await screen.findByRole('menuitem', { name: m.notifications_mark_read() }))
  expect(await screen.findByRole('button', { name: m.notifications(), hidden: true })).toBeTruthy()
})

test('a member sees no projects or money anywhere', async () => {
  const projects = vi.spyOn(projectsSource, 'projects')
  const notifications = vi.spyOn(projectsSource, 'notifications')
  const user = open('/o/o1', 'member')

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
  const user = open('/o/o1/projects/e58c2b17-9f43-4c7a-a1d5-6d3b8e2f7c33')
  await user.click(await screen.findByRole('button', { name: m.pay_balance() }))
  await user.click(screen.getByRole('radio', { name: m.method_bank_transfer() }))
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

test('bank details can fail, be retried and be empty', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockRejectedValueOnce(new Error()).mockResolvedValue({ on: true })
  const user = await chooseTransfer()
  await user.click(await screen.findByRole('button', { name: m.retry() }))
  expect(await screen.findByText(m.bank_none())).toBeTruthy()
})

test('bank transfer is hidden when staff switch it off', async () => {
  vi.spyOn(projectsSource, 'bankAccount').mockResolvedValue({ on: false, holder: 'Sample Holder' })
  const user = open('/o/o1/projects/e58c2b17-9f43-4c7a-a1d5-6d3b8e2f7c33')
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
