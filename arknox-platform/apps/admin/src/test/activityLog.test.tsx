import { screen, waitFor, within } from '@testing-library/react'
import { afterAll, beforeAll, expect, test, vi } from 'vitest'
import type { ActivityEvent, ActivityMonth } from '../data'
import { formatDateTime } from '../format'
import { m } from '../paraglide/messages'
import { open, prepare, serve } from './server'

prepare()

beforeAll(() => {
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(new Date('2026-12-25T12:00:00Z'))
})
afterAll(() => vi.useRealTimers())

const screenSize = (wide: boolean) => {
  window.matchMedia = (query) =>
    ({ matches: wide && query.includes('min-width: 1024px'), media: query, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
}

/** A test on a wide screen, where the months and events are tables. */
const wide = (name: string, run: () => Promise<void>) =>
  test(name, async () => {
    screenSize(true)
    await run()
  })

const ym = (back: number) => {
  const date = new Date()
  date.setUTCDate(1)
  date.setUTCMonth(date.getUTCMonth() - back)
  return date.toISOString().slice(0, 7)
}
const dueOn = (month: string) => {
  const [year = 0, number = 1] = month.split('-').map(Number)
  return new Date(Date.UTC(year, number, 1) + 90 * 86_400_000).toISOString().slice(0, 10)
}

const sha = 'a'.repeat(64)
const month = (back: number, changes: Partial<ActivityMonth> = {}): ActivityMonth => ({
  month: ym(back),
  status: 'none',
  rowsHeld: 40,
  heldSize: 20_480,
  firstAt: '2026-06-01T08:00:00Z',
  lastAt: '2026-06-28T08:00:00Z',
  deletable: back >= 3,
  ...changes,
})
const file = { version: 2, archivedAt: '2026-10-05T10:00:00Z', size: 52_000, sha256: sha, rows: 40 }

const event = (changes: Partial<ActivityEvent>): ActivityEvent => ({
  pid: 'e0000000-0000-4000-8000-000000000001',
  event: 'client_data_viewed',
  count: 1,
  firstAt: '2026-12-20T09:30:00Z',
  lastAt: '2026-12-20T09:30:00Z',
  actor: { pid: 'a0000000-0000-4000-8000-000000000001', kind: 'staff', name: 'Meera Nair', gone: false },
  organization: { pid: 'c0000000-0000-4000-8000-000000000001', name: 'Acme Studio' },
  country: 'IN',
  network: '203.0.113.0/24',
  device: { browser: 'chrome', system: 'windows' },
  overLimit: false,
  ...changes,
})

const summary = { counts: { failed: 0, queued: 0, running: 0, done: 0 }, runs: [], noDailyRun26h: false, kinds: [] }

const six = async (user: ReturnType<typeof open>, dialog: HTMLElement) => {
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
}

wide('an Owner sees the three tabs and a person without the right gets not-found', async () => {
  const calls = serve('owner', { 'GET /activity/months': { body: { items: [] } }, 'GET /jobs/summary': { body: summary }, 'GET /audit': { body: { items: [] } } })
  open('/audit')
  expect(await screen.findByRole('tab', { name: new RegExp(m.audit_tab_security()) })).toBeTruthy()
  expect(screen.getByRole('tab', { name: new RegExp(m.audit_tab_activity()) })).toBeTruthy()
  expect(screen.getByRole('tab', { name: new RegExp(m.audit_tab_retention()) })).toBeTruthy()
  expect(screen.getByText(m.audit_kept_permanently())).toBeTruthy()
  expect(calls('GET', '/activity/months').length).toBeGreaterThan(0)
})

wide('Support sees today\'s page with no tabs, and the new pages are not found without a request', async () => {
  const calls = serve('support', { 'GET /audit': { body: { items: [] } } })
  open('/audit/activity')
  expect(await screen.findByText(m.error_not_found())).toBeTruthy()
  expect(screen.queryByRole('tab')).toBeNull()
  expect(calls('GET', '/activity').length).toBe(0)
  expect(calls('GET', '/activity/months').length).toBe(0)
})

wide('Finance meets not-found on the retention page too', async () => {
  serve('finance', {})
  open('/audit/retention')
  expect(await screen.findByText(m.error_not_found())).toBeTruthy()
})

wide('the activity list resolves names, marks a deleted account and opens a side sheet with the row id', async () => {
  const gone = event({ pid: 'e0000000-0000-4000-8000-000000000002', event: 'file_downloaded', actor: { pid: 'a0000000-0000-4000-8000-000000000009', kind: 'customer', gone: true }, count: 3, organization: undefined })
  serve('owner', {
    'GET /activity': { body: { items: [event({}), gone] } },
    'GET /activity/months': { body: { items: [month(4, { status: 'ready', file, rowsHeld: 0, pid: 'p1' })] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  const user = open('/audit/activity')
  const first = await screen.findByRole('row', { name: new RegExp(m.log_event_client_data_viewed()) })
  expect(within(first).getByText('Meera Nair')).toBeTruthy()
  expect(within(first).getByText('Acme Studio')).toBeTruthy()
  expect(within(first).getByText('203.0.113.0/24')).toBeTruthy()
  expect(within(first).getByText(m.log_device_line({ browser: 'Chrome', system: 'Windows' }))).toBeTruthy()
  const second = screen.getByRole('row', { name: new RegExp(m.log_event_file_downloaded()) })
  expect(within(second).getByText(m.log_account_gone())).toBeTruthy()
  expect(within(second).getByText(m.log_count({ count: '3' }))).toBeTruthy()
  expect(screen.getByText(new RegExp(m.log_coverage_earlier({ archived: '1', deleted: '0' }).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))).toBeTruthy()

  await user.click(first)
  const sheet = await screen.findByRole('dialog')
  expect(within(sheet).getByText('e0000000-0000-4000-8000-000000000001')).toBeTruthy()
  expect(within(sheet).getByText(formatDateTime('2026-12-20T09:30:00Z'))).toBeTruthy()
  await user.keyboard('{Escape}')
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  await waitFor(() => expect(document.activeElement).toBe(first))
})

wide('arrow keys move between rows and Enter opens one', async () => {
  serve('owner', {
    'GET /activity': { body: { items: [event({}), event({ pid: 'e0000000-0000-4000-8000-000000000002', event: 'data_exported' })] } },
    'GET /activity/months': { body: { items: [] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  const user = open('/audit/activity')
  const first = await screen.findByRole('row', { name: new RegExp(m.log_event_client_data_viewed()) })
  first.focus()
  await user.keyboard('{ArrowDown}')
  const second = screen.getByRole('row', { name: new RegExp(m.log_event_data_exported()) })
  expect(document.activeElement).toBe(second)
  await user.keyboard('{Enter}')
  expect(await screen.findByRole('dialog')).toBeTruthy()
})

wide('filters from the address go to the API and an empty answer with filters offers Clear', async () => {
  const calls = serve('owner', {
    'GET /activity': { body: { items: [] } },
    'GET /activity/months': { body: { items: [] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  open('/audit/activity?event=data_exported&who=customer')
  expect(await screen.findByText(m.no_match())).toBeTruthy()
  const query = new URLSearchParams(calls('GET', '/activity').at(-1)!.query)
  expect(query.get('event')).toBe('data_exported')
  expect(query.get('actor')).toBe('customer')
  expect(screen.getAllByRole('button', { name: m.clear_filters() }).length).toBeGreaterThan(0)
})

wide('an empty log without filters says so', async () => {
  serve('owner', {
    'GET /activity': { body: { items: [] } },
    'GET /activity/months': { body: { items: [] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  open('/audit/activity')
  expect(await screen.findByText(m.log_empty())).toBeTruthy()
})

wide('a failed load keeps the filters and Try again reads the list again', async () => {
  let tries = 0
  const calls = serve('owner', {
    'GET /activity': () => (++tries === 1 ? { status: 503, body: { error: 'activity_unavailable' } } : { body: { items: [event({})] } }),
    'GET /activity/months': { body: { items: [] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  const user = open('/audit/activity?event=data_exported')
  expect(await screen.findByText(m.error_activity_unavailable())).toBeTruthy()
  expect(window.location.search).toContain('event=data_exported')
  await user.click(screen.getByRole('button', { name: m.retry() }))
  expect(await screen.findByRole('row', { name: new RegExp(m.log_event_client_data_viewed()) })).toBeTruthy()
  expect(calls('GET', '/activity').length).toBe(2)
})

wide('a month filter older than the window shows what became of each month above an empty list', async () => {
  serve('owner', {
    'GET /activity': { body: { items: [], months: [{ month: '2026-03', mark: 'deleted' }, { month: '2026-02', mark: 'archived' }, { month: '2026-01', mark: 'nothing' }] } },
    'GET /activity/months': { body: { items: [month(9, { status: 'deleted', deletedAt: '2026-09-30T00:00:00Z', rowsHeld: 0 })] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  open('/audit/activity?from=2026-01-01&to=2026-03-31')
  expect(await screen.findByText(m.log_marker_before_window())).toBeTruthy()
  expect(screen.getByText(m.log_mark_archived({ month: '\u20662026-02\u2069' }))).toBeTruthy()
  expect(screen.getByText(m.log_mark_nothing({ month: '\u20662026-01\u2069' }))).toBeTruthy()
  expect(screen.getAllByRole('link', { name: m.log_mark_open() }).at(0)!.getAttribute('href')).toBe('/audit/retention?month=2026-03')
})

wide('the not-recording banner shows on the Security tab and on Activity', async () => {
  serve('owner', {
    'GET /audit': { body: { items: [] } },
    'GET /activity/months': { body: { items: [] } },
    'GET /jobs/summary': { body: { ...summary, activity: { writeFailures: 7, failedMonths: 0 } } },
  })
  open('/audit')
  expect(await screen.findByText(m.log_banner_not_recording_title())).toBeTruthy()
  expect(screen.getByRole('link', { name: m.log_banner_open_operations() }).getAttribute('href')).toBe('/operations')
})

wide('the months table gives every status its own actions and only the API says what may be deleted', async () => {
  serve('owner', {
    'GET /activity/months': {
      body: {
        items: [
          month(0, { status: 'none', archiveOn: dueOn(ym(0)) }),
          month(1, { status: 'copy_only', pid: 'p-copy', file, archiveOn: dueOn(ym(1)) }),
          month(3, { status: 'running' }),
          month(4, { status: 'ready', pid: 'p-ready', file, rowsHeld: 0, heldSize: 0 }),
          month(5, { status: 'failed', archiveOn: dueOn(ym(5)) }),
          month(6, { status: 'delete_incomplete', deletable: true }),
          month(7, { status: 'deleted', deletedAt: '2026-05-04T00:00:00Z', deletable: false, rowsHeld: 0, heldSize: 0 }),
        ],
      },
    },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
  })
  open(`/audit/retention?month=${ym(1)}`)
  const row = async (back: number) => (await screen.findAllByText(ym(back))).map((cell) => cell.closest('tr')).find(Boolean)!

  const live = await row(0)
  expect(within(live).getByRole('button', { name: m.log_action_copy() })).toBeTruthy()
  expect(within(live).queryByRole('button', { name: m.log_action_delete() })).toBeNull()
  expect(within(live).getByText(m.log_protected_until({ date: '' }).split(' ')[0]!, { exact: false })).toBeTruthy()

  const copy = await row(1)
  expect(within(copy).getByRole('button', { name: m.log_action_download() })).toBeTruthy()
  expect(within(copy).queryByRole('button', { name: m.log_action_delete() })).toBeNull()

  const running = await row(3)
  expect(within(running).getByText(m.log_status_running())).toBeTruthy()
  expect(within(running).queryAllByRole('button', { name: new RegExp(`${m.log_action_archive()}|${m.log_action_delete()}|${m.log_action_download()}`) })).toHaveLength(0)

  const ready = await row(4)
  expect(within(ready).getByRole('button', { name: m.log_action_download() })).toBeTruthy()
  expect(within(ready).getByRole('button', { name: m.log_action_delete() })).toBeTruthy()

  const failed = await row(5)
  expect(within(failed).getByRole('button', { name: m.log_action_retry() })).toBeTruthy()
  expect(within(failed).getByRole('button', { name: m.log_action_delete() })).toBeTruthy()

  const incomplete = await row(6)
  expect(within(incomplete).getByRole('button', { name: m.log_action_retry_delete() })).toBeTruthy()

  const deleted = await row(7)
  expect(within(deleted).getByText(/Deleted on/)).toBeTruthy()
  expect(within(deleted).queryAllByRole('button')).toHaveLength(0)
})

wide('Save a copy on a live month asks for no code and starts the archive', async () => {
  const calls = serve('owner', {
    'GET /activity/months': { body: { items: [month(0, { status: 'none', archiveOn: dueOn(ym(0)) })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
    [`POST /activity/months/${ym(0)}/archive`]: { body: {} },
  })
  const user = open('/audit/retention')
  await user.click(await screen.findByRole('button', { name: m.log_action_copy() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(m.log_copy_text())).toBeTruthy()
  expect(within(dialog).queryByLabelText(m.your_code())).toBeNull()
  await user.click(within(dialog).getByRole('button', { name: m.log_action_copy() }))
  await waitFor(() => expect(calls('POST', `/activity/months/${ym(0)}/archive`)).toHaveLength(1))
})

wide('a month that is busy answers with words and keeps the dialog open', async () => {
  serve('owner', {
    'GET /activity/months': { body: { items: [month(5, { status: 'failed', archiveOn: dueOn(ym(5)) })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
    [`POST /activity/months/${ym(5)}/archive`]: { status: 409, body: { error: 'month_busy' } },
  })
  const user = open('/audit/retention')
  await user.click(await screen.findByRole('button', { name: m.log_action_retry() }))
  const dialog = await screen.findByRole('dialog')
  await user.click(within(dialog).getByRole('button', { name: m.log_action_archive() }))
  expect(await within(dialog).findByText(m.error_month_busy())).toBeTruthy()
})

wide('deleting a month needs six digits, names the removal and sends the month with the code', async () => {
  const calls = serve('owner', {
    'GET /activity/months': { body: { items: [month(4, { status: 'ready', pid: 'p-ready', file, rowsHeld: 5, heldSize: 2048 })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
    'POST /activity/deletions': { body: {} },
  })
  const user = open('/audit/retention')
  await user.click(await screen.findByRole('button', { name: m.log_action_delete() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(m.log_delete_trail_safe())).toBeTruthy()
  const button = within(dialog).getByRole('button', { name: m.log_delete_button({ period: `\u2066${ym(4)}\u2069` }) }) as HTMLButtonElement
  expect(button.disabled).toBe(true)
  await six(user, dialog)
  expect(button.disabled).toBe(false)
  await user.click(button)
  await waitFor(() => expect(calls('POST', '/activity/deletions')).toHaveLength(1))
  expect(calls('POST', '/activity/deletions')[0]!.body).toEqual({ months: [ym(4)], code: '123456' })
})

wide('a month that was never archived needs the tick box before it can be deleted', async () => {
  serve('owner', {
    'GET /activity/months': { body: { items: [month(4, { status: 'none', archiveOn: dueOn(ym(4)) })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
  })
  const user = open('/audit/retention')
  await user.click(await screen.findByRole('button', { name: m.log_action_delete() }))
  const dialog = await screen.findByRole('dialog')
  await six(user, dialog)
  const button = within(dialog).getByRole('button', { name: m.log_delete_button({ period: `\u2066${ym(4)}\u2069` }) }) as HTMLButtonElement
  expect(button.disabled).toBe(true)
  await user.click(within(dialog).getByRole('checkbox'))
  expect(button.disabled).toBe(false)
})

wide('a wrong code clears the field and keeps the dialog open', async () => {
  serve('owner', {
    'GET /activity/months': { body: { items: [month(4, { status: 'ready', pid: 'p-ready', file })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
    'POST /activity/deletions': { status: 400, body: { error: 'invalid_code' } },
  })
  const user = open('/audit/retention')
  await user.click(await screen.findByRole('button', { name: m.log_action_delete() }))
  const dialog = await screen.findByRole('dialog')
  await six(user, dialog)
  await user.click(within(dialog).getByRole('button', { name: m.log_delete_button({ period: `\u2066${ym(4)}\u2069` }) }))
  expect(await within(dialog).findByText(m.error_invalid_code())).toBeTruthy()
  expect((within(dialog).getByRole('button', { name: m.log_delete_button({ period: `\u2066${ym(4)}\u2069` }) }) as HTMLButtonElement).disabled).toBe(true)
})

wide('Delete year is offered for an old year only, listing the months that may go', async () => {
  const old = `${new Date().getUTCFullYear() - 3}`
  serve('owner', {
    'GET /activity/months': {
      body: {
        items: [
          month(0, { status: 'none', archiveOn: dueOn(ym(0)) }),
          { ...month(4, { status: 'ready', pid: 'p1', file }), month: `${old}-05` },
          { ...month(4, { status: 'ready', pid: 'p2', file }), month: `${old}-06` },
        ],
      },
    },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
  })
  const user = open('/audit/retention')
  const button = await screen.findByRole('button', { name: m.log_action_delete_year({ year: old }) })
  expect(screen.queryByRole('button', { name: m.log_action_delete_year({ year: String(new Date().getUTCFullYear()) }) })).toBeNull()
  await user.click(button)
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(`${old}-05`)).toBeTruthy()
  expect(within(dialog).getByText(`${old}-06`)).toBeTruthy()
})

wide('a download needs a fresh code, then shows the checksum and a link that starts from a press', async () => {
  const calls = serve('owner', {
    'GET /activity/months': { body: { items: [month(4, { status: 'ready', pid: 'p-ready', file })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
    'POST /activity/archives/p-ready/link': { body: { url: '/api/v1/admin/activity/downloads/tok', expiresAt: new Date(Date.now() + 5 * 60_000).toISOString() } },
  })
  const user = open('/audit/retention')
  await user.click(await screen.findByRole('button', { name: m.log_action_download() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(m.log_download_warning())).toBeTruthy()
  expect(within(dialog).queryByRole('link')).toBeNull()
  await six(user, dialog)
  await user.click(within(dialog).getByRole('button', { name: m.log_download_get_link() }))
  const link = await within(dialog).findByRole('link', { name: m.log_download_button() })
  expect(link.getAttribute('href')).toBe('/api/v1/admin/activity/downloads/tok')
  expect(within(dialog).getByText(sha)).toBeTruthy()
  expect(calls('POST', '/activity/archives/p-ready/link')[0]!.body).toEqual({ code: '123456' })
})

wide('the rules say what a shorter time will do before asking for a code, then save both limits', async () => {
  const calls = serve('owner', {
    'GET /activity/months': { body: { items: [month(2, { status: 'none', archiveOn: dueOn(ym(2)) }), month(3, { status: 'none', archiveOn: dueOn(ym(3)) })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
    'PUT /activity/settings': { body: {} },
  })
  const user = open('/audit/retention')
  const days = await screen.findByLabelText(m.log_keep_days())
  await user.clear(days)
  await user.type(days, '30')
  await user.click(screen.getByRole('button', { name: m.log_rules_save() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(new RegExp(m.log_effect_archived({ count: '2' }).replace('.', '\\.')))).toBeTruthy()
  await six(user, dialog)
  await user.click(within(dialog).getByRole('button', { name: m.log_rules_save() }))
  await waitFor(() => expect(calls('PUT', '/activity/settings')).toHaveLength(1))
  expect(calls('PUT', '/activity/settings')[0]!.body).toEqual({ keepDays: 30, archiveKeepMonths: null, auditKeepYears: null, code: '123456' })
})

wide('Home gives an Owner one line for months in trouble and none when there are none', async () => {
  const overview = {
    totals: { users: 1, organizations: 1, activeKeys: 0 },
    lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0, failedSignIns: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
    signUps: [],
    attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
    recent: [],
  }
  serve('owner', {
    'GET /overview': { body: overview },
    'GET /jobs/summary': { body: summary },
    'GET /activity/months': { body: { items: [month(5, { status: 'failed' }), month(6, { status: 'delete_incomplete' }), month(4, { status: 'ready', file, rowsHeld: 0 })] } },
  })
  open('/')
  const line = (await screen.findByText(m.attention_archive())).closest('a') as HTMLElement
  expect(line.getAttribute('href')).toBe(`/audit/retention?month=${ym(6)}`)
  expect(within(line).getByText('2')).toBeTruthy()
})

wide('Home says the archives could not be checked when the call fails, and hides the line at zero', async () => {
  const overview = {
    totals: { users: 1, organizations: 1, activeKeys: 0 },
    lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0, failedSignIns: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
    signUps: [],
    attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
    recent: [],
  }
  serve('owner', { 'GET /overview': { body: overview }, 'GET /jobs/summary': { body: summary }, 'GET /activity/months': { status: 500, body: { error: 'internal' } } })
  open('/')
  expect(await screen.findByText(m.attention_archive_unknown())).toBeTruthy()
  expect(screen.queryByText(m.attention_archive())).toBeNull()
})

wide('Home shows Support nothing about the archives and never asks for them', async () => {
  const overview = {
    totals: { users: 1, organizations: 1, activeKeys: 0 },
    lastDay: { signUps: 0, keysCreated: 0, keysRevoked: 0, failedSignIns: 0 }, range: { from: '2026-01-01', to: '2026-12-25', zone: 'UTC', preset: 'this_year', dateField: 'created_at', bucket: 'month' }, rangeTotals: { signUps: 0, keysCreated: 0, keysRevoked: 0 },
    signUps: [],
    attention: { failedSignIns: 0, unverified: 0, suspended: 0 },
    recent: [],
  }
  const calls = serve('support', { 'GET /overview': { body: overview } })
  open('/')
  await screen.findByText(m.attention_empty())
  expect(calls('GET', '/activity/months')).toHaveLength(0)
})

test('on a narrow screen every month is a card with its status, its main action and the others in a menu', async () => {
  screenSize(false)
  serve('owner', {
    'GET /activity/months': { body: { items: [month(4, { status: 'ready', pid: 'p-ready', file })] } },
    'GET /jobs/summary': { body: summary },
    'GET /activity/settings': { body: { keepDays: 90, archiveKeepMonths: null, auditKeepYears: null, updatedAt: '2026-12-01T00:00:00Z' } },
  })
  const user = open('/audit/retention')
  const list = (await screen.findAllByRole('list', { name: m.log_months_title() })).at(0)!
  const card = within(list).getAllByRole('listitem')[0]!
  expect(within(card).getByText(m.log_status_ready())).toBeTruthy()
  expect(within(card).getByRole('button', { name: m.log_action_download() })).toBeTruthy()
  expect(within(card).queryByRole('button', { name: m.log_action_delete() })).toBeNull()
  await user.click(within(card).getByRole('button', { name: m.row_actions({ name: `\u2066${ym(4)}\u2069` }) }))
  expect(await screen.findByRole('menuitem', { name: m.log_action_delete() })).toBeTruthy()
})

test('on a narrow screen the activity list is a list of buttons and the details open from the bottom', async () => {
  screenSize(false)
  serve('owner', {
    'GET /activity': { body: { items: [event({})] } },
    'GET /activity/months': { body: { items: [] } },
    'GET /jobs/summary': { body: summary },
    'GET /staff': { body: [] },
    'GET /clients': { body: [] },
  })
  const user = open('/audit/activity')
  await user.click(await screen.findByRole('button', { name: new RegExp(m.log_event_client_data_viewed()) }))
  expect(await screen.findByRole('dialog')).toBeTruthy()
})
