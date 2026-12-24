import { createContext, useContext } from 'react'
import type { AttentionItem } from './types'

export type AttentionState = {
  /** Loading until the first answer; a failed read is `ready` with no items, never an error on screen. */
  status: 'loading' | 'ready'
  items: AttentionItem[]
  dismiss: (key: string) => Promise<void>
}

export const AttentionContext = createContext<AttentionState | null>(null)

export function useAttention() {
  return useContext(AttentionContext)!
}
