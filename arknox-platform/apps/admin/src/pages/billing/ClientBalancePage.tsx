import { useParams } from 'react-router'
import { api } from '../../data'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { BalanceView } from '../ClientBalance'
import { NotFound } from '../NotFound'

export function ClientBalancePage() {
  const { pid = '' } = useParams()
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page key={pid} pid={pid} /> : <NotFound />
}

function Page({ pid }: { pid: string }) {
  const load = useLoad(() => api.clientBalance(pid), pid)
  usePageTitle(load.data?.client?.name ?? m.billing_balances())
  return <BalanceView pid={pid} load={load} standalone />
}
