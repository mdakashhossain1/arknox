import { mockApi } from './mock'
import { staffApi } from './staffApi'
import type { AdminApi } from './types'

export const api: AdminApi = { ...mockApi, ...staffApi }
export { onSessionLost } from './staffApi'
export * from './mail'
export * from './sales'
export * from './types'
