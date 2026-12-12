import { MoreHorizontalIcon } from '@hugeicons/core-free-icons'
import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Menu, MenuPopup, MenuTrigger } from '@/components/ui/menu'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

export function RowMenu({ name, children }: { name: string; children: ReactNode }) {
  return (
    <Menu>
      <MenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label={m.row_actions({ name })} />}>
        <Icon icon={MoreHorizontalIcon} />
      </MenuTrigger>
      <MenuPopup align="end" className="min-w-48">
        {children}
      </MenuPopup>
    </Menu>
  )
}
