import { screen, waitFor, within } from '@testing-library/react'
import { expect, test } from 'vitest'
import type { Job, JobsSummary } from '../data'
import { m } from '../paraglide/messages'
import { open, prepare, serve, type Call, type Reply } from './server'

prepare()

const summary = (failed: number): JobsSummary => ({
  counts: { failed, queued: 0, running: 0, done: 3 },
  runs: [{ name: 'daily', startedAt: '2026-12-24T00:30:00Z', finishedAt: '2026-12-24T00:30:05Z', outcome: 'ok', jobsStarted: 2 }],
  noDailyRun26h: false,
  kinds: ['billing.autopay', 'mail.quotation'],
})
const failed: Job = {
  pid: '4f2a9c1e-0000-4000-8000-00000000a001',
  kind: 'mail.quotation',
  status: 'failed',
  attempts: 5,
  createdAt: '2026-12-24T08:00:00Z',
  startedAt: '2026-12-24T08:10:00Z',
  finishedAt: '2026-12-24T08:10:02Z',
  lastError: 'mail_send_failed',
}
const second = { ...failed, pid: '4f2a9c1e-0000-4000-8000-00000000a002' }

/** The jobs API over these failed jobs. */
function jobs(items: Job[], total = items.length): Record<string, (call: Call) => Reply> {
  let left = items
  const retry = (pid: string) => () => {
    left = left.filter((job) => job.pid !== pid)
    return { body: {} }
  }
  return {
    'GET /jobs/summary': () => ({ body: summary(left.length) }),
    'GET /jobs': ({ query }: Call) => {
      const shown = new URLSearchParams(query).get('status') === 'failed' ? left : []
      return { body: { items: shown, total: shown.length && total, page: 1, pageSize: 25 } }
    },
    ...Object.fromEntries(items.map((job) => [`POST /jobs/${job.pid}/retry`, retry(job.pid)])),
    'POST /jobs/retry': () => {
      const retried = Math.min(total, 100)
      left = []
      return { body: { retried } }
    },
  }
}

test('Retry puts one failed job back, and its sheet shows it waiting', async () => {
  const calls = serve('owner', jobs([failed]))
  const user = open('/operations')
  await user.click((await screen.findAllByText(m.job_kind_mail_quotation(), {}, { timeout: 5000 }))[0]!)
  // One failed job has its own button only.
  expect(screen.queryByText(m.jobs_retry_all({ count: 1 }))).toBeNull()
  const sheet = await screen.findByRole('dialog')
  await user.click(within(sheet).getByRole('button', { name: m.job_retry() }))
  await waitFor(() => expect(calls('POST', `/jobs/${failed.pid}/retry`)).toHaveLength(1))
  expect(await within(sheet).findByText(m.job_status_queued())).toBeDefined()
  expect(within(sheet).queryByRole('button', { name: m.job_retry() })).toBeNull()
  expect(await screen.findByText(m.job_retry_done())).toBeDefined()
  await waitFor(() => expect(calls('GET', '/jobs/summary')).toHaveLength(2))
})

test('a job someone else retried closes with a message, and the list is read again', async () => {
  const routes = jobs([failed])
  const calls = serve('owner', {
    ...routes,
    [`POST /jobs/${failed.pid}/retry`]: () => {
      routes[`POST /jobs/${failed.pid}/retry`]!({} as Call)
      return { status: 409, body: { error: 'not_failed' } }
    },
  })
  const user = open('/operations')
  await user.click((await screen.findAllByText(m.job_kind_mail_quotation(), {}, { timeout: 5000 }))[0]!)
  await user.click(within(await screen.findByRole('dialog')).getByRole('button', { name: m.job_retry() }))
  expect(await screen.findByText(m.error_not_failed())).toBeDefined()
  await waitFor(() => expect(calls('GET', '/jobs')).toHaveLength(2))
  expect(await screen.findByText(m.jobs_empty_failed())).toBeDefined()
})

test('Retry all asks first and sends the chosen kind', async () => {
  const calls = serve('owner', jobs([failed, second]))
  const user = open('/operations?kind=mail.quotation')
  await user.click(await screen.findByRole('button', { name: m.jobs_retry_all({ count: 2 }) }, { timeout: 5000 }))
  const dialog = await screen.findByRole('dialog', { name: m.jobs_retry_title({ count: 2 }) })
  expect(within(dialog).getByText(m.jobs_retry_kind({ kind: m.job_kind_mail_quotation() }))).toBeDefined()
  expect(calls('POST', '/jobs/retry')).toHaveLength(0)
  await user.click(within(dialog).getByRole('button', { name: m.jobs_retry_submit({ count: 2 }) }))
  await waitFor(() => expect(calls('POST', '/jobs/retry').map((call) => call.body)).toEqual([{ kind: 'mail.quotation' }]))
  expect(await screen.findByText(m.jobs_retry_all_done({ count: 2 }))).toBeDefined()
  expect(await screen.findByText(m.jobs_empty_failed())).toBeDefined()
})

test('more than a hundred go a hundred at a time, and the dialog says so', async () => {
  const calls = serve('owner', jobs([failed, second], 250))
  const user = open('/operations')
  await user.click(await screen.findByRole('button', { name: m.jobs_retry_all({ count: 250 }) }, { timeout: 5000 }))
  const dialog = await screen.findByRole('dialog', { name: m.jobs_retry_title({ count: 100 }) })
  expect(within(dialog).getByText(m.jobs_retry_oldest({ count: 100 }))).toBeDefined()
  await user.click(within(dialog).getByRole('button', { name: m.jobs_retry_submit({ count: 100 }) }))
  await waitFor(() => expect(calls('POST', '/jobs/retry').map((call) => call.body)).toEqual([{}]))
})
