import { ApiError, errorText } from '../api'
import { m } from '../paraglide/messages'

const storeErrors: Record<string, () => string> = {
  insufficient_balance: m.store_error_balance,
  already_owned: m.store_error_owned,
  order_open: m.store_error_open,
  mixed_currency: m.store_error_currency,
  not_found: m.store_error_gone,
  price_changed: m.store_error_price,
  idempotency_mismatch: m.store_error_changed,
  not_paid: m.store_downloads_after_payment,
  order_closed: m.store_order_closed,
  already_paid: m.store_error_paid,
  transfer_pending: m.store_error_transfer,
  download_expired: m.store_error_expired,
  download_limit: m.store_error_limit,
}

/** Codes that mean something else than in the cart. */
export const payErrors = { not_found: m.store_order_closed }
export const downloadErrors = { not_found: m.store_file_gone, order_closed: m.store_error_closed }

export function storeError(cause: unknown, special: typeof storeErrors = {}) {
  const code = cause instanceof ApiError ? cause.code : undefined
  return (code && (special[code] ?? storeErrors[code])?.()) || errorText(cause)
}
