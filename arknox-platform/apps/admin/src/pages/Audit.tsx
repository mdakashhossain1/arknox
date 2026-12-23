import { Audit01Icon, FilterHorizontalIcon, Search01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardFrameFooter } from '@/components/ui/card'
import {
  Drawer,
  DrawerClose,
  DrawerFooter,
  DrawerHeader,
  DrawerPanel,
  DrawerPopup,
  DrawerTitle,
  DrawerTrigger,
} from '@/components/ui/drawer'
import { toastManager } from '@/components/ui/toast'
import { EventTable } from '../components/EventTable'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { usePageTitle } from '../usePageTitle'
import { EmptyState, LoadFailure } from '../components/states'
import { api, auditActions, type AuditEvent, type AuditQuery, type Staff } from '../data'
import { formatNumber } from '../format'
import { errorText } from '../labels'
import { m } from '../paraglide/messages'
import { can, permissions } from '../permissions'
import { useStaff } from '../session'
import { errorCode, useLoad } from '../useLoad'
import { AuditFilters, type Filters } from './AuditFilters'

const loadStaff = () => api.staff().catch((): Staff[] => [])

/** A day from the address; anything else is left out. */
const dayOf = (value: string | null) =>
  value && /^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(`${value}T00:00:00`)) ? value : ''

export function Audit() {
  usePageTitle(m.nav_audit())
  const me = useStaff()
  const everyone = permissions.find((permission) => permission.id === 'audit')!.roles[me.role] === 'all'
  const [params, setParams] = useSearchParams()
  const filters: Filters = {
    actor: params.get('who') ?? '',
    action: params.get('action') ?? '',
    organization: params.get('organization') ?? '',
    from: dayOf(params.get('from')),
    to: dayOf(params.get('to')),
  }
  const active = Object.values(filters).filter(Boolean).length

  const query: AuditQuery = {
    actor: everyone ? filters.actor || undefined : me.pid,
    action: auditActions.find((value) => value === filters.action),
    organization: filters.organization || undefined,
    from: filters.from ? new Date(`${filters.from}T00:00:00`).toISOString() : undefined,
    to: filters.from ? new Date(`${filters.to || filters.from}T23:59:59.999`).toISOString() : undefined,
  }
  const key = JSON.stringify(query)
  const first = useLoad(() => api.audit(query), key)
  const staff = useLoad(can(me.role, 'manage_staff') ? loadStaff : async () => [], 'staff')
  const [more, setMore] = useState<{ key: string; items: AuditEvent[]; next?: string }>()
  const [loadingMore, setLoadingMore] = useState(false)

  const extra = more?.key === key ? more : undefined
  const events = first.loading ? undefined : first.data && [...first.data.items, ...(extra?.items ?? [])]
  const next = extra ? extra.next : first.data?.next

  async function loadMore() {
    setLoadingMore(true)
    try {
      const page = await api.audit({ ...query, cursor: next })
      setMore({ key, items: [...(extra?.items ?? []), ...page.items], next: page.next })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setLoadingMore(false)
  }

  function change(changes: Partial<Filters>) {
    setParams(
      (current) => {
        const updated = new URLSearchParams(current)
        for (const [name, value] of Object.entries(changes)) {
          const param = name === 'actor' ? 'who' : name
          if (value) updated.set(param, value)
          else updated.delete(param)
        }
        return updated
      },
      { replace: true },
    )
  }

  const clear = () => change({ actor: '', action: '', organization: '', from: '', to: '' })
  const props = { filters, staff: staff.data ?? [], everyone, onChange: change }

  return (
    <>
      <PageHeader title={m.nav_audit()} description={everyone ? m.audit_description() : m.audit_description_own()} />
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center gap-2 max-md:hidden">
          <AuditFilters {...props} />
          {!!active && (
            <Button variant="ghost" onClick={clear}>
              {m.clear_filters()}
            </Button>
          )}
        </div>
        <div className="flex gap-2 md:hidden">
          <Drawer>
            <DrawerTrigger render={<Button variant="outline" className="bg-card" />}>
              <Icon icon={FilterHorizontalIcon} />
              {m.filters()}
              {!!active && <Badge size="sm">{formatNumber(active)}</Badge>}
            </DrawerTrigger>
            <DrawerPopup showBar>
              <DrawerHeader>
                <DrawerTitle>{m.filters()}</DrawerTitle>
              </DrawerHeader>
              <DrawerPanel className="flex flex-col gap-3">
                <AuditFilters {...props} stacked />
              </DrawerPanel>
              <DrawerFooter>
                <Button variant="ghost" onClick={clear}>
                  {m.clear_filters()}
                </Button>
                <DrawerClose render={<Button />}>{m.show_results()}</DrawerClose>
              </DrawerFooter>
            </DrawerPopup>
          </Drawer>
        </div>
        <EventTable
          label={m.nav_audit()}
          showOrganization
          linkOrganization={false}
          events={events}
          failure={first.error && <LoadFailure error={first.error} onRetry={first.reload} />}
          empty={
            active ? (
              <EmptyState icon={Search01Icon} title={m.no_match()} description={m.no_match_hint()}>
                <Button variant="outline" onClick={clear}>
                  {m.clear_filters()}
                </Button>
              </EmptyState>
            ) : (
              <EmptyState icon={Audit01Icon} title={m.audit_empty()} />
            )
          }
          footer={
            events && (
              <CardFrameFooter className="flex flex-wrap items-center justify-between gap-2 px-4 py-2">
                <p className="text-muted-foreground text-sm" aria-live="polite">
                  {m.showing_events({ count: formatNumber(events.length) })}
                </p>
                {next && (
                  <Button variant="outline" size="sm" loading={loadingMore} onClick={() => void loadMore()}>
                    {m.load_more()}
                  </Button>
                )}
              </CardFrameFooter>
            )
          }
        />
      </div>
    </>
  )
}
