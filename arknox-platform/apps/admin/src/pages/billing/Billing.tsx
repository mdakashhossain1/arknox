import { useNavigate, useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { PageHeader } from '../../components/PageHeader'
import { LoadFailure } from '../../components/states'
import { api } from '../../data'
import { formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { rangeKey, rangeParams } from '../../range/describeRange'
import { RangePicker } from '../../range/RangePicker'
import { RANGE_PRESETS } from '../../range/resolveRange'
import { useScreenRange } from '../../range/useScreenRange'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { useTabInView } from '../../useTabInView'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { Balances } from './Balances'
import { BankTransferSettings } from './BankTransferSettings'
import { Due } from './Due'
import { History } from './History'
import { RateHolds } from './RateHolds'
import { ReminderSettings } from './ReminderSettings'
import { Reversals } from './Reversals'
import { billingTabs as tabs } from './tabs'
import { transferItems } from './transferItems'
import { Transfers } from './Transfers'
import { Uncredited } from './Uncredited'

const tabLabel = {
  due: m.billing_due,
  approvals: m.billing_approvals,
  balances: m.billing_balances,
  history: m.billing_history,
  settings: m.billing_settings,
}

/** The query of a tab, with the range of the address so it survives a change of tab. */
function tabQuery(tab: string, current: URLSearchParams) {
  const next = new URLSearchParams({ tab })
  for (const key of ['range', 'from', 'to']) {
    const value = current.get(key)
    if (value) next.set(key, value)
  }
  return next.toString()
}

export function Billing() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

function Page() {
  usePageTitle(m.nav_billing())
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const shown = tabs
  const tab = shown.find((value) => value === params.get('tab')) ?? 'due'
  const tabBar = useTabInView(tab)
  const range = useScreenRange({ screen: 'billing-history', defaultPreset: 'all_time', allowed: RANGE_PRESETS })
  const billing = useLoad(() => api.billing(rangeParams(range.range)), `billing:${rangeKey(range.range)}`)
  const deposits = useLoad(api.balanceDeposits, 'balance-deposits')
  const holds = useLoad(api.rateHolds, 'rate-holds')
  const uncredited = useLoad(api.uncreditedPayments, 'uncredited-payments')
  const reversals = useLoad(api.gatewayReversals, 'gateway-reversals')
  const { data } = billing
  const error = billing.error ?? deposits.error
  const transfers = data && deposits.data && transferItems(data.transfers, deposits.data)
  const reload = () => {
    billing.reload()
    deposits.reload()
    holds.reload()
    uncredited.reload()
    reversals.reload()
  }
  const count = {
    due: data?.due.filter((item) => item.overdue).length,
    approvals:
      transfers &&
      transfers.filter((item) => item.status === 'pending').length +
        (holds.data?.filter((hold) => hold.status === 'pending').length ?? 0) +
        (uncredited.data?.filter((payment) => payment.status === 'waiting').length ?? 0) +
        (reversals.data?.filter((reversal) => reversal.status === 'waiting').length ?? 0),
    balances: undefined,
    history: undefined,
    settings: undefined,
  }

  return (
    <>
      <PageHeader title={m.nav_billing()} description={m.billing_description()}>
        {range.ready && tab === 'history' && <RangePicker state={range} />}
      </PageHeader>
      <Tabs value={tab} onValueChange={(value) => void navigate(`/billing?${tabQuery(value as string, params)}`, { replace: true })} className="gap-4">
        <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {shown.map((value) => (
              <TabsTab key={value} value={value}>
                {tabLabel[value]()}
                {!!count[value] && (
                  <Badge size="sm" variant={value === 'due' ? 'error' : 'warning'}>
                    {formatNumber(count[value])}
                  </Badge>
                )}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        {shown.map((value) => (
          <TabsPanel key={value} value={value}>
            {error ? (
              <LoadFailure error={error} onRetry={reload} />
            ) : !data || !transfers ? (
              <Skeleton className="h-72 rounded-2xl" />
            ) : value === 'due' ? (
              <Due items={data.due} />
            ) : value === 'approvals' ? (
              <div className="flex flex-col gap-8">
                {holds.error ? (
                  <LoadFailure error={holds.error} onRetry={holds.reload} />
                ) : holds.data ? (
                  <RateHolds holds={holds.data} reload={holds.reload} />
                ) : (
                  <Skeleton className="h-40 rounded-2xl" />
                )}
                {uncredited.error ? (
                  <LoadFailure error={uncredited.error} onRetry={uncredited.reload} />
                ) : uncredited.data ? (
                  <Uncredited
                    payments={uncredited.data}
                    // A credit changes the balance and what the cards beside it say, and auto-pay may have paid
                    // what was due.
                    reload={reload}
                  />
                ) : (
                  <Skeleton className="h-40 rounded-2xl" />
                )}
                {reversals.error ? (
                  <LoadFailure error={reversals.error} onRetry={reversals.reload} />
                ) : reversals.data ? (
                  <Reversals
                    reversals={reversals.data}
                    // Taking money back changes the balance, and can leave bills owed again.
                    reload={reload}
                  />
                ) : (
                  <Skeleton className="h-40 rounded-2xl" />
                )}
                <Transfers transfers={transfers} reload={reload} />
              </div>
            ) : value === 'balances' ? (
              <Balances />
            ) : value === 'settings' ? (
              <div className="flex flex-col gap-8">
                <BankTransferSettings bankTransfer={data.bankTransfer} reload={billing.reload} />
                <ReminderSettings />
              </div>
            ) : (
              <History items={data.history} range={range} busy={billing.loading} />
            )}
          </TabsPanel>
        ))}
      </Tabs>
    </>
  )
}
