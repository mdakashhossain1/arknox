import { useCallback } from 'react'
import type { RangeParams } from '../range/describeRange'
import { hostingSource } from '../hosting/sample'
import type { Site } from '../hosting/types'
import { projectsSource } from '../projects/source'
import { useSource } from '../projects/useSource'
import { managedPid, usePanel } from '../shell/panel'
import { moneyMovedEvent } from '../attention/source'
import { forecast } from './forecast'
import { balanceSource } from './source'

/** Auto-pay runs just after money arrives, so what it paid shows on a second look. */
const SETTLE_MS = 2_000

const noSites = async (): Promise<Site[]> => []

/**
 * Hosting is still sample data, so only the hosting pages put its bills in the forecast.
 * Money pages forecast real project bills against the real balance.
 */
export function useForecast({ hosting = false, range }: { hosting?: boolean; range?: RangeParams } = {}) {
  const { current } = usePanel()
  const pid = managedPid(current)
  const loadWallet = useCallback((orgPid: string) => balanceSource.wallet(orgPid, range), [range])
  const wallet = useSource(pid, loadWallet)
  const sites = useSource(pid, hosting ? hostingSource.sites : noSites)
  const projects = useSource(pid, projectsSource.projects)
  const bills =
    wallet.data && sites.data && projects.data
      ? forecast(wallet.data, sites.data, projects.data, wallet.data.billingDay)
      : undefined
  const { reload: reloadWallet } = wallet
  const { reload: reloadSites } = sites
  const { reload: reloadProjects } = projects
  const reload = useCallback(() => {
    reloadWallet()
    reloadSites()
    reloadProjects()
  }, [reloadWallet, reloadSites, reloadProjects])
  /** After money moved: reads everything now and once more when auto-pay has run. */
  const moneyMoved = useCallback(() => {
    reload()
    setTimeout(reload, SETTLE_MS)
    window.dispatchEvent(new Event(moneyMovedEvent))
  }, [reload])
  return { wallet, sites, projects, bills, reload, moneyMoved }
}
