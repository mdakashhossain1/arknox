import {
  Add01Icon,
  ArrowDown01Icon,
  CloudServerIcon,
  Invoice01Icon,
  KanbanIcon,
  SecurityCheckIcon,
  RepeatIcon,
  Settings01Icon,
  ShoppingBag02Icon,
  UserGroupIcon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useNavigate } from 'react-router'
import {
  Menu,
  MenuGroup,
  MenuGroupLabel,
  MenuItem,
  MenuPopup,
  MenuRadioGroup,
  MenuRadioItem,
  MenuSeparator,
  MenuTrigger,
} from '@/components/ui/menu'
import { m } from '../paraglide/messages'
import { canManage, roleLabel, usePanel } from './panel'

/** What an owner or admin opens from here, in the order Find lists it. */
const places = [
  { path: 'projects', icon: KanbanIcon, label: m.menu_projects },
  { path: 'services', icon: RepeatIcon, label: m.menu_services },
  { path: 'store', icon: ShoppingBag02Icon, label: m.menu_store },
  { path: 'hosting', icon: CloudServerIcon, label: m.menu_hosting },
  { path: 'identity', icon: SecurityCheckIcon, label: m.menu_identity },
  { path: 'balance', icon: Wallet01Icon, label: m.menu_balance },
  { path: 'payments', icon: Invoice01Icon, label: m.menu_payments },
]

export function OrganizationSwitcher() {
  const { organizations, current, openNewOrganization } = usePanel()
  const navigate = useNavigate()
  const name = current?.name ?? m.organization_none()

  return (
    <Menu>
      <MenuTrigger
        aria-label={m.organization_switch({ name })}
        className="flex min-h-9 min-w-20 max-w-64 cursor-pointer items-center gap-1.5 rounded-lg px-2 font-semibold outline-none transition-colors hover:bg-stage focus-visible:ring-2 focus-visible:ring-ring data-popup-open:bg-stage"
      >
        <bdi className="truncate">{name}</bdi>
        <HugeiconsIcon icon={ArrowDown01Icon} className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
      </MenuTrigger>
      <MenuPopup align="start" className="w-72 max-w-[calc(100vw-2rem)]">
        <MenuGroup>
          <MenuGroupLabel>{m.organizations()}</MenuGroupLabel>
          <MenuRadioGroup value={current?.pid ?? ''} onValueChange={(pid) => navigate(`/o/${pid}`)}>
            {organizations.map((organization) => (
              <MenuRadioItem key={organization.pid} value={organization.pid} closeOnClick className="py-1.5">
                <span className="flex min-w-0 flex-col">
                  <span className="truncate font-semibold">
                    <bdi>{organization.name}</bdi>
                  </span>
                  <span className="text-xs text-muted-foreground">{roleLabel[organization.role]()}</span>
                </span>
              </MenuRadioItem>
            ))}
          </MenuRadioGroup>
        </MenuGroup>
        <MenuSeparator />
        {current &&
          canManage(current) &&
          places.map(({ path, icon, label }) => (
            <MenuItem key={path} onClick={() => navigate(`/o/${current.pid}/${path}`)}>
              <HugeiconsIcon icon={icon} aria-hidden="true" />
              {label()}
            </MenuItem>
          ))}
        {current && (
          <MenuItem onClick={() => navigate(`/o/${current.pid}/members`)}>
            <HugeiconsIcon icon={UserGroupIcon} aria-hidden="true" />
            {m.members()}
          </MenuItem>
        )}
        {current && (
          <MenuItem onClick={() => navigate(`/o/${current.pid}/settings`)}>
            <HugeiconsIcon icon={Settings01Icon} aria-hidden="true" />
            {m.organization_settings()}
          </MenuItem>
        )}
        <MenuItem onClick={openNewOrganization}>
          <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
          {m.organization_new()}
        </MenuItem>
      </MenuPopup>
    </Menu>
  )
}
