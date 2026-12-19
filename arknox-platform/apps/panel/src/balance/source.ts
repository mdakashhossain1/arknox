import { api, ApiError } from '../api'
import type { BalanceSource, GatewayOrder, Wallet } from './types'

const base = (orgPid: string) => `/organizations/${encodeURIComponent(orgPid)}/balance`

export const balanceSource: BalanceSource = {
  wallet: (orgPid) => api<Wallet>(base(orgPid)),
  // The server pays what is due as soon as a switch is turned on.
  setAutoPay: async (orgPid, autoPay) => {
    await api<Wallet>(`${base(orgPid)}/auto-pay`, 'PUT', autoPay)
  },
  // Adding money is not offered yet.
  submitDeposit: () => Promise.reject(new ApiError(404, '', 'not_found')),
  openGatewayOrder: (orgPid, order, key) =>
    api<GatewayOrder>(`${base(orgPid)}/gateway-orders`, 'POST', order, { 'Idempotency-Key': key }),
  gatewayOrder: (orgPid, pid) => api<GatewayOrder>(`${base(orgPid)}/gateway-orders/${encodeURIComponent(pid)}`),
}
