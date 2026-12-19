import { request } from './staffApi'
import type { AccountApi, AuditEvent, OrganizationDetail } from './types'

const client = (pid: string) => `/clients/${encodeURIComponent(pid)}`
const done = async (call: Promise<unknown>) => void (await call)

export const accountsApi: AccountApi = {
  organization: (pid) => request<OrganizationDetail>('GET', `${client(pid)}/account`),
  organizationActivity: (pid, scope) => request<AuditEvent[]>('GET', `${client(pid)}/activity?scope=${scope}`),
  suspend: (pid, reason) => done(request('POST', `${client(pid)}/suspend`, { reason })),
  unsuspend: (pid, reason) => done(request('POST', `${client(pid)}/unsuspend`, { reason })),
  revokeKey: (organizationPid, keyPid, reason) =>
    done(request('POST', `${client(organizationPid)}/keys/${encodeURIComponent(keyPid)}/revoke`, { reason })),
  resendVerification: (organizationPid, memberPid, reason) =>
    done(request('POST', `${client(organizationPid)}/members/${encodeURIComponent(memberPid)}/verification`, { reason })),
  sendPasswordReset: (organizationPid, memberPid, reason) =>
    done(request('POST', `${client(organizationPid)}/members/${encodeURIComponent(memberPid)}/password-reset`, { reason })),
}
