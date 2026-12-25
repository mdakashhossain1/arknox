import { useEffect } from 'react'
import { useLocation, useNavigate } from 'react-router'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { PageHeader } from '../components/PageHeader'
import { activityApi, api } from '../data'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { RangePicker } from '../range/RangePicker'
import { RANGE_PRESETS } from '../range/resolveRange'
import { useScreenRange } from '../range/useScreenRange'
import { useStaff } from '../session'
import { useLoad } from '../useLoad'
import { useNow } from '../useNow'
import { usePageTitle } from '../usePageTitle'
import { useTabInView } from '../useTabInView'
import { ActivityTab } from './audit/ActivityTab'
import { AuditDataContext } from './audit/auditData'
import { Banners } from './audit/Banners'
import { isBusy, needsAttention } from './audit/months'
import { RetentionTab } from './audit/RetentionTab'
import { SecurityTab } from './audit/SecurityTab'
import { NotFound } from './NotFound'

const tabs = ['security', 'activity', 'retention'] as const
type Tab = (typeof tabs)[number]

const tabLabel: Record<Tab, () => string> = {
  security: m.audit_tab_security,
  activity: m.audit_tab_activity,
  retention: m.audit_tab_retention,
}

const tabPath: Record<Tab, string> = { security: '/audit', activity: '/audit/activity', retention: '/audit/retention' }

/** The range of the address, so the other tab shows the same days. */
function carriedRange(search: string) {
  const current = new URLSearchParams(search)
  const carried = new URLSearchParams()
  for (const key of ['range', 'from', 'to']) {
    const value = current.get(key)
    if (value) carried.set(key, value)
  }
  return carried.toString()
}

/** How often a running archive or deletion is looked at again. */
const POLL_MS = 5000

export function Audit() {
  usePageTitle(m.nav_audit())
  const staff = useStaff()
  const navigate = useNavigate()
  const location = useLocation()
  const owner = can(staff.role, 'view_activity')
  const segment = location.pathname.replace(/^\/audit\/?/, '').replace(/\/$/, '')
  const tab: Tab | undefined = segment === '' ? 'security' : tabs.find((value) => value === segment && value !== 'security')
  const tabBar = useTabInView(tab ?? '')
  const range = useScreenRange({ screen: 'audit', defaultPreset: 'all_time', allowed: RANGE_PRESETS })

  const months = useLoad(owner ? activityApi.months : async () => [], `activity-months:${owner}`)
  const health = useLoad(owner ? () => api.jobsSummary().then((summary) => summary.activity ?? null, () => null) : async () => null, `activity-health:${owner}`)
  const now = useNow()
  const busy = !!months.data?.some(isBusy)
  const { reload } = months

  useEffect(() => {
    if (!busy) return
    const timer = setInterval(reload, POLL_MS)
    return () => clearInterval(timer)
  }, [busy, reload])

  if (!tab || (tab !== 'security' && !owner)) return <NotFound />

  const attention = !!months.data?.some((month) => needsAttention(month, now)) || (health.data?.writeFailures ?? 0) > 0

  return (
    <AuditDataContext.Provider value={{ months, health: health.loading && !health.data ? undefined : (health.data ?? null), now }}>
      <PageHeader title={m.nav_audit()} description={owner ? m.audit_description() : m.audit_description_own()}>
        {range.ready && tab !== 'retention' && <RangePicker state={range} />}
      </PageHeader>
      {owner && (
        <Tabs value={tab} onValueChange={(value) => void navigate({ pathname: tabPath[value as Tab], search: carriedRange(location.search) })} className="gap-4">
          <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
            <TabsList variant="underline" aria-label={m.audit_tabs_label()}>
              {tabs.map((value) => (
                <TabsTab key={value} value={value}>
                  {tabLabel[value]()}
                  {value === 'retention' && attention && (
                    <>
                      <span aria-hidden="true" className="size-2 rounded-full bg-destructive" />
                      <span className="sr-only">{m.audit_tab_attention()}</span>
                    </>
                  )}
                </TabsTab>
              ))}
            </TabsList>
          </div>
        </Tabs>
      )}
      {tab === 'security' && <SecurityTab banners={owner && <Banners only="not_recording" />} range={range} />}
      {tab === 'activity' && <ActivityTab range={range} />}
      {tab === 'retention' && <RetentionTab />}
    </AuditDataContext.Provider>
  )
}
