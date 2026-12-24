import { api, type Organization } from '../api'

export type Role = Organization['role']
export type Person = { pid: string; name: string; role: Role; you: boolean; email?: string }
export type Invitation = { pid: string; email: string; role: Role; ends_at: string; ended: boolean }
/** Addresses and invitations come only to owners and admins. */
export type Members = { members: Person[]; invitations?: Invitation[] }

export const membersPath = (org: string) => `/organizations/${encodeURIComponent(org)}/members`
export const invitationsPath = (org: string) => `/organizations/${encodeURIComponent(org)}/invitations`

export const loadMembers = (org: string) => api<Members>(membersPath(org))

/** Owners decide about everyone else, admins about members. */
export const mayDecideAbout = (own: Role, role: Role) => own === 'owner' || (own === 'admin' && role === 'member')
