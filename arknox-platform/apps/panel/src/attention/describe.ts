import { formatDay, formatMoney, isolate } from '../format'
import { m } from '../paraglide/messages'
import type { AttentionItem } from './types'

export type Described = {
  text: string
  action: string
  actionName: string
  to: string
}

/** Each kind the panel can draw; a kind it does not know, or one missing its fields, is left out. */
export function describe(item: AttentionItem, org: string): Described | undefined {
  const { projectName, projectPid, amount, currency, dueOn } = item
  const base = `/o/${org}`

  if ((item.kind === 'instalment_overdue' || item.kind === 'payment_due') && projectName && projectPid && amount !== undefined && currency && dueOn) {
    const project = isolate(projectName)
    const money = formatMoney(amount, currency)
    const to = `${base}/projects/${projectPid}`
    if (item.kind === 'instalment_overdue') {
      return {
        text: m.attention_instalment_overdue({ project, amount: money, date: formatDay(dueOn) }),
        action: m.attention_instalment_overdue_action(),
        actionName: m.attention_instalment_overdue_action_named({ project, amount: money }),
        to,
      }
    }
    return {
      text: m.attention_payment_due({ project, amount: money, date: formatDay(dueOn) }),
      action: m.attention_payment_due_action(),
      actionName: m.attention_payment_due_action_named({ project, amount: money }),
      to,
    }
  }

  if (item.kind === 'balance_low' && currency && item.available !== undefined && item.needed !== undefined && item.nextBillOn) {
    const text = m.attention_balance_low({
      date: formatDay(item.nextBillOn),
      available: formatMoney(item.available, currency),
      needed: formatMoney(item.needed, currency),
    })
    const action = m.attention_balance_low_action()
    return { text, action, actionName: action, to: `${base}/balance` }
  }

  if (item.kind === 'service_ending' && item.name && item.endsOn) {
    const action = m.attention_service_ending_action()
    return {
      text: m.attention_service_ending({ name: isolate(item.name), date: formatDay(item.endsOn) }),
      action,
      actionName: action,
      to: `${base}/services`,
    }
  }
}
