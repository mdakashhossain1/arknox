import type { Period } from './types'

export const periodKey = ({ year, month }: Period) => `${year}-${String(month).padStart(2, '0')}`
