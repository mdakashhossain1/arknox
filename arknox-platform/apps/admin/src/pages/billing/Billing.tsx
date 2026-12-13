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
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { useTabInView } from '../../useTabInView'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { Balances } from './Balances'
import { BankTransferSettings } from './BankTransferSettings'
import { Due } from './Due'
import { History } from './History'
import { transferItems } from './transferItems'
import { Transfers } from './Transfers'

const tabs = ['due', 'approvals', 'balances', 'history', 'bank'] as const
const tabLabel = { due: m.billing_due, approvals: m.billing_approvals, balances: m.billing_balances, history: m.billing_history, bank: m.billing_bank }

export function Billing() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

function Page() {
  usePageTitle(m.nav_billing())
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const { role } = useStaff()
  const shown = tabs.filter((value) => value !== 'bank' || can(role, 'manage_settings'))
  const tab = shown.find((value) => value === params.get('tab')) ?? 'due'
  const tabBar = useTabInView(tab)
  const billing = useLoad(api.billing, 'billing')
  const hosting = useLoad(api.hostingTransfers, 'hosting-transfers')
  const deposits = useLoad(api.balanceDeposits, 'balance-deposits')
  const { data } = billing
  const error = billing.error ?? hosting.error ?? deposits.error
  const transfers = data && hosting.data && deposits.data && transferItems(data.transfers, hosting.data, deposits.data)
  const reload = () => {
    billing.reload()
    hosting.reload()
    deposits.reload()
  }
  const count = {
    due: data?.due.filter((item) => item.overdue).length,
    approvals: transfers?.filter((item) => item.status === 'pending').length,
    balances: undefined,
    history: undefined,
    bank: undefined,
  }

  return (
    <>
      <PageHeader title={m.nav_billing()} description={m.billing_description()} />
      <Tabs value={tab} onValueChange={(value) => void navigate(`/billing?tab=${value as string}`, { replace: true })} className="gap-4">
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
              <Transfers transfers={transfers} reload={reload} />
            ) : value === 'balances' ? (
              <Balances />
            ) : value === 'history' ? (
              <History items={data.history} />
            ) : (
              <BankTransferSettings bankTransfer={data.bankTransfer} reload={reload} />
            )}
          </TabsPanel>
        ))}
      </Tabs>
    </>
  )
}
