import { api } from '../api'

export type TourProgress = { seenVersion: number; steps: string[]; dismissedAt?: string }

export type TourChange = { stepId: string } | { skip: true } | { markAllSeen: true }

/** An answer that is not a record is a failed read, so the tour never starts on a guess. */
async function read() {
  const progress = await api<TourProgress | null>('/auth/current/tour')
  if (typeof progress?.seenVersion !== 'number' || !Array.isArray(progress.steps)) throw new Error('tour')
  return progress
}

export const tourSource = {
  read,
  save: (change: TourChange) => api<TourProgress>('/auth/current/tour', 'PUT', change),
}
