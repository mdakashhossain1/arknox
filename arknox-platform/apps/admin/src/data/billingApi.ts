import type { BalanceApi, BalanceDeposit, BalanceSummary, ClientBalance } from './balance'
import type { SalesApi } from './sales'
import { objectUrl, rangeQuery, request } from './staffApi'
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
  type GatewayPaymentApi,
  type GatewayReversal,
  type TakeBackPreview,
  type UncreditedPayment,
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

export const billingApi: ProjectApi & BalanceApi & RateHoldApi & GatewayPaymentApi & Pick<SalesApi, 'clientProjects'> = {
  billing: (range) => request<BillingOverview>('GET', `/billing?${rangeQuery(range ?? {})}`),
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
  reversePayment: (pid, paymentPid, input, key) => done(request('POST', `${project(pid)}/payments/${enc(paymentPid)}/reversal`, input, key)),
  remindInstalment: (pid, instalmentPid) => done(request('POST', `${instalment(pid, instalmentPid)}/remind`)),
  resendMessage: (pid, messagePid) => done(request('POST', `${project(pid)}/messages/${enc(messagePid)}/resend`)),
  receiptPdf: (pid, paymentPid, language) =>
    objectUrl(`${project(pid)}/payments/${enc(paymentPid)}/receipt?lang=${enc(language)}`),
  reminderSettings: () => request<ReminderSettings>('GET', '/billing/reminders'),
  saveReminderSettings: (settings) => done(request('PUT', '/billing/reminders', settings)),
  decideTransfer: decide,
  saveBankTransfer: notYet,
  saveClientTransfers: (on, code) => done(request('PUT', '/bank-transfers/switch', { on, code })),
  transferFile: (pid) => objectUrl(`${transfer(pid)}/file`),

  balances: () => request<BalanceSummary[]>('GET', '/balances'),
  clientBalance: (clientPid, range) => request<ClientBalance>('GET', `/balances/${enc(clientPid)}?${rangeQuery(range ?? {})}`),
  balanceDeposits: () => request<BalanceDeposit[]>('GET', '/bank-transfers/deposits'),
  decideDeposit: decide,
  changeBalance: (clientPid, change, key) => done(request('POST', `/balances/${enc(clientPid)}/changes`, change, key)),

  rateHolds: () => request<RateHold[]>('GET', '/exchange-rates/holds'),
  confirmRateHold: (pid, code) => done(request('POST', `/exchange-rates/holds/${enc(pid)}/confirm`, { code })),
  rejectRateHold: (pid, reason, code) => done(request('POST', `/exchange-rates/holds/${enc(pid)}/reject`, { reason, code })),

  gatewayReversals: () => request<GatewayReversal[]>('GET', '/gateway-payments/reversals'),
  previewTakeBack: (pid) => request<TakeBackPreview>('GET', `/gateway-payments/reversals/${enc(pid)}/preview`),
  takeBack: (pid, { take, balance, bills }, note, code) =>
    done(request('POST', `/gateway-payments/reversals/${enc(pid)}/take-back`, { take, balance, bills: bills.map((bill) => bill.pid), note, code })),
  closeReversal: (pid, reason, code) => done(request('POST', `/gateway-payments/reversals/${enc(pid)}/close`, { reason, code })),

  uncreditedPayments: () => request<UncreditedPayment[]>('GET', '/gateway-payments/uncredited'),
  creditPayment: (pid, note, code) => done(request('POST', `/gateway-payments/${enc(pid)}/credit`, { note, code })),
  markPaymentRefunded: (pid, refund, code) => done(request('POST', `/gateway-payments/${enc(pid)}/refunded`, { refund, code })),
}
