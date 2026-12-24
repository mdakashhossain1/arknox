import type { BalanceLine } from '../data/balance'
import { billTitle, formatMonth, projectName } from '../format'
import { m } from '../paraglide/messages'

/** The project and bill, or hosting plan and month, a line is about. */
export function lineSubject({ subject = '', period, billPeriod, storeOrder }: BalanceLine) {
  const name = projectName({ name: billTitle(subject, billPeriod), storeOrder })
  return period ? `${name} · ${formatMonth(period.year, period.month)}` : name
}

const plain = {
  refund: m.balance_kind_refund,
  adjustment: m.balance_kind_adjustment,
  gateway_refund: m.balance_kind_gateway_refund,
  dispute: m.balance_kind_dispute,
}

export function describeLine(line: BalanceLine) {
  const { kind } = line
  const named = lineSubject(line)
  if (kind === 'deposit') return named ? `${m.balance_kind_deposit()} · ${named}` : m.balance_kind_deposit()
  if (kind === 'extra') return m.balance_kind_extra({ subject: named })
  if (kind === 'hosting') return m.balance_kind_hosting({ subject: named })
  if (kind === 'project') return m.balance_kind_project({ subject: named })
  if (kind === 'reversal') return m.balance_kind_reversal({ subject: named })
  return plain[kind]()
}
