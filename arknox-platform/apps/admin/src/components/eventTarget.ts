import { minorUnits } from '../data/projectMath'
import { formatDueDate, formatMoney, formatRate } from '../format'
import { m } from '../paraglide/messages'

/**
 * The server writes some audit targets as short notes, such as "Website; added Launch INR
 * 25000.00 2026-12-30" or "Website; tax 1800". Each "; " part that has a known shape is
 * written out in words, with money and dates formatted; any other part stays as the server
 * wrote it (a name, a quotation number).
 */
export type TargetPart = { text: string; formatted: boolean }

const money = (currency: string, major: string) => {
  const amount = Number(major)
  return Number.isFinite(amount) ? `\u2068${formatMoney(Math.round(amount * minorUnits(currency)), currency)}\u2069` : undefined
}

const day = (value: string) => (/^\d{4}-\d{2}-\d{2}$/.test(value) ? formatDueDate(value) : undefined)

const rate = (basisPoints: string) => (/^\d+$/.test(basisPoints) ? formatRate(Number(basisPoints)) : undefined)

/** An instalment as the server labels it: "<title> <currency> <amount> <due day or ->". */
function item(text: string) {
  const found = /^(.+) ([A-Z]{3}) (-?\d+(?:\.\d+)?) (\d{4}-\d{2}-\d{2}|-)$/.exec(text)
  if (!found) return undefined
  const [, title, currency, major, due] = found as unknown as [string, string, string, string, string]
  const amount = money(currency, major)
  if (!amount) return undefined
  const name = `\u2068${title}\u2069`
  const date = due === '-' ? undefined : day(due)
  return date ? m.audit_target_item({ title: name, amount, date }) : m.audit_target_item_no_due({ title: name, amount })
}

/** What a person is in a client's organization. */
const memberRole: Record<string, () => string> = { owner: m.role_owner, admin: m.role_admin, member: m.role_member }

function part(text: string): string | undefined {
  let found: RegExpExecArray | null
  if ((found = /^role (owner|admin|member)(?:>(owner|admin|member))?$/.exec(text))) {
    const from = memberRole[found[1]!]!()
    return found[2] ? m.audit_target_role_change({ from, to: memberRole[found[2]]!() }) : m.audit_target_role({ role: from })
  }
  if ((found = /^tax (\d+)$/.exec(text))) {
    const value = rate(found[1]!)
    return value && m.audit_target_tax({ rate: value })
  }
  if ((found = /^tax (\d+)>(\d+)$/.exec(text))) {
    const from = rate(found[1]!)
    const to = rate(found[2]!)
    return from && to && m.audit_target_tax_change({ from, to })
  }
  if ((found = /^charged ([A-Z]{3}) (-?\d+(?:\.\d+)?)$/.exec(text))) {
    const amount = money(found[1]!, found[2]!)
    return amount && m.audit_target_charged({ amount })
  }
  if ((found = /^balance ([A-Z]{3}) (-?\d+(?:\.\d+)?)>(-?\d+(?:\.\d+)?)$/.exec(text))) {
    const from = money(found[1]!, found[2]!)
    const to = money(found[1]!, found[3]!)
    return from && to && m.audit_target_balance({ from, to })
  }
  if ((found = /^(added|removed) (.+)$/.exec(text))) {
    const label = item(found[2]!)
    return label && (found[1] === 'added' ? m.audit_target_added({ item: label }) : m.audit_target_removed({ item: label }))
  }
  const halves = text.split('>')
  if (halves.length === 2) {
    const from = item(halves[0]!)
    const to = item(halves[1]!)
    return from && to && m.audit_target_changed({ from, to })
  }
  return undefined
}

export function targetParts(target: string): TargetPart[] {
  return target
    .split('; ')
    .filter(Boolean)
    .map((text) => {
      const formatted = part(text)
      return formatted ? { text: formatted, formatted: true } : { text, formatted: false }
    })
}
