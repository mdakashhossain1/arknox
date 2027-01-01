import { useCallback } from 'react'
import type { RangeParams } from '../range/describeRange'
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
 * Forecasts the real project bills against the real balance. A hosted site's bills are
 * instalments of its project, so they are in the project bills already.
 */
export function useForecast({ range }: { range?: RangeParams } = {}) {
  const { current } = usePanel()
  const pid = managedPid(current)
  const loadWallet = useCallback((orgPid: string) => balanceSource.wallet(orgPid, range), [range])
  const wallet = useSource(pid, loadWallet)
  const sites = useSource(pid, noSites)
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
