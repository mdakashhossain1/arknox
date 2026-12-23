import { ApiError } from './data'
import { formatList } from './format'
import { errorText, missingLabel } from './labels'
import { m } from './paraglide/messages'
import { errorCode } from './useLoad'

/** What to tell staff about a failed action; an incomplete quotation names what it lacks. */
export function errorMessage(error: unknown): string {
  const missing = error instanceof ApiError ? (error.missing ?? []).flatMap((key) => missingLabel[key]?.() ?? []) : []
  if (missing.length) return m.quote_still_needed_list({ items: formatList(missing) })
  return errorText[errorCode(error)]()
}
