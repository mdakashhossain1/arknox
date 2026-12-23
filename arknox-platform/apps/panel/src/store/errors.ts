import { ApiError, errorText } from '../api'
import { m } from '../paraglide/messages'

const storeErrors: Record<string, () => string> = {
  insufficient_balance: m.store_error_balance,
  already_owned: m.store_error_owned,
  order_open: m.store_error_open,
  mixed_currency: m.store_error_currency,
  not_found: m.store_error_gone,
}

export function storeError(cause: unknown) {
  const code = cause instanceof ApiError ? cause.code : undefined
  return (code && storeErrors[code]?.()) || errorText(cause)
}
