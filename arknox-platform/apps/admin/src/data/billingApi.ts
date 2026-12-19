import type { BalanceApi, BalanceSummary, ClientBalance } from './balance'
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
} from './types'

// Projects, billing, balances and a client's projects on the real API (billing-backend.md). Remind, resend, bank
// transfer approval and deposits have no endpoint yet; their screens hide them.

const enc = encodeURIComponent
const project = (pid: string) => `/projects/${enc(pid)}`
const instalment = (pid: string, instalmentPid: string) => `${project(pid)}/instalments/${enc(instalmentPid)}`
const done = async (call: Promise<unknown>) => void (await call)
const notYet = () => Promise.reject(new ApiError('not_found'))

export const billingApi: ProjectApi & BalanceApi & RateHoldApi & Pick<SalesApi, 'clientProjects'> = {
  billing: async () => {
    const overview = await request<BillingOverview>('GET', '/billing')
    // Bank transfer approvals are not built yet, so none is ever listed.
    return { ...overview, transfers: [] }
  },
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
  remindInstalment: notYet,
  resendMessage: notYet,
  decideTransfer: notYet,
  saveBankTransfer: notYet,

  balances: () => request<BalanceSummary[]>('GET', '/balances'),
  clientBalance: (clientPid) => request<ClientBalance>('GET', `/balances/${enc(clientPid)}`),
  balanceDeposits: async () => [],
  decideDeposit: notYet,
  changeBalance: (clientPid, change, key) => done(request('POST', `/balances/${enc(clientPid)}/changes`, change, key)),

  rateHolds: () => request<RateHold[]>('GET', '/exchange-rates/holds'),
  confirmRateHold: (pid, code) => done(request('POST', `/exchange-rates/holds/${enc(pid)}/confirm`, { code })),
  rejectRateHold: (pid, reason, code) => done(request('POST', `/exchange-rates/holds/${enc(pid)}/reject`, { reason, code })),
}
