import { useParams } from 'react-router'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { usePageTitle } from '../../usePageTitle'
import { BalanceView } from '../ClientBalance'
import { useBalanceLoad } from '../useBalanceLoad'
import { NotFound } from '../NotFound'

export function ClientBalancePage() {
  const { pid = '' } = useParams()
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page key={pid} pid={pid} /> : <NotFound />
}

function Page({ pid }: { pid: string }) {
  const { range, load } = useBalanceLoad(pid)
  usePageTitle(load.data?.client?.name ?? m.billing_balances())
  return <BalanceView pid={pid} load={load} range={range} standalone />
}
