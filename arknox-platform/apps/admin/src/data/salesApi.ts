import type { ClientSummary, Company, Quotation, Registration, SalesApi, SalesClient, Uploading } from './sales'
import { objectUrl, request, upload } from './staffApi'
import { ApiError, type BankTransfer, type Page, type ProjectApi } from './types'

// Clients, leads, quotations (with sending, view links and acceptance), company settings and
// the bank account come from the API.

const done = async (call: Promise<unknown>) => void (await call)
const query = (values: Record<string, string | number | boolean | undefined>) =>
  new URLSearchParams(Object.entries(values).flatMap(([key, value]) => (value === undefined || value === '' ? [] : [[key, String(value)]])))
const ignoreProgress: Uploading = () => {}

function registrationForm(input: Omit<Registration, 'pid' | 'file'> & { upload?: File }): FormData {
  const form = new FormData()
  form.set('name', input.name)
  form.set('number', input.number)
  form.set('from', input.from ?? '')
  form.set('until', input.until ?? '')
  form.set('nextAudit', input.nextAudit ?? '')
  form.set('show', String(input.show))
  if (input.upload) form.set('file', input.upload)
  return form
}

type SalesPart = Pick<
  SalesApi,
  | 'leads'
  | 'lead'
  | 'saveLead'
  | 'setLeadStatus'
  | 'saveRequirements'
  | 'addLeadFile'
  | 'removeLeadFile'
  | 'salesClients'
  | 'clientOptions'
  | 'salesClient'
  | 'findClient'
  | 'saveSalesClient'
  | 'company'
  | 'saveCompanyDetails'
  | 'saveLogo'
  | 'saveRegistration'
  | 'removeRegistration'
  | 'saveSignature'
  | 'saveDefaultTerms'
  | 'saveBankOnDocuments'
  | 'saveBankForClients'
  | 'bankTransfer'
  | 'salesDefaults'
  | 'quotations'
  | 'quotation'
  | 'saveQuotation'
  | 'duplicateQuotation'
  | 'newVersion'
  | 'issueQuotation'
  | 'withdrawQuotation'
  | 'buildPreview'
  | 'sendQuotation'
  | 'resendQuotation'
  | 'revokeViewLink'
  | 'createViewLink'
  | 'recordAcceptance'
> &
  Pick<ProjectApi, 'saveBankTransfer'>

const lead = (pid: string) => `/leads/${encodeURIComponent(pid)}`
const quotation = (pid: string, rest = '') => `/quotations/${encodeURIComponent(pid)}${rest}`

/** An issued version's PDF, as a download. */
export const versionPdfUrl = (pid: string, version: number) => `/api/v1/admin${quotation(pid, `/versions/${version}/pdf`)}`

