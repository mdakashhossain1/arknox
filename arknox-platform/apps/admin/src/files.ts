import { formatFileSize, formatList } from './format'
import { m } from './paraglide/messages'

export type FileRule = { extensions: string[]; maxBytes: number }

export const fileRules = {
  lead: { extensions: ['pdf', 'png', 'jpg', 'jpeg', 'docx', 'xlsx', 'txt', 'zip'], maxBytes: 10 * 1_048_576 },
  document: { extensions: ['pdf', 'png', 'jpg', 'jpeg'], maxBytes: 5 * 1_048_576 },
  image: { extensions: ['png', 'jpg', 'jpeg', 'webp'], maxBytes: 1_048_576 },
} satisfies Record<string, FileRule>

export const acceptOf = (rule: FileRule) => rule.extensions.map((extension) => `.${extension}`).join(',')

export const fileRuleHint = (rule: FileRule) =>
  m.file_hint({ types: formatList(rule.extensions.map((extension) => extension.toUpperCase())), size: formatFileSize(rule.maxBytes) })

export function fileProblem(file: File, rule: FileRule) {
  if (!rule.extensions.includes(file.name.split('.').at(-1)?.toLowerCase() ?? '')) return m.file_wrong_type({ name: file.name })
  if (file.size > rule.maxBytes) return m.file_too_large({ name: file.name, size: formatFileSize(rule.maxBytes) })
}
