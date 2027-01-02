import {
  Add01Icon,
  ArrowDown01Icon,
  Building06Icon,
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
import { Badge } from '@/components/ui/badge'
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
        className="flex h-8.5 min-w-16 max-w-60 cursor-pointer items-center gap-2 rounded-lg border border-transparent px-2 text-sm font-semibold outline-none transition-colors hover:border-border hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring data-popup-open:border-border data-popup-open:bg-muted/60"
      >
        <HugeiconsIcon icon={Building06Icon} className="size-4 shrink-0 text-muted-foreground max-sm:hidden" aria-hidden="true" />
        <bdi className="truncate">{name}</bdi>
        {current && (
          <Badge variant="secondary" size="sm" className="max-sm:hidden">
            {roleLabel[current.role]()}
          </Badge>
        )}
        <HugeiconsIcon icon={ArrowDown01Icon} className="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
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
