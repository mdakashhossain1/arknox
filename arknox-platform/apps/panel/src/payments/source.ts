import { ApiError, api, apiFile, apiPage } from '../api'
import { m } from '../paraglide/messages'
import { projectTitle } from '../format'
import type { RangeParams } from '../range/describeRange'
import type { ResolvedRange } from '../range/resolveRange'

/** One row of the payment report; `amount` includes tax and is negative for a reversal. */
export type PaymentRow = {
  kind: 'payment' | 'reversal' | 'deposit'
  pid: string
  date: string
  projectPid?: string
  project?: string
  storeOrder?: string
  /** The receipt number, such as RCT-00042; a reversal and money added have none. */
  receipt?: string
  method: string
  reference?: string
  amount: number
  tax: number
  currency: string
  reversed: boolean
}

export type ReportFilter = RangeParams & { project?: string }

/** The file carries the days it covers, as the screen shows them. */
export const reportFileName = (range: ResolvedRange) => `payments_${range.from ?? 'all'}_${range.to}.csv`

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}`

export const paymentsSource = {
  report: async (orgPid: string, filter: ReportFilter = {}) => {
    const params = new URLSearchParams()
    for (const [key, value] of Object.entries(filter)) if (value) params.set(key, value)
    const query = params.size ? `?${params}` : ''
    const rows = await api<PaymentRow[]>(`${base(orgPid)}/payments${query}`)
    return rows.map((row) => (row.project ? { ...row, project: projectTitle(row.project, row.storeOrder) } : row))
  },
  /** Every row of the report for the file, page after page, through the endpoint that writes the activity log. */
  exportAll: async (orgPid: string, filter: ReportFilter = {}) => {
    const all: PaymentRow[] = []
    for (let page = 1; ; page++) {
      const params = new URLSearchParams({ page: String(page) })
      for (const [key, value] of Object.entries(filter)) if (value) params.set(key, value)
      const { rows, more } = await apiPage<PaymentRow>(`${base(orgPid)}/payments/export?${params}`)
      all.push(...rows)
      if (!more) break
      if (page >= 200) throw new ApiError(0, m.error_too_large())
    }
    return all.map((row) => (row.project ? { ...row, project: projectTitle(row.project, row.storeOrder) } : row))
  },
  /** A payment's receipt PDF; the server checks the person may read it. */
  receipt: (orgPid: string, projectPid: string, paymentPid: string) =>
    apiFile(`${base(orgPid)}/projects/${encodeURIComponent(projectPid)}/payments/${encodeURIComponent(paymentPid)}/receipt`),
}

/** One CSV field: quoted, with quotes doubled, and a leading formula sign neutralised. A plain number, such
 * as a reversal's negative amount, stays a number. */
function field(value: string) {
  const number = /^-?\d+(\.\d+)?$/.test(value)
  const safe = !number && /^[=+\-@\t\r]/.test(value) ? `'${value}` : value
  return `"${safe.replaceAll('"', '""')}"`
}

/** The report as CSV, with a byte order mark so spreadsheets read non-Latin text. */
export function toCsv(header: string[], rows: string[][]) {
  return `\uFEFF${[header, ...rows].map((row) => row.map(field).join(',')).join('\r\n')}\r\n`
}
