import { currencyDigits } from '../format'
import { hostingSource, recordPayment } from '../hosting/sample'
import { payFromBalance, projectsSource } from '../projects/sample'
import { totals } from '../projects/totals'
import { overdueBills, usdRate } from './forecast'
import type { AutoPay, Entry, Wallet } from './types'

export async function payOverdue(orgPid: string, wallet: Wallet, kind: keyof AutoPay) {
  const sites = await hostingSource.sites(orgPid)
  const projects = await projectsSource.projects(orgPid)
  const at = new Date().toISOString()

  return overdueBills(wallet, kind, sites, projects)
    .filter((bill) => bill.covered > 0)
    .map((bill): Entry => {
      const entry = { pid: crypto.randomUUID(), at, currency: wallet.currency, amount: -bill.covered }

      if (bill.kind === 'hosting') {
        const site = sites.find((item) => item.pid === bill.target)!
        recordPayment(site.pid, {
          at,
          method: 'balance',
          period: bill.period!,
          exchangeRate: usdRate(wallet)!,
          taxBasisPoints: site.taxBasisPoints,
          charged: { amount: bill.covered, currency: wallet.currency },
        })
        return { ...entry, kind: 'hosting', subject: site.address, period: bill.period }
      }

      const project = projects.find((item) => item.instalments.some((due) => due.pid === bill.target))!
      const { title, open } = totals(project).dues.find((due) => due.pid === bill.target)!
      const converted = project.currency !== wallet.currency
      const scale = 10 ** (currencyDigits('USD') - currencyDigits(wallet.currency))
      const beforeTax = bill.covered / (1 + project.taxBasisPoints / 10_000)
      const credited = converted ? (beforeTax * scale) / usdRate(wallet)! : beforeTax
      payFromBalance(
        bill.target,
        bill.covered === bill.need ? open : Math.min(open - 1, Math.floor(credited + 1e-6)),
        { amount: bill.covered, currency: wallet.currency },
        converted ? usdRate(wallet) : undefined,
      )
      return { ...entry, kind: 'instalment', subject: `${project.name}: ${title}` }
    })
}
