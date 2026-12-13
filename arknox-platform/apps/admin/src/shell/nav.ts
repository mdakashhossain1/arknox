import {
  Audit01Icon,
  Briefcase01Icon,
  CloudServerIcon,
  Folder01Icon,
  Home01Icon,
  Invoice01Icon,
  News01Icon,
  ServerStack01Icon,
  Settings01Icon,
  Store01Icon,
  UserGroupIcon,
  UserShield01Icon,
} from '@hugeicons/core-free-icons'
import type { StaffRole } from '../data'
import { m } from '../paraglide/messages'
import { can } from '../permissions'

export const pages = (role: StaffRole) => [
  { to: '/', label: m.nav_home, icon: Home01Icon },
  { to: '/customers', label: m.nav_customers, icon: UserGroupIcon },
  ...(can(role, 'billing')
    ? [
        { to: '/projects', label: m.nav_projects, icon: Folder01Icon },
        { to: '/billing', label: m.nav_billing, icon: Invoice01Icon },
        { to: '/hosting', label: m.nav_hosting, icon: CloudServerIcon },
      ]
    : []),
  ...(can(role, 'manage_staff') ? [{ to: '/staff', label: m.nav_staff, icon: UserShield01Icon }] : []),
  { to: '/audit', label: m.nav_audit, icon: Audit01Icon },
  ...(can(role, 'manage_settings') ? [{ to: '/settings', label: m.nav_settings, icon: Settings01Icon }] : []),
]

export const planned = [
  { label: m.nav_store, icon: Store01Icon },
  { label: m.nav_content, icon: News01Icon },
  { label: m.nav_operations, icon: ServerStack01Icon },
  { label: m.nav_hr, icon: Briefcase01Icon },
]