export const salesApi: SalesPart = {
  leads: (input) =>
    request(
      'GET',
      `/leads?${query({ tab: input.view, source: input.source, q: input.search.trim(), page: input.page, pageSize: input.pageSize })}`,
    ),
  lead: (pid) => request('GET', lead(pid)),
  saveLead: async ({ pid, ...details }) => {
    if (pid) {
      await request('PATCH', lead(pid), { details })
      return pid
    }
    return (await request<{ pid: string }>('POST', '/leads', details)).pid
  },
  setLeadStatus: (pid, status, reason) => done(request('PATCH', lead(pid), { status, lostReason: reason })),
  saveRequirements: (pid, requirements) => done(request('PATCH', lead(pid), { requirements })),
  addLeadFile: (pid, file, onProgress) => {
    const form = new FormData()
    form.set('file', file)
    return upload('POST', `${lead(pid)}/files`, form, onProgress)
  },
  removeLeadFile: (pid, filePid) => done(request('DELETE', `${lead(pid)}/files/${encodeURIComponent(filePid)}`)),

  salesClients: (input) =>
    request(
      'GET',
      `/clients/list?${query({
        account: input.account,
        status: input.status,
        attention: input.attention,
        q: input.search.trim(),
        sort: input.sort,
        dir: input.descending ? 'desc' : 'asc',
        page: input.page,
        pageSize: input.pageSize,
      })}`,
    ),
  clientOptions: async () => {
    // The API answers at most 100 clients a page.
    const load = (page: number) =>
      request<Page<ClientSummary>>('GET', `/clients/list?${query({ sort: 'name', dir: 'asc', page, pageSize: 100 })}`)
    const first = await load(1)
    const clients = [...first.items]
    for (let page = 2; page <= Math.ceil(first.total / 100); page++) clients.push(...(await load(page)).items)
    return clients
  },
  salesClient: (pid) => request('GET', `/clients/${encodeURIComponent(pid)}`),
  findClient: async (email) => {
    try {
      return await request<SalesClient | null>('GET', `/clients/match?${query({ email })}`)
    } catch (error) {
      // An address only an unverified sign-up holds links to nobody; saving says why.
      if (error instanceof ApiError && error.code === 'email_unverified') return null
      throw error
    }
  },
  saveSalesClient: async ({ pid, ...input }) => {
    if (pid) {
      await request('PUT', `/clients/${encodeURIComponent(pid)}`, input)
      return pid
    }
    return (await request<{ pid: string }>('POST', '/clients', input)).pid
  },

  salesDefaults: () => request('GET', '/quotations/defaults'),
  quotations: (input) =>
    request(
      'GET',
      `/quotations?${query({
        // A client's page lists all of that client's quotations.
        view: input.clientPid ? undefined : input.view,
        client: input.clientPid,
        q: input.search.trim(),
        page: input.page,
        pageSize: input.pageSize,
      })}`,
    ),
  quotation: (pid) => request('GET', quotation(pid)),
  saveQuotation: ({ pid, revision, leadPid, document }, key = crypto.randomUUID()) =>
    pid
      ? request<Quotation>('PUT', quotation(pid, '/draft'), { revision, document })
      : request<Quotation>('POST', '/quotations', { leadPid, document }, key),
  duplicateQuotation: async (pid) => (await request<{ pid: string }>('POST', quotation(pid, '/duplicate'), {})).pid,
  newVersion: (pid) => done(request('POST', quotation(pid, '/versions'), {})),
  issueQuotation: (pid) => request('POST', quotation(pid, '/issue'), {}),
  withdrawQuotation: (pid) => done(request('POST', quotation(pid, '/withdraw'), {})),
  buildPreview: (pid) => objectUrl(quotation(pid, '/preview'), 'POST'),
  sendQuotation: (pid, input, key) =>
    done(
      request(
        'POST',
        quotation(pid, '/send'),
        { to: input.to, cc: input.copyTo, subject: input.subject, message: input.message, attach: input.attachPdf, linkExpiresOn: input.validUntil },
        // The dialog keeps one key while the request stays the same, so pressing Send again
        // after a lost answer sends nothing new.
        key ?? crypto.randomUUID(),
      ),
    ),
  resendQuotation: (pid, activityPid) => done(request('POST', quotation(pid, `/activity/${encodeURIComponent(activityPid)}/resend`), {})),
  revokeViewLink: (pid) => done(request('DELETE', quotation(pid, '/link'))),
  createViewLink: (pid) => request('POST', quotation(pid, '/link'), {}),
  recordAcceptance: async (pid, input) => {
    const form = new FormData()
    form.set('version', String(input.version))
    form.set('date', input.date)
    form.set('method', input.how)
    form.set('reference', input.reference)
    form.set('note', input.note)
    form.set('projectName', input.projectName)
    if (input.proof) form.set('file', input.proof)
    const created = await upload<{ projectPid: string }>('POST', quotation(pid, '/acceptance'), form, ignoreProgress)
    return created.projectPid
  },

  company: () => request<Company>('GET', '/settings/company'),
  saveCompanyDetails: (details, code) => done(request('PUT', '/settings/company', { details, code })),
  saveLogo: (file, onProgress) => {
    const form = new FormData()
    form.set('file', file)
    return upload('PUT', '/settings/company/logo', form, onProgress)
  },
  saveRegistration: ({ pid, ...input }, onProgress) =>
    pid
      ? upload('PUT', `/settings/certificates/${encodeURIComponent(pid)}`, registrationForm(input), onProgress)
      : upload('POST', '/settings/certificates', registrationForm(input), onProgress),
  removeRegistration: (pid) => done(request('DELETE', `/settings/certificates/${encodeURIComponent(pid)}`)),
  saveSignature: ({ upload: image, remove, ...input }, code) => {
    const form = new FormData()
    form.set('name', input.name)
    form.set('role', input.role)
    form.set('show', String(input.show))
    form.set('remove', String(!!remove))
    form.set('code', code)
    if (image) form.set('file', image)
    return upload('PUT', '/settings/company/signature', form, ignoreProgress)
  },
  saveDefaultTerms: (terms) => done(request('PUT', '/settings/company/terms', { terms })),
  saveBankOnDocuments: (show, code) => done(request('PATCH', '/settings/bank-transfer', { show, code })),
  saveBankForClients: (show, code) => done(request('PATCH', '/settings/bank-transfer/clients', { show, code })),
  bankTransfer: () => request('GET', '/settings/bank-transfer'),
  saveBankTransfer: (input: BankTransfer, code) => done(request('PUT', '/settings/bank-transfer', { ...input, code })),
}
