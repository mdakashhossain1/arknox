import { formatFileSize, formatList, formatNumber } from './format'
import { m } from './paraglide/messages'

/** `maxSide` is the largest width or height in pixels the server takes for an image. */
export type FileRule = { extensions: string[]; maxBytes: number; maxSide?: number }

// The types and sizes follow docs/specs/sales-backend.md "Private files"; the server checks
// the content again.
export const fileRules = {
  lead: { extensions: ['pdf', 'png', 'jpg', 'jpeg', 'docx', 'xlsx'], maxBytes: 10 * 1_048_576 },
  document: { extensions: ['pdf', 'png', 'jpg', 'jpeg'], maxBytes: 5 * 1_048_576 },
  image: { extensions: ['png', 'jpg', 'jpeg'], maxBytes: 1_048_576, maxSide: 4000 },
  contentImage: { extensions: ['png', 'jpg', 'jpeg'], maxBytes: 5 * 1_048_576, maxSide: 4000 },
  productImage: { extensions: ['png', 'jpg', 'jpeg'], maxBytes: 10 * 1_048_576, maxSide: 4000 },
  productFile: { extensions: ['pdf', 'png', 'jpg', 'jpeg', 'docx', 'xlsx', 'zip'], maxBytes: 25 * 1_048_576 },
} satisfies Record<string, FileRule>

export const acceptOf = (rule: FileRule) => rule.extensions.map((extension) => `.${extension}`).join(',')

export function fileRuleHint(rule: FileRule) {
  const types = formatList(rule.extensions.map((extension) => extension.toUpperCase()))
  const size = formatFileSize(rule.maxBytes)
  return rule.maxSide ? m.file_hint_side({ types, size, pixels: formatNumber(rule.maxSide) }) : m.file_hint({ types, size })
}

export function fileProblem(file: File, rule: FileRule) {
  if (!rule.extensions.includes(file.name.split('.').at(-1)?.toLowerCase() ?? '')) return m.file_wrong_type({ name: file.name })
  if (file.size > rule.maxBytes) return m.file_too_large({ name: file.name, size: formatFileSize(rule.maxBytes) })
}
