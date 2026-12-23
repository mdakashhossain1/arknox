import { api, type Transfer } from '../../data'
import { balanceHref, type BalanceDeposit } from '../../data/balance'
import type { HostingTransferRow } from '../../data/hosting'
import { billTitle, formatExchange, formatList, formatMonth } from '../../format'
import { m } from '../../paraglide/messages'
import type { TransferItem } from './Transfers'

const bankReference = (reference: string) => reference.replace(/\s+/g, '').toLowerCase()

export function transferItems(projects: Transfer[], hosting: HostingTransferRow[], deposits: BalanceDeposit[]): TransferItem[] {
  const items = [
    ...projects.map((transfer) => ({
      ...transfer,
      total: transfer.amount + transfer.tax,
      title: transfer.project,
      href: `/projects/${transfer.projectPid}`,
      detail: transfer.instalment ? billTitle(transfer.instalment, transfer.instalmentPeriod) : m.transfer_oldest_first(),
      openFile: transfer.file ? () => api.transferFile(transfer.pid) : undefined,
      decide: (decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string) =>
        api.decideTransfer(transfer.pid, decision, reason, received, code),
    })),
    ...hosting.map((transfer) => ({
      ...transfer,
      total: transfer.amount,
      title: new URL(transfer.url).host,
      href: `/hosting/${transfer.sitePid}`,
      detail: `${formatList(transfer.periods.map(({ year, month }) => formatMonth(year, month)))} · ${formatExchange(transfer.rate, 'USD', transfer.currency)}`,
      decide: (decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string) =>
        api.decideHostingTransfer(transfer.pid, decision, reason, received, code),
    })),
    ...deposits.map((deposit) => ({
      ...deposit,
      total: deposit.amount,
      title: deposit.client.name,
      client: deposit.client.email,
      href: balanceHref(deposit.client),
      detail: m.balance_deposit_detail(),
      codeAlways: true,
      openFile: deposit.file ? () => api.transferFile(deposit.pid) : undefined,
      approveHint: (amount: string) => m.balance_deposit_approve_hint({ amount, client: deposit.client.name }),
      decide: (decision: 'approved' | 'rejected', reason?: string, received?: number, code?: string) =>
        api.decideDeposit(deposit.pid, decision, reason, received, code),
    })),
  ]
  const counted = items.filter((item) => item.status !== 'rejected')
  return items
    .map((item) => ({
      ...item,
      // The server also knows references already recorded as payments.
      duplicate:
        item.status === 'pending' &&
        (('duplicate' in item && item.duplicate === true) ||
          counted.some((other) => other.pid !== item.pid && bankReference(other.reference) === bankReference(item.reference))),
    }))
    .sort((a, b) => b.submittedAt.localeCompare(a.submittedAt))
}
