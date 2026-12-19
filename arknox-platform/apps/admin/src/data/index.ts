import { mailApi } from './mailApi'
import { mockApi } from './mock'
import { salesApi } from './salesApi'
import { staffApi } from './staffApi'
import type { AdminApi } from './types'

export const api: AdminApi = { ...mockApi, ...staffApi, ...mailApi, ...salesApi }
export { onSessionLost } from './staffApi'
export * from './mail'
export * from './sales'
export * from './types'
