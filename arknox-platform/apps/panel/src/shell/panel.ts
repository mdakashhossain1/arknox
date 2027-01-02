import { createContext, useContext } from 'react'
import type { ApiKey, Organization, User } from '../api'
import { m } from '../paraglide/messages'

export type Keys = { org: string; data?: ApiKey[]; error?: string }
export type NotifyType = 'info' | 'success' | 'error' | 'warning'

export type Panel = {
  user: User
  setUser: (user: User) => void
  /** The profile photo as an object URL, `null` when there is none or it is loading. */
  avatarUrl: string | null
  /** Loads the profile photo again, after a new one is saved. */
  reloadAvatar: () => void
  signOut: (everywhere?: boolean) => Promise<void>
  organizations: Organization[]
  setOrganizations: (organizations: Organization[]) => void
  refreshOrganizations: () => Promise<void>
  current: Organization | undefined
  keys: Keys | undefined
  reloadKeys: () => Promise<void>
  openFind: () => void
  guardFind: (ask: (() => void) | null) => void
  openAllTools: () => void
  openNewOrganization: () => void
  notify: (message: string, type?: NotifyType) => void
}

export const PanelContext = createContext<Panel | null>(null)

export function usePanel() {
  return useContext(PanelContext)!
}

export const canManage = (organization: Organization) => organization.role !== 'member'

export const managedPid = (organization: Organization | undefined) =>
  organization && canManage(organization) ? organization.pid : undefined

export const roleLabel = {
  owner: () => m.role_owner(),
  admin: () => m.role_admin(),
  member: () => m.role_member(),
}
