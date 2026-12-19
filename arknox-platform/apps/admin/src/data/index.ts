import { billingApi } from './billingApi'
import { mailApi } from './mailApi'
import { mockApi } from './mock'
import { salesApi } from './salesApi'
import { staffApi } from './staffApi'
import type { AdminApi } from './types'

// Staff, the home page, projects, billing, balances, mail settings, clients and their projects, leads and company are real;
// the rest is still sample data.
export const api: AdminApi = { ...mockApi, ...billingApi, ...staffApi, ...mailApi, ...salesApi }
export { onSessionLost } from './staffApi'
export * from './mail'
export * from './sales'
export * from './types'
