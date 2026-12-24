import type { StaffRole } from './data'

export const permissions = [
  { id: 'view_customers', roles: { owner: 'yes', support: 'yes', finance: 'yes' } },
  { id: 'support_actions', roles: { owner: 'yes', support: 'yes', finance: 'no' } },
  { id: 'suspend', roles: { owner: 'yes', support: 'no', finance: 'no' } },
  { id: 'manage_staff', roles: { owner: 'yes', support: 'no', finance: 'no' } },
  { id: 'manage_settings', roles: { owner: 'yes', support: 'no', finance: 'no' } },
  { id: 'audit', roles: { owner: 'all', support: 'own', finance: 'own' } },
  { id: 'billing', roles: { owner: 'yes', support: 'no', finance: 'yes' } },
  { id: 'adjust_balance', roles: { owner: 'yes', support: 'no', finance: 'no' } },
  { id: 'manage_content', roles: { owner: 'yes', support: 'yes', finance: 'no' } },
  { id: 'view_activity', roles: { owner: 'yes', support: 'no', finance: 'no' } },
  { id: 'manage_logs', roles: { owner: 'yes', support: 'no', finance: 'no' } },
] as const

export type PermissionId = (typeof permissions)[number]['id']

export const can = (role: StaffRole, id: PermissionId) =>
  permissions.find((permission) => permission.id === id)!.roles[role] !== 'no'
