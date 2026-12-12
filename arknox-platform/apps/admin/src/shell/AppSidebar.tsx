import { SecurityCheckIcon } from '@hugeicons/core-free-icons'
import { Link, useLocation } from 'react-router'
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from '@/components/ui/sidebar'
import { Mark, StaffBadge } from '../components/Brand'
import { Icon } from '../components/Icon'
import { m } from '../paraglide/messages'
import { useStaff } from '../session'
import { pages, planned } from './nav'

const item =
  'h-9 gap-3 text-[0.9375rem] hover:bg-sidebar-accent/60 data-[active=true]:bg-sidebar-accent data-[active=true]:[&>svg]:text-sidebar-ring'

export function AppSidebar() {
  const staff = useStaff()
  const { pathname } = useLocation()
  const { setOpenMobile } = useSidebar()
  const active = (to: string) => (to === '/' ? pathname === '/' : pathname === to || pathname.startsWith(`${to}/`))

  return (
    <Sidebar variant="inset" collapsible="icon">
      <SidebarHeader className="h-14 justify-center">
        <Link to="/" className="flex items-center gap-2.5 rounded-lg group-data-[collapsible=icon]:justify-center" onClick={() => setOpenMobile(false)}>
          <Mark />
          <span className="flex min-w-0 items-center gap-2 group-data-[collapsible=icon]:hidden">
            <span className="font-bold text-lg text-white tracking-tight" translate="no">
              Arknox
            </span>
            <StaffBadge className="border-sidebar-ring/50 bg-sidebar-ring/10 text-sidebar-ring dark:bg-sidebar-ring/10" />
          </span>
        </Link>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel className="text-sidebar-foreground/55">{m.nav_group_manage()}</SidebarGroupLabel>
          <SidebarGroupContent>
            <SidebarMenu className="gap-1">
              {pages(staff.role).map((page) => (
                <SidebarMenuItem key={page.to}>
                  <SidebarMenuButton
                    className={item}
                    isActive={active(page.to)}
                    tooltip={page.label()}
                    render={<Link to={page.to} aria-current={active(page.to) ? 'page' : undefined} onClick={() => setOpenMobile(false)} />}
                  >
                    <Icon icon={page.icon} className="size-4.5!" />
                    <span>{page.label()}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
        <SidebarGroup>
          <SidebarGroupLabel className="text-sidebar-foreground/55">{m.nav_group_planned()}</SidebarGroupLabel>
          <SidebarGroupContent>
            <SidebarMenu className="gap-0.5">
              {planned.map((page) => (
                <SidebarMenuItem key={page.label()}>
                  <SidebarMenuButton
                    className="h-8 cursor-default gap-3 text-sidebar-foreground/50 aria-disabled:opacity-100 hover:bg-transparent hover:text-sidebar-foreground/50 active:bg-transparent active:text-sidebar-foreground/50"
                    tooltip={`${page.label()} · ${m.nav_group_planned()}`}
                    render={<span aria-disabled="true" />}
                  >
                    <Icon icon={page.icon} className="size-4.5!" />
                    <span>{page.label()}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter className="group-data-[collapsible=icon]:hidden">
        <p className="flex items-center gap-2 px-2 py-1 text-sidebar-foreground/60 text-xs">
          <Icon icon={SecurityCheckIcon} className="size-4 shrink-0" />
          {m.staff_only_note()}
        </p>
      </SidebarFooter>
    </Sidebar>
  )
}
