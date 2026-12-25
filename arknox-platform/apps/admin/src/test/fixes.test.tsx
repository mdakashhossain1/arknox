import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { MemoryRouter } from 'react-router'
import { afterEach, beforeAll, expect, test, vi } from 'vitest'
import App from '../App'
import { FileField } from '../components/FileField'
import { targetParts } from '../components/eventTarget'
import { api, type Quotation, type SalesDefaults, type Session, type Staff } from '../data'
import { acceptOf, fileProblem, fileRuleHint, fileRules } from '../files'
import { billTitle, formatDueDate, formatMoney, formatRate } from '../format'
import { Bank } from '../pages/settings/company/Signature'
import { m } from '../paraglide/messages'
import { showsSampleData } from '../shell/sample'
import { getLocale, overwriteGetLocale } from '../paraglide/runtime'

const staff = (role: Staff['role']): Staff => ({
  pid: 'b7c1f0de-0000-4000-8000-000000000001',
  name: 'Asha Rao',
  email: 'asha@example.org',
  role,
  status: 'active',
  twoFactor: true,
  invitedAt: '2026-01-01T00:00:00.000Z',
})

function serve(role: Staff['role'], routes: Record<string, unknown> = {}) {
  const paths: string[] = []
  const session: Session = { step: 'ready', staff: staff(role), expiresAt: Date.now() + 30 * 60_000 }
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const path = url.replace('/api/v1/admin', '').split('?')[0]
    const key = `${init?.method ?? 'GET'} ${path}`
    paths.push(key)
    if (path === '/auth/session') return new Response(JSON.stringify(session))
    if (key in routes) return new Response(JSON.stringify(routes[key]))
    return new Response(JSON.stringify({ error: 'not_found' }), { status: 404 })
  })
  return paths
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
  sessionStorage.clear()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

test('file hints and pickers take only the types the server accepts', () => {
  expect(fileRules.lead.extensions).toEqual(['pdf', 'png', 'jpg', 'jpeg', 'docx', 'xlsx'])
  expect(acceptOf(fileRules.image)).toBe('.png,.jpg,.jpeg')
  const lead = fileRuleHint(fileRules.lead)
  expect(lead).not.toMatch(/TXT|ZIP/)
  expect(lead).toMatch(/DOCX/)
  const image = fileRuleHint(fileRules.image)
  expect(image).not.toMatch(/WEBP/)
  expect(image).toMatch(/4,000/)
  expect(fileProblem(new File(['x'], 'notes.txt'), fileRules.lead)).toBe(m.file_wrong_type({ name: 'notes.txt' }))
  expect(fileProblem(new File(['x'], 'logo.webp'), fileRules.image)).toBe(m.file_wrong_type({ name: 'logo.webp' }))
})

test('the file field shows a translated button that opens a hidden input', async () => {
  const user = userEvent.setup()
  const chosen = vi.fn()
  render(<FileField name="logo" label="Company logo" rule={fileRules.image} onValueChange={chosen} />)
  const button = screen.getByRole('button', { name: `Company logo ${m.file_choose()}` })
  expect(screen.getByText(m.file_none_chosen())).toBeTruthy()
  const input = document.querySelector<HTMLInputElement>('input[type="file"]')!
  expect(input.tabIndex).toBe(-1)
  expect(input.accept).toBe('.png,.jpg,.jpeg')
  const click = vi.spyOn(input, 'click')
  await user.click(button)
  expect(click).toHaveBeenCalled()
  const file = new File(['png'], 'logo.png', { type: 'image/png' })
  await user.upload(input, file)
  expect(chosen).toHaveBeenLastCalledWith(file)
  expect(screen.getByText('logo.png')).toBeTruthy()
})

