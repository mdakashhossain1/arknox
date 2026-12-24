import { request } from './staffApi'

export const activityEvents = [
  'bank_details_viewed',
  'data_exported',
  'receipt_downloaded',
  'file_downloaded',
  'client_data_viewed',
  'sign_in_new_device',
  'sign_in_new_country',
  'sign_in_failed_repeated',
  'code_failed_repeated',
  'access_denied_repeated',
] as const
export type ActivityEventName = (typeof activityEvents)[number]

export type ActivityActor = { pid: string; kind: 'staff' | 'customer'; name?: string; gone: boolean }
export type ActivityDevice = { browser: string; system: string }

export type ActivityEvent = {
  pid: string
  event: ActivityEventName
  count: number
  firstAt: string
  lastAt: string
  actor: ActivityActor
  organization?: { pid: string; name: string }
  subjectPid?: string
  network?: string
  country?: string
  device?: ActivityDevice
  overLimit: boolean
}

export const activityMarks = ['archived', 'running', 'failed', 'deleted', 'delete_incomplete', 'nothing'] as const
export type ActivityMarkName = (typeof activityMarks)[number]
export type ActivityMark = { month: string; mark: ActivityMarkName }

export type ActivityPage = { items: ActivityEvent[]; next?: string; months?: ActivityMark[] }

export type ActivityQuery = {
  event?: ActivityEventName
  actor?: string
  organization?: string
  from?: string
  to?: string
  cursor?: string
}

export const monthStatuses = ['none', 'running', 'copy_only', 'ready', 'failed', 'deleting', 'delete_incomplete', 'deleted'] as const
export type MonthStatus = (typeof monthStatuses)[number]

export type ArchiveFile = { version: number; archivedAt: string; size: number; sha256: string; rows: number }

export type ActivityMonth = {
  month: string
  status: MonthStatus
  pid?: string
  rowsHeld: number
  heldSize: number
  firstAt?: string
  lastAt?: string
  file?: ArchiveFile
  deletedAt?: string
  archiveOn?: string
  deletable: boolean
}

export type ActivitySettings = { keepDays: number; archiveKeepMonths: number | null; auditKeepYears: number | null; updatedAt: string }
export type ActivityRules = Pick<ActivitySettings, 'keepDays' | 'archiveKeepMonths' | 'auditKeepYears'>
export type DownloadLink = { url: string; expiresAt: string }

export const activityApi = {
  list: (query: ActivityQuery) => {
    const params = new URLSearchParams(Object.entries(query).filter((entry): entry is [string, string] => !!entry[1]))
    return request<ActivityPage>('GET', `/activity?${params}`)
  },
  months: async () => (await request<{ items: ActivityMonth[] }>('GET', '/activity/months')).items,
  settings: () => request<ActivitySettings>('GET', '/activity/settings'),
  saveSettings: async (rules: ActivityRules, code: string) => void (await request('PUT', '/activity/settings', { ...rules, code })),
  archive: async (month: string) => void (await request('POST', `/activity/months/${encodeURIComponent(month)}/archive`)),
  downloadLink: (pid: string, code: string) => request<DownloadLink>('POST', `/activity/archives/${encodeURIComponent(pid)}/link`, { code }),
  deleteMonths: async (months: string[], code: string) => void (await request('POST', '/activity/deletions', { months, code })),
}
