import {
  Audit01Icon,
  Briefcase01Icon,
  CloudServerIcon,
  Folder01Icon,
  Home01Icon,
  Mail01Icon,
  Invoice01Icon,
  Money03Icon,
  News01Icon,
  RepeatIcon,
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
  { to: '/clients', label: m.nav_clients, icon: UserGroupIcon },
  ...(can(role, 'billing')
    ? [
        { to: '/sales', label: m.nav_sales, icon: Money03Icon },
        { to: '/projects', label: m.nav_projects, icon: Folder01Icon },
        { to: '/services', label: m.nav_services, icon: RepeatIcon },
        { to: '/billing', label: m.nav_billing, icon: Invoice01Icon },
        { to: '/store', label: m.nav_store, icon: Store01Icon },
        { to: '/hosting', label: m.nav_hosting, icon: CloudServerIcon },
      ]
    : []),
  ...(can(role, 'support_actions') ? [{ to: '/messages', label: m.nav_messages, icon: Mail01Icon }] : []),
  ...(can(role, 'manage_staff') ? [{ to: '/staff', label: m.nav_staff, icon: UserShield01Icon }] : []),
  ...(can(role, 'manage_content') ? [{ to: '/content', label: m.nav_content, icon: News01Icon }] : []),
  { to: '/audit', label: m.nav_audit, icon: Audit01Icon },
  ...(can(role, 'manage_settings')
    ? [
        { to: '/operations', label: m.nav_operations, icon: ServerStack01Icon },
        { to: '/settings', label: m.nav_settings, icon: Settings01Icon },
      ]
    : []),
]

export const planned = [
  { label: m.nav_hr, icon: Briefcase01Icon },
]
