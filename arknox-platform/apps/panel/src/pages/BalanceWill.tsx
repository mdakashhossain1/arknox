import type { Bill } from '../balance/forecast'
import { formatDay, formatMoney } from '../format'
import { m } from '../paraglide/messages'

export function BalanceWill({ bill }: { bill: Bill | undefined }) {
  if (!bill?.covered) return null
  const { currency } = bill
  const values = { amount: formatMoney(bill.covered, currency), date: formatDay(bill.on) }
  return (
    <span className="block text-sm text-success-foreground">
      {bill.covered < bill.need
        ? m.balance_will_pay_part({ ...values, total: formatMoney(bill.need, currency) })
        : m.balance_will_pay(values)}
    </span>
  )
}
