import { accountsApi } from './accountsApi'
import { billingApi } from './billingApi'
import { mailApi } from './mailApi'
import { mockApi } from './mock'
import { platformApi } from './platformApi'
import { salesApi } from './salesApi'
import { staffApi } from './staffApi'
import type { AdminApi } from './types'

// Staff, the home page, projects, billing, balances, mail settings, clients with their projects and accounts, leads, quotations, company and the platform settings are real;
// the rest is still sample data.
export const api: AdminApi = { ...mockApi, ...billingApi, ...staffApi, ...mailApi, ...salesApi, ...accountsApi, ...platformApi }
export { onSessionLost } from './staffApi'
export * from './mail'
export * from './sales'
export * from './types'
