import { MinusSignIcon, Tick02Icon } from '@hugeicons/core-free-icons'
import { Link, Navigate } from 'react-router'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Card, CardDescription, CardFrame, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { usePageTitle } from '../usePageTitle'
import { staffRoles, type StaffRole } from '../data'
import { permissionLabel, roleLabel } from '../labels'
import { m } from '../paraglide/messages'
import { can, permissions } from '../permissions'
import { useStaff } from '../session'

const roleHint = { owner: m.role_owner_hint, support: m.role_support_hint, finance: m.role_finance_hint }

function Grant({ value }: { value: 'yes' | 'no' | 'own' | 'all' }) {
  if (value === 'own' || value === 'all') return <span className="font-medium">{value === 'all' ? m.audit_all() : m.audit_own()}</span>
  return (
    <span className={value === 'yes' ? 'inline-flex text-success-foreground' : 'inline-flex text-muted-foreground/60'}>
      <Icon icon={value === 'yes' ? Tick02Icon : MinusSignIcon} className="size-5" />
      <span className="sr-only">{value === 'yes' ? m.allowed() : m.not_allowed()}</span>
    </span>
  )
}

const name = (id: (typeof permissions)[number]['id']) =>
  permissionLabel[id]()

export function Roles() {
  usePageTitle(m.roles_title())
  const me = useStaff()
  if (!can(me.role, 'manage_staff')) return <Navigate to="/" replace />

  return (
    <>
      <div className="flex flex-col gap-4">
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink render={<Link to="/staff" />}>{m.nav_staff()}</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage>{m.roles_title()}</BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
        <PageHeader title={m.roles_title()} description={m.roles_description()} />
      </div>
      <CardFrame className="max-md:hidden">
        <Table variant="card" aria-label={m.roles_title()} className="table-fixed">
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead className="w-2/5">{m.column_permission()}</TableHead>
              {staffRoles.map((role) => (
                <TableHead key={role} className="h-auto whitespace-normal py-3 text-center align-top">
                  <span className="block font-semibold text-foreground">{roleLabel[role]()}</span>
                  <span className="block font-normal text-muted-foreground text-xs">{roleHint[role]()}</span>
                </TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {permissions.map((permission) => (
              <TableRow key={permission.id}>
                <TableCell className="whitespace-normal py-3.5 font-medium">{name(permission.id)}</TableCell>
                {staffRoles.map((role) => (
                  <TableCell key={role} className="text-center">
                    <Grant value={permission.roles[role]} />
                  </TableCell>
                ))}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </CardFrame>
      <div className="flex flex-col gap-4 md:hidden">
        {staffRoles.map((role: StaffRole) => (
          <Card key={role}>
            <CardHeader>
              <CardTitle className="text-base" render={<h2 />}>
                {roleLabel[role]()}
              </CardTitle>
              <CardDescription>{roleHint[role]()}</CardDescription>
            </CardHeader>
            <CardPanel>
              <dl className="divide-y text-sm">
                {permissions.map((permission) => (
                  <div key={permission.id} className="flex items-center justify-between gap-4 py-2.5">
                    <dt>{name(permission.id)}</dt>
                    <dd>
                      <Grant value={permission.roles[role]} />
                    </dd>
                  </div>
                ))}
              </dl>
            </CardPanel>
          </Card>
        ))}
      </div>
    </>
  )
}
