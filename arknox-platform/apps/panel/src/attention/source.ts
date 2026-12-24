import { api } from '../api'
import type { AttentionItem } from './types'

export const moneyMovedEvent = 'arknox:money-moved'

export const attentionSource = {
  items: async (org: string) => {
    const items = await api<AttentionItem[]>(`/organizations/${org}/attention`)
    if (!Array.isArray(items)) throw new Error('attention')
    return items
  },
  dismiss: (org: string, key: string) =>
    api<{ key: string; until: string }>(`/organizations/${org}/attention/${encodeURIComponent(key)}/dismiss`, 'POST', {}),
}
