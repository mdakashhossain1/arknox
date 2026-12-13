import { hostingSource } from '../hosting/sample'
import { projectsSource } from '../projects/sample'
import { useSource } from '../projects/useSource'
import { managedPid, usePanel } from '../shell/panel'
import { forecast } from './forecast'
import { balanceSource } from './sample'

export function useForecast() {
  const { current } = usePanel()
  const pid = managedPid(current)
  const wallet = useSource(pid, balanceSource.wallet)
  const sites = useSource(pid, hostingSource.sites)
  const projects = useSource(pid, projectsSource.projects)
  const bills =
    wallet.data && sites.data && projects.data ? forecast(wallet.data, sites.data, projects.data) : undefined
  return { wallet, sites, projects, bills }
}
