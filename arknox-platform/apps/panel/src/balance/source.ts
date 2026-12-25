import { api, apiForm } from '../api'
import { billTitle, projectTitle } from '../format'
import { transferForm } from '../projects/source'
import type { BalanceSource, GatewayOrder, Wallet } from './types'

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}/balance`

/** Names the store orders and the months of monthly service bills in the reader's language. */
const named = (wallet: Wallet): Wallet => ({
  ...wallet,
  entries: wallet.entries.map((entry) =>
    entry.subject
      ? { ...entry, subject: projectTitle(billTitle(entry.subject, entry.billPeriod), entry.storeOrder) }
      : entry,
  ),
})

export const balanceSource: BalanceSource = {
  wallet: async (orgPid, range) => {
    const query = new URLSearchParams(range as Record<string, string> | undefined)
    return named(await api<Wallet>(query.size ? `${base(orgPid)}?${query}` : base(orgPid)))
  },
  // The server pays what is due as soon as a switch is turned on.
  setAutoPay: async (orgPid, autoPay) => named(await api<Wallet>(`${base(orgPid)}/auto-pay`, 'PUT', autoPay)),
  openGatewayOrder: (orgPid, order, key) =>
    api<GatewayOrder>(`${base(orgPid)}/gateway-orders`, 'POST', order, { 'Idempotency-Key': key }),
  gatewayOrder: (orgPid, pid) => api<GatewayOrder>(`${base(orgPid)}/gateway-orders/${encodeURIComponent(pid)}`),
  reportTransfer: async (orgPid, { currency, ...transfer }, key) => {
    await apiForm(`${base(orgPid)}/transfers`, transferForm(transfer, currency), { 'Idempotency-Key': key })
  },
}
