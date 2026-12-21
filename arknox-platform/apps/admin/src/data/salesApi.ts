import type { ClientSummary, Company, Quotation, Registration, SalesApi, SalesClient, Uploading } from './sales'
import { ApiError, errorCodes, type BankTransfer, type Page, type ProjectApi } from './types'

// Clients, leads, quotations (with sending, view links and acceptance), company settings and
// the bank account come from the API.

type Method = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE'

type Failure = { error?: string; errors?: { reference?: string; missing?: string[]; characters?: string[] } }

/** The API's names for a few codes the screens know by another name. */
const renamed: Record<string, string> = { pdf_failed: 'build_failed', pdf_busy: 'build_failed', over_total: 'over_schedule' }

function failure(status: number, data: unknown): ApiError {
  const body = data as Failure | undefined
  const name = body?.error && (renamed[body.error] ?? body.error)
  const code = errorCodes.find((known) => known === name)
  const detail = body?.errors?.reference ?? body?.errors?.missing?.join(', ') ?? body?.errors?.characters?.join(' ')
  if (code) return new ApiError(code, detail)
  return new ApiError(status === 413 ? 'file_too_large' : 'network')
}

/** A PDF as an object URL, for showing it in the page. */
async function pdf(path: string): Promise<string> {
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`, { method: 'POST' })
  } catch {
    throw new ApiError('network')
  }
  if (!response.ok) throw failure(response.status, await response.json().catch(() => undefined))
  return URL.createObjectURL(await response.blob())
}

async function request<T>(method: Method, path: string, body?: object, headers?: Record<string, string>): Promise<T> {
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`, {
      method,
      headers: body && { 'Content-Type': 'application/json', ...headers },
      body: body && JSON.stringify(body),
    })
  } catch {
    throw new ApiError('network')
  }
  const data = await response.json().catch(() => undefined)
  if (response.ok && data !== undefined) return data as T
  throw failure(response.status, data)
}

/** A multipart upload with progress, which `fetch` cannot report. */
function send<T = void>(method: 'POST' | 'PUT', path: string, form: FormData, onProgress: Uploading): Promise<T> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open(method, `/api/v1/admin${path}`)
    xhr.responseType = 'json'
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) onProgress(Math.min(99, Math.round((event.loaded / event.total) * 100)))
    }
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        onProgress(100)
        resolve(xhr.response as T)
      } else {
        reject(failure(xhr.status, xhr.response))
      }
    }
    xhr.onerror = () => reject(new ApiError('network'))
    xhr.send(form)
  })
}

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
    return send('POST', `${lead(pid)}/files`, form, onProgress)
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
  clientOptions: async () =>
    (await request<Page<ClientSummary>>('GET', `/clients/list?${query({ sort: 'name', dir: 'asc', page: 1, pageSize: 100 })}`)).items,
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
  saveQuotation: ({ pid, revision, leadPid, document }) =>
    pid
      ? request<Quotation>('PUT', quotation(pid, '/draft'), { revision, document })
      : request<Quotation>('POST', '/quotations', { leadPid, document }),
  duplicateQuotation: async (pid) => (await request<{ pid: string }>('POST', quotation(pid, '/duplicate'), {})).pid,
  newVersion: (pid) => done(request('POST', quotation(pid, '/versions'), {})),
  issueQuotation: (pid) => request('POST', quotation(pid, '/issue'), {}),
  withdrawQuotation: (pid) => done(request('POST', quotation(pid, '/withdraw'), {})),
  buildPreview: (pid) => pdf(quotation(pid, '/preview')),
  sendQuotation: (pid, input, key) =>
    done(
      request(
        'POST',
        quotation(pid, '/send'),
        { to: input.to, cc: input.copyTo, subject: input.subject, message: input.message, attach: input.attachPdf, linkExpiresOn: input.validUntil },
        // The dialog keeps one key while the request stays the same, so pressing Send again
        // after a lost answer sends nothing new.
        { 'Idempotency-Key': key ?? crypto.randomUUID() },
      ),
    ),
  resendQuotation: (pid, activityPid) => done(request('POST', quotation(pid, `/activity/${encodeURIComponent(activityPid)}/resend`), {})),
  revokeViewLink: (pid) => done(request('DELETE', quotation(pid, '/link'))),
  createViewLink: (pid) => request('POST', quotation(pid, '/link'), {}),
  recordAcceptance: async (pid, input) => {
    const form = new FormData()
    form.set('date', input.date)
    form.set('method', input.how)
    form.set('reference', input.reference)
    form.set('note', input.note)
    form.set('projectName', input.projectName)
    if (input.proof) form.set('file', input.proof)
    const created = await send<{ projectPid: string }>('POST', quotation(pid, '/acceptance'), form, ignoreProgress)
    return created.projectPid
  },

  company: () => request<Company>('GET', '/settings/company'),
  saveCompanyDetails: (details, code) => done(request('PUT', '/settings/company', { details, code })),
  saveLogo: (file, onProgress) => {
    const form = new FormData()
    form.set('file', file)
    return send('PUT', '/settings/company/logo', form, onProgress)
  },
  saveRegistration: ({ pid, ...input }, onProgress) =>
    pid
      ? send('PUT', `/settings/certificates/${encodeURIComponent(pid)}`, registrationForm(input), onProgress)
      : send('POST', '/settings/certificates', registrationForm(input), onProgress),
  removeRegistration: (pid) => done(request('DELETE', `/settings/certificates/${encodeURIComponent(pid)}`)),
  saveSignature: ({ upload, remove, ...input }, code) => {
    const form = new FormData()
    form.set('name', input.name)
    form.set('role', input.role)
    form.set('show', String(input.show))
    form.set('remove', String(!!remove))
    form.set('code', code)
    if (upload) form.set('file', upload)
    return send('PUT', '/settings/company/signature', form, ignoreProgress)
  },
  saveDefaultTerms: (terms) => done(request('PUT', '/settings/company/terms', { terms })),
  saveBankOnDocuments: (show, code) => done(request('PATCH', '/settings/bank-transfer', { show, code })),
  saveBankForClients: (show, code) => done(request('PATCH', '/settings/bank-transfer/clients', { show, code })),
  bankTransfer: () => request('GET', '/settings/bank-transfer'),
  saveBankTransfer: (input: BankTransfer, code) => done(request('PUT', '/settings/bank-transfer', { ...input, code })),
}
