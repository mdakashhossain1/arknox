import { billingApi } from './billingApi'
import { mockApi } from './mock'
import { staffApi } from './staffApi'
import type { AdminApi } from './types'

// Staff, projects, billing and balances are real; the rest is still sample data.
export const api: AdminApi = { ...mockApi, ...billingApi, ...staffApi }
export { onSessionLost } from './staffApi'
export * from './mail'
export * from './sales'
export * from './types'
