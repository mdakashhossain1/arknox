import { Add01Icon, ArrowDown01Icon, CloudServerIcon, Invoice01Icon, KanbanIcon, Settings01Icon, Wallet01Icon } from '@hugeicons/core-free-icons'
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

export function OrganizationSwitcher() {
  const { organizations, current, openNewOrganization } = usePanel()
  const navigate = useNavigate()
  const name = current?.name ?? m.organization_none()

  return (
    <Menu>
      <MenuTrigger
        aria-label={m.organization_switch({ name })}
        className="flex min-h-9 min-w-0 cursor-pointer items-center gap-1.5 rounded-lg px-2 font-semibold outline-none transition-colors hover:bg-stage focus-visible:ring-2 focus-visible:ring-ring data-popup-open:bg-stage"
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
        {current && canManage(current) && (
          <MenuItem onClick={() => navigate(`/o/${current.pid}/projects`)}>
            <HugeiconsIcon icon={KanbanIcon} aria-hidden="true" />
            {m.menu_projects()}
          </MenuItem>
        )}
        {current && canManage(current) && (
          <MenuItem onClick={() => navigate(`/o/${current.pid}/hosting`)}>
            <HugeiconsIcon icon={CloudServerIcon} aria-hidden="true" />
            {m.menu_hosting()}
          </MenuItem>
        )}
        {current && canManage(current) && (
          <MenuItem onClick={() => navigate(`/o/${current.pid}/balance`)}>
            <HugeiconsIcon icon={Wallet01Icon} aria-hidden="true" />
            {m.menu_balance()}
          </MenuItem>
        )}
        {current && canManage(current) && (
          <MenuItem onClick={() => navigate(`/o/${current.pid}/payments`)}>
            <HugeiconsIcon icon={Invoice01Icon} aria-hidden="true" />
            {m.menu_payments()}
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
