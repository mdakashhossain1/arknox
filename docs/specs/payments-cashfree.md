# Cashfree, second payment gateway

Owner decision (2026-12-31): do Cashfree the same way as Razorpay (`payments-razorpay.md`), and list
and choose it first. With both on the client chooses and Cashfree is preselected; with one on, that
one. Every rule of the Razorpay spec holds: money is credited only by the signed webhook, once per
gateway payment; a refund or dispute never changes a balance by itself, staff decide; no refunds are
sent by Arknox; money is integer minor units with its currency code; public ids are pids.

Checked against Cashfree's own documentation on 2026-12-31.

## API

- Orders API `POST {base}/orders`, `x-api-version: 2026-01-01`, `x-client-id` (app id),
  `x-client-secret`. Base: `https://sandbox.cashfree.com/pg` or `https://api.cashfree.com/pg`.
- We choose the order id: `cf_` plus our order's pid without hyphens. The answer is read back and must
  carry the same id, currency and amount (Cashfree sends major units as a decimal number; they are
  compared exactly in minor units) and a plain `payment_session_id`, else `gateway_unavailable`.
- Cashfree requires a customer id and phone. The order id is the customer id and a fixed placeholder
  phone is sent; nothing about the client leaves Arknox.
- The session is kept on `gateway_orders.gateway_session` (migration `m20261231_000801`) so a repeated
  request answers the same checkout. It is sent only while the order is unpaid, to the organization that
  owns it, and never by the status read.

## Webhook `/api/v1/webhooks/cashfree`

- `x-webhook-signature` is the base64 HMAC-SHA256 of `x-webhook-timestamp` followed by the raw body under
  the secret key (the same key as the API call; there is no separate webhook secret). Compared in constant
  time. A timestamp (ms, or seconds) more than five minutes from now, either way, is refused.
- `PAYMENT_SUCCESS` (also `_WEBHOOK`) with `payment_status SUCCESS` credits, using our order's amount and
  currency, never the client's. Failed and user-dropped payments are acknowledged and change nothing.
- `REFUND_STATUS_WEBHOOK` with status `SUCCESS`, and `DISPUTE_CREATED/UPDATED/CLOSED`, are read as
  `refund.processed`, `payment.dispute.created`, `.lost` and `.won` and flagged for staff like Razorpay's.
  A closed dispute that is not a merchant win is read as lost. Reversal references are Cashfree's
  `cf_refund_id` and `dispute_id`, which are unique across orders.

## Configuration

`CASHFREE_ENABLED`, `CASHFREE_APP_ID`, `CASHFREE_SECRET_KEY`, `CASHFREE_ENVIRONMENT` (`sandbox` or
`production`), `CASHFREE_CURRENCIES`, `CASHFREE_MAX_AMOUNT`, and the two guards
`CASHFREE_ALLOW_LIVE` (a `production` environment is refused without it) and
`CASHFREE_ALLOW_TEST_IN_PRODUCTION` (a sandbox environment on the production API host is refused without
it). A `cfsk_ma_prod_` secret with `sandbox`, or `cfsk_ma_test_` with `production`, is refused. The old
site's live keys are never used.

## Panel and admin

- The panel loads `https://sdk.cashfree.com/js/v3/cashfree.js` and opens the modal checkout
  (`redirectTarget: '_modal'`) with the order's session and mode. The browser's word is not proof of payment.
- Page policy additions (exact hosts): script `sdk.cashfree.com`; frame `sdk.cashfree.com`,
  `sandbox.cashfree.com`, `api.cashfree.com`, `payments.cashfree.com`, `payments-test.cashfree.com`;
  connect `api.cashfree.com`, `sandbox.cashfree.com`; form-action the same two (the modal posts the
  session into its frame at `<host>/pg/view/sessions/checkout`). Hosts were read from the SDK source.
- The SDK injects `<style>` elements (`data-addedby="cfatom"`) and offers no nonce, so the page
  allows `style-src-elem 'unsafe-inline'`. `style-src` and style attributes stay strict. Trade-off:
  injected style elements can restyle the page but cannot run script. Redirect mode would avoid it
  but needs a `return_url` flow that does not exist yet.
- Settings > Payments shows a Cashfree card above Razorpay's.
- The wallet answers `gatewayOffers`: each gateway on, Cashfree first, with its currencies.
