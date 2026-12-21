import type { BalanceApi, BalanceDeposit, BalanceSummary, ClientBalance } from './balance'
import type { SalesApi } from './sales'
import { request } from './staffApi'
import {
  ApiError,
  type BillingOverview,
  type Client,
  type Project,
  type ProjectApi,
  type ProjectPage,
  type ProjectSummary,
  type RateHold,
  type RateHoldApi,
  type ReminderSettings,
} from './types'

// Projects, billing, balances, bank transfers and a client's projects on the real API (billing-backend.md,
// projects-billing.md), with reminders and resending project mail.

const enc = encodeURIComponent
const project = (pid: string) => `/projects/${enc(pid)}`
const instalment = (pid: string, instalmentPid: string) => `${project(pid)}/instalments/${enc(instalmentPid)}`
const done = async (call: Promise<unknown>) => void (await call)
const notYet = () => Promise.reject(new ApiError('not_found'))
const transfer = (pid: string) => `/bank-transfers/${enc(pid)}`

/** Approves with the money received, or rejects with a reason the client sees. */
function decide(pid: string, decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string) {
  return decision === 'approved'
    ? done(request('POST', `${transfer(pid)}/approve`, { received, code }))
    : done(request('POST', `${transfer(pid)}/reject`, { reason }))
}

/** A client's file as an object URL; the server sends it as a download with no script allowed. */
async function file(path: string): Promise<string> {
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`)
  } catch {
    throw new ApiError('network')
  }
  if (!response.ok) throw new ApiError(response.status === 404 ? 'not_found' : 'network')
  return URL.createObjectURL(await response.blob())
}

export const billingApi: ProjectApi & BalanceApi & RateHoldApi & Pick<SalesApi, 'clientProjects'> = {
  billing: () => request<BillingOverview>('GET', '/billing'),
  projects: (query) => {
    const params = new URLSearchParams({
      status: query.status,
      search: query.search,
      sort: query.sort,
      descending: String(query.descending),
      page: String(query.page),
      pageSize: String(query.pageSize),
    })
    return request<ProjectPage>('GET', `/projects?${params}`)
  },
  project: (pid) => request<Project>('GET', project(pid)),
  clients: () => request<Client[]>('GET', '/clients'),
  clientProjects: (clientPid) => request<ProjectSummary[]>('GET', `/clients/${enc(clientPid)}/projects`),
  createProject: async ({ client, name, currency, amount, advance, instalments }, key) =>
    (await request<{ pid: string }>('POST', '/projects', { client, name, currency, amount, advance, instalments }, key)).pid,
  setProjectStatus: (pid, status) => done(request('POST', `${project(pid)}/status`, { status })),
  saveProjectDetails: (pid, input) => done(request('PATCH', project(pid), input)),
  changeAmount: (pid, delta, reason, key) => done(request('POST', `${project(pid)}/amount-changes`, { delta, reason }, key)),
  saveInstalment: (pid, { pid: instalmentPid, ...line }, key) =>
    done(
      instalmentPid
        ? request('PUT', instalment(pid, instalmentPid), line)
        : request('POST', `${project(pid)}/instalments`, line, key),
    ),
  splitInstalment: (pid, instalmentPid, part, key) => done(request('POST', `${instalment(pid, instalmentPid)}/split`, part, key)),
  removeInstalment: (pid, instalmentPid) => done(request('DELETE', instalment(pid, instalmentPid))),
  releaseInstalment: (pid, instalmentPid) => done(request('POST', `${instalment(pid, instalmentPid)}/release`)),
  recordPayment: (pid, input, key) => done(request('POST', `${project(pid)}/payments`, input, key)),
  remindInstalment: (pid, instalmentPid) => done(request('POST', `${instalment(pid, instalmentPid)}/remind`)),
  resendMessage: (pid, messagePid) => done(request('POST', `${project(pid)}/messages/${enc(messagePid)}/resend`)),
  receiptPdf: (pid, paymentPid, language) =>
    file(`${project(pid)}/payments/${enc(paymentPid)}/receipt?lang=${enc(language)}`),
  reminderSettings: () => request<ReminderSettings>('GET', '/billing/reminders'),
  saveReminderSettings: (settings) => done(request('PUT', '/billing/reminders', settings)),
  decideTransfer: decide,
  saveBankTransfer: notYet,
  saveClientTransfers: (on, code) => done(request('PUT', '/bank-transfers/switch', { on, code })),
  transferFile: (pid) => file(`${transfer(pid)}/file`),

  balances: () => request<BalanceSummary[]>('GET', '/balances'),
  clientBalance: (clientPid) => request<ClientBalance>('GET', `/balances/${enc(clientPid)}`),
  balanceDeposits: () => request<BalanceDeposit[]>('GET', '/bank-transfers/deposits'),
  decideDeposit: decide,
  changeBalance: (clientPid, change, key) => done(request('POST', `/balances/${enc(clientPid)}/changes`, change, key)),

  rateHolds: () => request<RateHold[]>('GET', '/exchange-rates/holds'),
  confirmRateHold: (pid, code) => done(request('POST', `/exchange-rates/holds/${enc(pid)}/confirm`, { code })),
  rejectRateHold: (pid, reason, code) => done(request('POST', `/exchange-rates/holds/${enc(pid)}/reject`, { reason, code })),
}