test('a due date can be written in the language of the document', () => {
  expect(formatDueDate('2027-01-04', 'en')).toBe('Jan 4, 2027')
  expect(formatDueDate('2027-01-04', 'hi')).toBe(new Intl.DateTimeFormat('hi', { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date('2027-01-04')))
  expect(formatDueDate('2027-01-04', 'hi')).not.toBe('Jan 4, 2027')
  expect(formatDueDate('2027-01-04', 'ar')).not.toBe('Jan 4, 2027')
})

test('the sample data badge shows only on pages that still read sample data', () => {
  for (const path of ['/', '/clients', '/clients/x', '/sales', '/sales/quotations', '/settings', '/settings/general', '/settings/sign-in', '/settings/company', '/settings/email', '/settings/payments', '/operations', '/projects', '/billing', '/staff', '/audit', '/account']) {
    expect(showsSampleData(path), path).toBe(false)
  }
  for (const path of ['/hosting', '/hosting/x', '/settings/tax']) {
    expect(showsSampleData(path), path).toBe(true)
  }
})

test('audit notes are written out with formatted money, dates and rates', () => {
  const parts = targetParts('Website; added Launch INR 25000.00 2026-12-30')
  expect(parts[0]).toEqual({ text: 'Website', formatted: false })
  expect(parts[1]!.formatted).toBe(true)
  expect(parts[1]!.text).toContain(formatMoney(2_500_000, 'INR'))
  expect(parts[1]!.text).toContain(formatDueDate('2026-12-30'))
  expect(parts[1]!.text).not.toContain('25000.00')
  expect(targetParts('Website; tax 1800')[1]!.text).toBe(m.audit_target_tax({ rate: formatRate(1800) }))
  expect(targetParts('tax 1800>2000')[0]!.text).toBe(m.audit_target_tax_change({ from: formatRate(1800), to: formatRate(2000) }))
  expect(targetParts('Q-0001 v1')).toEqual([{ text: 'Q-0001 v1', formatted: false }])
})

test('a support person sent to the staff page lands home without asking for the staff list', { timeout: 15000 }, async () => {
  const paths = serve('support', { 'GET /overview': { totals: { users: 0, organizations: 0, activeKeys: 0 }, lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 }, signUps: [], attention: { failedSignIns: 0, unverified: 0, suspended: 0 }, recent: [] } })
  window.history.pushState(null, '', '/staff')
  render(<App />)
  expect(await screen.findByText(m.attention_title(), undefined, { timeout: 5000 })).toBeTruthy()
  expect(paths).not.toContain('GET /staff')
})

test('the bank card says when there are no bank details and links to no hidden tab', () => {
  render(
    <MemoryRouter>
      <Bank bank={{ bankName: '', accountEnding: '', code: '', show: false, clients: false }} reload={() => {}} />
    </MemoryRouter>,
  )
  expect(screen.getByText(m.company_no_bank())).toBeTruthy()
  expect(screen.queryByText(/,/)).toBeNull()
  expect(screen.queryByRole('link')).toBeNull()
})

const document_ = {
  clientPid: 'c1',
  title: 'Shop website',
  currency: 'INR',
  validUntil: '2027-01-04',
  language: 'en',
  lines: [{ pid: 'l1', name: 'Design', sac: '', quantity: 1, unit: 'fixed' as const, rate: 1_000_000, details: '' }],
  discount: 0,
  tax: 'none' as const,
  stages: [],
  sections: [],
  terms: '',
  show: { company: true, certificates: false, bank: false, signature: false },
}
const totals = { subtotal: 1_000_000, discount: 0, taxable: 1_000_000, taxes: [], tax: 0, total: 1_000_000 }

const quotation = (status: Quotation['status']): Quotation => ({
  pid: '9a1c2b3a-0000-4000-8000-0000000000q1',
  number: 'Q-0001',
  status,
  revision: 1,
  client: { pid: 'c1', legalName: 'Meera Traders', contactName: 'Meera Das', email: 'm@example.com', phone: '', country: 'IN', state: '16', taxId: '', address: '', account: false },
  versions: [{ version: 1, issuedAt: '2026-12-20T06:00:00Z', document: document_, totals }],
  totals,
  link: { url: 'https://example.com/q/abc', expiresAt: '2027-01-04' },
  opened: { count: 0 },
  activity: [],
})

