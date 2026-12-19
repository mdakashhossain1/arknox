import { hostingSource } from '../hosting/sample'
import type { Site } from '../hosting/types'
import { projectsSource } from '../projects/source'
import { useSource } from '../projects/useSource'
import { managedPid, usePanel } from '../shell/panel'
import { forecast } from './forecast'
import { balanceSource } from './source'

const noSites = async (): Promise<Site[]> => []

/**
 * Hosting is still sample data, so only the hosting pages put its bills in the forecast.
 * Money pages forecast real project bills against the real balance.
 */
export function useForecast({ hosting = false }: { hosting?: boolean } = {}) {
  const { current } = usePanel()
  const pid = managedPid(current)
  const wallet = useSource(pid, balanceSource.wallet)
  const sites = useSource(pid, hosting ? hostingSource.sites : noSites)
  const projects = useSource(pid, projectsSource.projects)
  const bills =
    wallet.data && sites.data && projects.data
      ? forecast(wallet.data, sites.data, projects.data, wallet.data.billingDay)
      : undefined
  return { wallet, sites, projects, bills }
}
