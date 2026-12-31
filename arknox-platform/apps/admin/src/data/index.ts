import { accountsApi } from './accountsApi'
import { billingApi } from './billingApi'
import { contactApi } from './contactApi'
import { mailApi } from './mailApi'
import { mockApi } from './mock'
import { platformApi } from './platformApi'
import { opsApi } from './opsApi'
import { salesApi } from './salesApi'
import { staffApi } from './staffApi'
import type { AdminApi } from './types'

// Staff, the home page, projects, billing, balances, mail settings, clients with their projects and accounts, leads, quotations, company,
// the platform settings, payment settings and background jobs are real;
// the rest is still sample data.
export const api: AdminApi = { ...mockApi, ...billingApi, ...staffApi, ...mailApi, ...salesApi, ...accountsApi, ...platformApi, ...opsApi, ...contactApi }
export { onSessionLost } from './staffApi'
export * from './activity'
export * from './mail'
export * from './sales'
export * from './types'