const defaults: SalesDefaults = { taxRate: 1800, seller: { country: 'IN', state: '16' }, terms: '', companyName: 'Arknox', today: '2026-12-20' }

test('a withdrawn quotation offers only what still works: preview, download and duplicate', { timeout: 15000 }, async () => {
  serve('owner')
  vi.spyOn(api, 'quotation').mockResolvedValue(quotation('withdrawn'))
  vi.spyOn(api, 'salesDefaults').mockResolvedValue(defaults)
  window.history.pushState(null, '', `/sales/quotations/${quotation('withdrawn').pid}`)
  render(<App />)
  expect(await screen.findByRole('heading', { level: 1 }, { timeout: 5000 })).toBeTruthy()
  expect(screen.queryByRole('button', { name: m.quote_send() })).toBeNull()
  expect(screen.queryByRole('button', { name: m.quote_copy_link() })).toBeNull()
  expect(screen.queryByRole('button', { name: m.quote_share() })).toBeNull()
  expect(screen.queryByRole('button', { name: m.copy() })).toBeNull()
  expect(screen.getAllByRole('button', { name: m.download() }).length).toBeGreaterThan(0)
  const user = userEvent.setup()
  await user.click(screen.getByRole('button', { name: m.row_actions({ name: 'Q-0001' }) }))
  const menu = await screen.findByRole('menu')
  expect(within(menu).getByRole('menuitem', { name: m.quote_duplicate() })).toBeTruthy()
  expect(within(menu).queryByRole('menuitem', { name: m.quote_new_version() })).toBeNull()
  expect(within(menu).queryByRole('menuitem', { name: m.quote_withdraw() })).toBeNull()
})

test('a sent quotation still offers send and copy link', { timeout: 15000 }, async () => {
  serve('owner')
  vi.spyOn(api, 'quotation').mockResolvedValue(quotation('sent'))
  vi.spyOn(api, 'salesDefaults').mockResolvedValue(defaults)
  window.history.pushState(null, '', `/sales/quotations/${quotation('sent').pid}`)
  render(<App />)
  expect(await screen.findByRole('button', { name: m.quote_send() }, { timeout: 5000 })).toBeTruthy()
  expect(screen.getByRole('button', { name: m.quote_copy_link() })).toBeTruthy()
})

test('money in Arabic keeps its currency sign whole and the amount isolated', () => {
  const before = getLocale
  overwriteGetLocale(() => 'ar')
  try {
    const usd = formatMoney(250_000, 'USD')
    expect(usd.startsWith('\u2068') && usd.endsWith('\u2069')).toBe(true)
    expect(usd).toContain('\u2068US$\u2069')
    expect(usd.indexOf('2,500')).toBeLessThan(usd.indexOf('US$'))
  } finally {
    overwriteGetLocale(before)
  }
  expect(formatMoney(250_000, 'USD')).toBe('$2,500.00')
})

test('a monthly service bill names its month in the staff language, other titles stay', () => {
  expect(billTitle('Monthly SEO 2026-12', '2026-12')).toBe('Monthly SEO December 2026')
  expect(billTitle('Monthly SEO 2026-12')).toBe('Monthly SEO 2026-12')
  expect(billTitle('unscheduled')).toBe(m.payment_unscheduled())
  expect(billTitle('Not yet scheduled')).toBe(m.payment_unscheduled())
  expect(billTitle('Renamed by staff', '2026-12')).toBe('Renamed by staff')
  const before = getLocale
  overwriteGetLocale(() => 'ar')
  try {
    expect(billTitle('Monthly SEO 2026-12', '2026-12')).not.toContain('2026-12')
  } finally {
    overwriteGetLocale(before)
  }
})

test('a member change is written out with roles in words', () => {
  expect(targetParts('meera@example.org; role member>admin')).toEqual([
    { text: 'meera@example.org', formatted: false },
    { text: m.audit_target_role_change({ from: m.role_member(), to: m.role_admin() }), formatted: true },
  ])
  expect(targetParts('role member')).toEqual([{ text: m.audit_target_role({ role: m.role_member() }), formatted: true }])
})
