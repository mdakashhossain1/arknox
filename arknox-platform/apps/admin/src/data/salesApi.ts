import type { ClientSummary, Company, Registration, SalesApi, SalesClient, Uploading } from './sales'
import { ApiError, errorCodes, type BankTransfer, type Page, type ProjectApi } from './types'

// Clients, leads, company settings and the bank account come from the API. Quotations stay on
// sample data until the quotation backend exists, so they cannot use real clients or leads yet.

type Method = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE'

function failure(status: number, data: unknown): ApiError {
  const code = errorCodes.find((known) => known === (data as { error?: string } | undefined)?.error)
  if (code) return new ApiError(code)
  return new ApiError(status === 413 ? 'file_too_large' : 'network')
}

async function request<T>(method: Method, path: string, body?: object): Promise<T> {
  let response: Response
  try {
    response = await fetch(`/api/v1/admin${path}`, {
      method,
      headers: body && { 'Content-Type': 'application/json' },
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
function send(method: 'POST' | 'PUT', path: string, form: FormData, onProgress: Uploading): Promise<void> {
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
        resolve()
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
> &
  Pick<ProjectApi, 'saveBankTransfer'>

const lead = (pid: string) => `/leads/${encodeURIComponent(pid)}`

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
  saveBankTransfer: (input: BankTransfer, code) => done(request('PUT', '/settings/bank-transfer', { ...input, code })),
}
