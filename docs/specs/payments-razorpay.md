# Razorpay, first payment gateway (test mode)

Decided by the user on 2026-12-19: Razorpay is the first payment gateway, built in test mode
only. Live keys and any real money are the user's to add later. India first; an international
gateway is a separate, later decision. Tax rules are not settled (the user is asking their CA),
so nothing here assumes a GST rate: money from Razorpay goes into the client's balance with no
tax split, and tax is recorded only when the balance pays a bill, at the rate already stored on
that project (`billing-backend.md`, "Tax stays configurable").

## What is built (backend only)

A client adds money to their balance through Razorpay. Paying one bill directly is the same
money: the deposit runs auto-pay (`settle`) at once, which pays what is due, oldest first, when
the client's project auto-pay is on.

1. The panel asks the API to open an order: amount and currency. The API opens it with
   Razorpay's Orders API and answers what Razorpay Checkout needs (key id and order id).
2. The client pays in Razorpay's window. The browser's return carries no weight.
3. Razorpay calls our webhook. Only a body signed with the webhook secret is read; a captured
   payment of one of our orders, with the order's exact amount and currency, credits the
   balance once as a ledger `deposit`, then auto-pay runs.

Everything is behind configuration that is off by default; while it is off every Razorpay
route answers 404 and the panel offers no Razorpay.

## Endpoints

| Method and path | Who | Request | Response | Errors |
| :--- | :--- | :--- | :--- | :--- |
| POST `/api/v1/organizations/{org}/balance/gateway-orders` | Owner, Admin | `Idempotency-Key`; `{gateway: "razorpay", amount, currency}` | `GatewayOrder` | `not_found`, `forbidden`, `invalid_request`, `invalid_amount`, `invalid_currency`, `idempotency_mismatch`, `gateway_unavailable` (503, new), `too_many_attempts` |
| GET `/api/v1/organizations/{org}/balance/gateway-orders/{pid}` | Owner, Admin | | `GatewayOrder` (readable also while Razorpay is off; `keyId` is then empty) | `not_found`, `forbidden` |
| POST `/api/v1/webhooks/razorpay` | Razorpay | raw event (64 KB at most), `X-Razorpay-Signature` | `{}` | `invalid_signature` (400, new), 413 for a larger body, `not_found` while off |

- `GatewayOrder`: `pid, gateway, keyId, order, amount, currency, paid, paidAt?`. `order` is
  Razorpay's order id, not our row id.
- `amount` is minor units, from one unit of the currency (Razorpay's minimum; 100 for INR) to
  `max_amount`. The currency must be in `currencies`, which has no default.
- A repeated `Idempotency-Key` answers the same order and calls Razorpay no second time. Two
  copies at once may open two Razorpay orders; one is kept and the other expires unpaid.
- Razorpay is called outside any database transaction, with a 10 second timeout and no
  redirects. Its error details go to the log, never to the client. Only the amount, the
  currency and our order `pid` (as `receipt`) are sent; nothing about the client.
- The order route is rate limited per client address like the other panel writes.
- The webhook answers 200 for every correctly signed event, including events we ignore, so
  Razorpay does not send them again; only a database failure answers 500 and is retried.

## Webhook rules

- Signature: HMAC-SHA256 of the raw body under the webhook secret, compared in constant time.
- Counted events: `payment.captured` and `order.paid` with a payment whose status is
  `captured`. Both usually arrive for one payment; the second changes nothing.
- The payment's `order_id` must be one of our orders, and its amount and currency must equal
  the order's. Otherwise nothing is credited, an error is logged and the audit log gets one
  `gateway_payment_uncredited` row (new, actor: the system) naming the payment and the order,
  and staff decide it on Billing › Approvals ("Payments that were not credited", below). A payment for an order we do not
  know is only logged.
- One credit per order and per payment: the organization's money lock, the order row lock,
  the unique `source_key` (`razorpay:<payment id>`) on the ledger and unique
  `(gateway, gateway_payment)` on the order.
- A second, different payment on an already paid order is not credited; it is logged and
  audited as `gateway_payment_uncredited` too.
- Refunds and chargebacks (decided by the user, 2026-12-20): `refund.processed`,
  `payment.dispute.created`, `payment.dispute.lost` and `payment.dispute.won` for one of our
  payments take nothing from the balance. They add one `gateway_payment_reversed` audit row (actor: the system) per
  event and refund or dispute id, with the amount and currency, naming the payment and order,
  and keep one row for each refund and dispute, which an Owner decides on ("Refunds, disputes and
  the balance", below). For a payment we do not know, only a log line.
  The client's owners and admins with a checked address get one mail (`mail.gateway_reversal`,
  en, hi, ar) when the row is first written: the provider reported a refund or dispute on the
  payment, the balance has not been changed, and the team will review and get in touch. The job
  key is the row and the person, so a repeated webhook sends nothing more. No mail for a payment
  that was never captured or for a dispute that was won.
- Refund before capture (decided by the user, 2026-12-20): a payment refunded before it was
  captured was never credited, so no order names it. When the event carries the payment with
  `captured: false` and its `order_id` names one of our orders, the same audit row is added
  on that order, its target ending "before it was credited", so staff know nothing is owed back.
- Events can arrive out of order. The refund or dispute of a captured payment that is not
  credited yet gets the same row, its target ending "not credited yet". The credit still comes
  when the capture does, as above; staff decide. For a payment that is never credited (its order
  was paid by another payment, or its amount differs) the target ends "never credited". The same event sent again adds no second row,
  whichever way the first one read.
- Audit `balance_deposited` (new, actor: the system) with amount, currency and the balance
  before and after; target `razorpay <payment id>`.
- The credit is committed on its own; auto-pay then runs in a second transaction. If auto-pay
  fails, the money stays credited, the failure is logged, and the daily auto-pay task pays the
  bill later. If the credit itself fails, the webhook answers 500 and Razorpay sends it again.
- The balance history shows a deposit with method `razorpay` (from its `source_key`).

## Data

`gateway_orders` (migration `m20261219_000020_gateway_orders`): `id`, `pid`,
`organization_id` (FK to `billing_profiles`), `gateway` (`razorpay`), `gateway_order` (unique per
gateway), `currency`, `amount`, `request_key` (unique), `by_pid` (the user who opened it),
`created_at`, and, once paid, `paid_at`, `gateway_payment`, `balance_entry_id`. A trigger lets a
row be marked paid once and refuses every other change, delete and truncate.

## Configuration

| Setting | Environment variable | Default |
| :--- | :--- | :--- |
| `razorpay.enabled` | `RAZORPAY_ENABLED` | `false` |
| `razorpay.key_id` | `RAZORPAY_KEY_ID` | empty |
| `razorpay.key_secret` | `RAZORPAY_KEY_SECRET` | empty |
| `razorpay.webhook_secret` | `RAZORPAY_WEBHOOK_SECRET` | empty (at least 16 characters when on) |
| `razorpay.allow_live` | `RAZORPAY_ALLOW_LIVE` | `false`: only `rzp_test_` keys start |
| `razorpay.allow_test` | `RAZORPAY_ALLOW_TEST_IN_PRODUCTION` | `false`: production does not start with an `rzp_test_` key |
| `razorpay.currencies` | `RAZORPAY_CURRENCIES` | none; required when on (`INR` for India first) |
| `razorpay.max_amount` | `RAZORPAY_MAX_AMOUNT` | `50000000` minor units, for every currency (5,00,000.00 in INR) |
| `razorpay.api_url` | none | `https://api.razorpay.com`; tests use a local stand-in |

When `enabled` is true the app refuses to start with a missing or malformed key, a live key
without `allow_live`, a test key in production without `allow_test`, a short webhook secret, no currency or one outside the allow-list, or
(in production) an `api_url` that is not https. No currency is assumed, so the code holds no
Indian default (CLAUDE.md, "Global from the start").

### Test mode belongs on a staging host

A test payment is credited to the balance exactly like a real one, so test mode runs on a
separate staging host with its own database. That host may run the production configuration
with `RAZORPAY_ALLOW_TEST_IN_PRODUCTION=true`; the host with real clients never sets it.

## What the user adds later

1. In the Razorpay dashboard, in test mode: API keys (key id and secret) and a webhook to
   `https://<api host>/api/v1/webhooks/razorpay` for the events listed in Settings › Payments
   (`payment.captured`, `order.paid`, `refund.processed`, `payment.dispute.created`,
   `payment.dispute.lost` and `payment.dispute.won`), with its own secret. Payment capture set to automatic.
2. On the staging API host: `RAZORPAY_ALLOW_TEST_IN_PRODUCTION=true`, `RAZORPAY_ENABLED=true`, `RAZORPAY_KEY_ID`, `RAZORPAY_KEY_SECRET`,
   `RAZORPAY_WEBHOOK_SECRET` and `RAZORPAY_CURRENCIES=INR`.
3. Live keys, `RAZORPAY_ALLOW_LIVE=true` and real money only after their own check.

## Not built, each a later decision

- `payment.dispute.closed`, which Razorpay sends for a dispute that ends without being won or lost.
  Until then such a dispute's card stays open; it takes nothing and is not counted.
- A card for money that went back in another currency than the payment added; until then it is in the
  audit log only.
- Money taken back, and money staff refund from the balance, in the client's payments report. The
  balance history shows both.
- Daily reconciliation against Razorpay settlements.
- International payments and a second gateway.
- A receipt voucher for advances if the CA asks for one.

## Wireframe: Razorpay in "Add money" (approved 2026-12-19)

The existing "Add money" dialog already lists Razorpay as a method and says it is coming.
This is the step after the client picks it.

```
Add money                                                   [x]
Money in your balance pays your Arknox bills.
+------------------------------+-------------------------------+
| Amount to add (INR)          | Payment method                |
| [ 5,000              ]       | (o) Razorpay      [Suggested] |
| Suggested: 4,720.00          | ( ) Bank transfer             |
|                              |                               |
| Total               5,000.00 | You pay in Razorpay's own     |
|                              | window. Your balance changes  |
| (i) Razorpay opens over      | once Razorpay confirms the    |
|     this page.               | payment to us.                |
|                              |                               |
|                              |   [ Pay 5,000.00 with Razorpay ]
+------------------------------+-------------------------------+

After "Pay":
  Waiting  : "Confirming your payment..." (checks every 3 seconds, up to 60 seconds)
  Paid     : "5,000.00 added to your balance."                       [ Done ]
  Slow     : "Razorpay has your payment. It will show in your balance shortly." [ Close ]
  Closed   : back to the dialog, "The payment was not completed."    [ Try again ]
```

Approved by the user on 2026-12-19 with all four suggestions, test mode only:

1. Razorpay first and marked "Suggested", bank transfer second.
2. Wait up to 60 seconds for the webhook, then the "shortly" message.
3. Do not prefill the client's name or email in Razorpay's window; Razorpay asks for them.
4. Show the Razorpay button only when the API offers it (`Wallet.gateways`), so turning it off
   on the server hides it.

## As built: the panel checkout (2026-12-19)

- `Wallet.gateways` is `["razorpay"]` while Razorpay is on, and `Wallet.gatewayCurrencies` lists
  the currencies it takes (`RAZORPAY_CURRENCIES`); both are `[]` while it is off. The panel
  offers Razorpay, and shows "Add money" for it, only in those currencies.
- The existing "Add money" dialog lists Razorpay first with "Suggested", then bank transfer when
  it is on. "Pay ... with Razorpay" opens the order (one `Idempotency-Key` per amount in an
  opened form, so "Try again" reopens the same order), loads Razorpay's script from
  `https://checkout.razorpay.com/v1/checkout.js` and opens its window with only the key, order,
  amount, currency and the panel's name. Nothing about the client is prefilled.
- Razorpay's success callback only starts the wait: the panel asks
  `GET .../gateway-orders/{pid}` every 3 seconds for up to 60 seconds, then shows "paid" (and
  reloads the balance) or the "shortly" message. Closing the window shows "The payment was not
  completed." with "Try again". A failure to open the order or load the script says Razorpay
  could not be reached.
- If the panel ever gets a Content-Security-Policy, it must allow `checkout.razorpay.com`
  (script and frame) and `api.razorpay.com`.
- Hosting still shows gateways as coming soon. Projects pay through Razorpay since 2026-12-21
  ("Paying a project" below).
- Messages `pay_with_gateway`, `pay_gateway_*` in en, hi and ar.

## Paying a project (built 2026-12-21)

No new screen. It follows the approved rule in `projects-billing.md` ("Paying any amount"):
money paid on a project fills its oldest unpaid instalments first, due or not, and the rest goes
to the client's balance. Reusing the balance deposit would not do that (auto-pay pays only what
is due, and only with project auto-pay on), so a project has orders of its own.

### Endpoint

| Method and path | Who | Request | Response | Errors |
| :--- | :--- | :--- | :--- | :--- |
| POST `/api/v1/organizations/{org}/projects/{pid}/gateway-orders` | Owner, Admin | `Idempotency-Key`; `{gateway: "razorpay", amount, currency, instalment?}` | `GatewayOrder` | `not_found`, `forbidden`, `invalid_request`, `invalid_amount`, `invalid_currency`, `already_paid`, `project_closed` (409, new), `transfer_pending` (409, 23 Dec 2026), `idempotency_mismatch`, `gateway_unavailable`, `too_many_attempts` |

- `amount` is what Razorpay charges, tax included, in minor units. The client never sends tax;
  the webhook works it out per instalment at the project's stored rate, as staff payments do.
- `currency` must be the project's and one Razorpay takes. `instalment` is the public id of a
  live instalment of this project that is not fully paid (else `not_found` or `already_paid`).
- The amount is at least one unit of the currency (Razorpay's minimum) and at most what the
  project still owes: the open part of every live instalment with its tax, plus the part not
  scheduled yet with its tax (that part goes to the balance as an advance), without what a
  waiting bank transfer would pay (below). The cap is never
  below the tax on the whole open total worked out at once, as the panel works it out, so a
  rounding cent does not refuse "pay everything". Nothing owed: `already_paid`. The repeat of a
  request is answered before these checks, so "Try again" gets its order back.
- Unpaid orders are not taken off: a client who closed Razorpay's window
  may try another amount, and anything paid twice lands in the balance.
- A completed project takes no online payment: `project_closed` (decided 2026-12-21, review
  finding). An on-hold project's unpaid instalments can still be paid. A repeat of a request
  made before the project was completed still gets its order back. Staff can still record a
  transfer or cash for a completed project.
- Same rate limit, idempotency rules and Razorpay call as the balance order. The order's status
  is read at `GET .../balance/gateway-orders/{pid}` like any order of the organization.
- `PanelProjectResponse.gateways` is `["razorpay"]` while Razorpay is on and takes the project's
  currency, else `[]`.

### Webhook

- The deposit is credited exactly as for the balance (`balance_deposited`, unique `source_key`).
  For an order with a project, the same transaction then pays the project from that deposit:
  the chosen instalment first if it is still open, then the oldest unpaid instalments (by due
  date, undated last), due or not, held or not (a hold only stops auto-pay). Each gets the
  largest part the money covers, tax included.
- The panel works the tax out on the whole open amount it charges, which can be a unit under the
  tax the server records instalment by instalment. Money that covers the open amounts with that
  tax closes them: the last one's tax is then what is left, so no unit stays owed.
- One `project_payments` row covers them all: method `razorpay`, reference and `source_key` the
  Razorpay payment (`razorpay:<payment id>`, unique, so a repeat pays nothing twice), one
  allocation per instalment. The ledger takes its cost from the balance as a `project` entry
  linked to it, so the balance history shows the deposit and the payment, both by Razorpay.
- One `payment_received` notice with method `razorpay`, so the receipt mail goes to the
  client's owners and admins after commit and says "Paid by: Razorpay". Audit
  `payment_recorded` (actor: the system), target `<project>; razorpay <payment id>`, with the
  balance before and after.
- What no instalment needed stays in the balance; auto-pay then runs as after any deposit.
- A project that no longer matches the order (another organization or currency) is skipped and
  all the money stays in the balance, rather than refusing a payment Razorpay has taken.
- Paying the project runs in a savepoint of the credit's transaction. If it fails, only the
  savepoint is rolled back: the deposit stands, the whole amount stays in the balance, and one
  `gateway_project_unpaid` audit row (new, actor: the system) records the amount and currency,
  with a target naming the Razorpay payment, the order's `pid` and the project's `pid` (no
  names). A Razorpay retry finds the order paid and changes nothing. Staff then pay the
  instalments from the balance or wait for auto-pay.
- Notice mail goes out after commit for the jobs this webhook wrote only (`jobs.md`).
- Staff can reverse the payment as any other: the money goes back to the balance and the
  instalments are owed again and held.

### Data

`gateway_orders.project_id` and `instalment_id` (migration
`m20261221_000004_project_gateway_orders`): nullable, the instalment only with a project and
only of that project (foreign key on `(instalment_id, project_id)`). The trigger that freezes a
row now freezes both columns too.

### Panel

- `projectsSource.openGatewayOrder` posts to the project route; `payThroughGateway` in
  `balance/razorpay.ts` is the shared checkout (open, Razorpay's window, wait) that
  `addThroughGateway` now uses too.
- The project Pay dialog sends the total including tax and the chosen instalment, with one
  `Idempotency-Key` per amount in an opened dialog. Its note says "Paid to this project first;
  anything extra goes to your balance and can pay any of your bills.", because the part not
  scheduled yet lands in the general balance, not on this project, and auto-pay or the client
  may spend it on another bill (kept as built, review finding 2026-12-21). Paid says "... paid
  to this project."; slow says it will show on the project shortly. The project reloads
  afterwards.
- A completed project offers no online payment (its gateways are treated as none; a transfer
  is still offered when the bank account is shown). `project_closed` from the server, for a
  project completed while the page was open, shows "This project is completed, so it can't be
  paid online." (`pay_project_closed`).
- A gateway the panel has no checkout for (Cashfree) is still shown as coming soon.
- Messages `pay_project_gateway_note`, `pay_project_paid`, `pay_project_slow`,
  `pay_project_closed` in en, hi and ar.

### Bills a waiting bank transfer reserved (23 Dec 2026)

A reported bank transfer reserves the instalments it would pay (`projects-billing.md`,
"Reporting a bank transfer"); auto-pay and paying from the balance already left them alone. Online
payments now do the same: choosing a reserved instalment is refused with `transfer_pending`
(the panel says the bill waits for the transfer's check), and the money of any project order,
also one opened before the transfer was reported, skips reserved instalments when Razorpay
confirms it; what does not fit elsewhere stays in the balance. The whole of a reserved instalment
is left out, also when the transfer pays only a part of it, and a project with nothing else open
answers `transfer_pending`. Approving the transfer itself still
pays its own reserved instalments.

## Check status (2026-12-21)

Every Razorpay flow above passes against the local Razorpay stand-in in `cargo test`. The real
Razorpay test window was not opened: the build computer's network does not reach Razorpay. The
user chose to check the real test window in their own browser later, so it is not marked passed.

## Settings › Payments: read-only status (built 2026-12-21)

Decided by the design agent under the user's 2026-12-21 go-ahead; the user reviews the look
later. Until now the admin's Payments tab was sample data with live-looking switches, secret
fields, a Cashfree card and a gateway priority order, none of which the server has. The keys
live only in the API host's environment, so the screen now reports them and changes nothing.

```
Settings › Payments
┌───────────────────────────────────────────────────────────────┐
│ [logo] Razorpay                              (● On · Test mode)│
│        Online payments clients make from their panel.          │
│ ───────────────────────────────────────────────────────────── │
│ Key ID              …0001                                       │
│  From the server's settings                                     │
│ Webhook secret      ✓ Set                                       │
│ Webhook address     https://<api>/api/v1/webhooks/razorpay [Copy]│
│ Events              payment.captured  order.paid  refund.processed│
│  Turn these on…     payment.dispute.created  payment.dispute.lost│
│                     payment.dispute.won (since 24 Dec 2026)     │
│ Currencies          INR                                         │
│ Largest payment     ₹5,00,000.00                                │
│ Last payment credited  2 hours ago                              │
└───────────────────────────────────────────────────────────────┘
[! 2 payments were taken but are not in a balance. Decide in Billing, Approvals ›]
[i Keys are changed on the API host, not here. …]
Off: "Razorpay is off — Clients can't pay online until it is turned on…" with the same note.
```

- `GET /api/v1/admin/settings/payments`, Owner only (`manage_settings`; others get not found).
  Answer `{razorpay: {on, mode?, liveAllowed, keyIdEnd?, webhookSecretSet, webhookUrl?,
  webhookPath, events, currencies, maxAmount?, lastCredited?, uncredited, projectUnpaid30d}}`.
- No secret and no secret's length leaves the server: the key id is cut to its last four
  characters; the secrets are reported as set or not. `mode` is `live` for an `rzp_live_` key.
- `webhookUrl` is given only when the API's public address is known (`API_URL`, from the Cloud
  Tasks settings); otherwise the screen shows the path and says to put the API address in front.
- `events` are the ones the webhook reads: `payment.captured`, `order.paid` and the refund and
  dispute events. Shown as Razorpay's own names, because they are typed into Razorpay.
- `lastCredited` is the latest `gateway_orders.paid_at`. `uncredited` counts the payments staff have
  not decided yet, whatever their age, and its warning links to Billing › Approvals (24 Dec 2026).
  `projectUnpaid30d` counts `gateway_project_unpaid` audit rows of the last 30 days; its warning
  links to the audit log filtered to that action from 30 days ago.
- Live warning: on a test key without `allow_live`, the note says live payments stay blocked.
- Removed: the priority order, the Cashfree card, secret fields and the sample gateway data.
  `gateways.ts` keeps the ids and logos (Cashfree stays a method staff can record).
- The sample-data badge no longer shows on this tab.

## Payments that were not credited (approved and built 24 Dec 2026)

Razorpay took money and the balance does not show it, for one of two reasons: the order was already
paid by another payment, or the amount or currency differs from the order. Staff see each one and
end it in one of two ways.

Place: Billing, Approvals tab, between the held exchange rates and the bank transfers,
because it is a decision about money that arrived. The tab's count includes these. The warning in Settings › Payments and a
new line in Home › Needs attention link here instead of to the audit log.

```
Billing
[ Due ]  [ Approvals (2) ]  [ Balances ]  [ History ]  [ Settings ]
-----------------------------------------------------------------------------
Online payments not credited
Razorpay took this money, but it is not in the client's balance.

+---------------------------------------------------------------------------+
| INR 5,000.00     Asha Studio >                                 Waiting     |
| Why        The order was already paid by another payment (pay_A1)          |
| Asked for  INR 5,000.00                                                    |
| Payment    pay_B2  [Copy]                      Arrived 24 Dec 2026, 10:05   |
|                                                                           |
|                       ( Refunded in Razorpay... )   ( Add to balance... )  |
+---------------------------------------------------------------------------+
| INR 4,000.00     Meher Works >                                 Waiting     |
| Why        The amount differs from the order                               |
| Asked for  INR 5,000.00                                                    |
| (i) Razorpay reports a refund of INR 4,000.00 on 25 Dec.                   |
|                                               ( Refunded in Razorpay... )  |
+---------------------------------------------------------------------------+

Recently decided                                              [ Show all ]
  INR 900.00   Asha Studio   Added to balance   20 Dec   Riya
```

```
Add to balance                                          (dialog)
-------------------------------------------------------------
INR 5,000.00 from Razorpay payment pay_B2
Asha Studio's balance   INR 1,200.00  >  INR 6,200.00
Auto-pay then pays what is due, as after any deposit.

Note (optional)      [ _______________________________ ]
Authenticator code   [ ______ ]
                               ( Cancel )  ( Add to balance )
```

```
Refunded in Razorpay                                    (dialog)
-------------------------------------------------------------
Arknox does not send the refund. Refund pay_B2 in Razorpay
first, then enter its refund id. The balance does not change.

Refund id            [ rfnd_________________ ]
Authenticator code   [ ______ ]
                               ( Cancel )  ( Mark refunded )
```

- **Adding** writes the same ledger `deposit` as the webhook, with the amount Razorpay took and the
  same unique `source_key`, so a payment can be credited once by either way. The amount cannot be
  edited. Auto-pay runs after it in its own transaction. Both decisions are audited
  (`gateway_payment_credited`, `gateway_payment_refunded`) and final; a trigger keeps them so.
- **A refund Razorpay reports** for such a payment shows on its card, and so does a dispute. After a
  full refund "Add to balance" is gone (409 `payment_refunded`); after a part refund only the rest
  is added, and the dialog says so. The refund id is filled in when Razorpay reported it.
- **A refund id** must read `rfnd_…` (`invalid_refund`) and ends one payment only (`reference_used`).
  It ends the whole payment, so while Razorpay reports only a part as refunded it is refused
  (`partly_refunded`): the rest is refunded there first, or added to the balance.
- **Before migrating a database with real payments**, check its `gateway_payment_uncredited` audit
  rows: until now staff credited such a payment by hand, which its new row cannot know, so adding it
  here would credit it twice. As far as this repository shows, no live database exists yet.
- **A refund or dispute after it was added** is one of a credited payment: an audit row, and no
  balance changes by itself (see "Refunds, disputes and the balance" below).
- **The note** and who decided are for staff; the client sees a Razorpay deposit.
- **Loading** a skeleton card; **error** the usual message with Retry; **nothing waiting and nothing
  decided** the section is hidden; decided by someone else meanwhile: 409 `already_decided`, a
  message, and the list loads again. **Phone:** cards and buttons take the full width.
- A payment for an order Arknox never opened names no client, so it stays in the server's log only.
- Parts: Card, Badge, Button, FormDialog, Input, OTP field, Alert, all in the admin already.
- Data: table `gateway_uncredited` (`pid`, organization, order, gateway payment, amount, currency,
  why, status `waiting`, `credited` or `refunded`, ledger entry, refund id, note, who, when), written
  with the audit row, one row for each payment; the migration fills it from the audit rows there
  are. Money in a currency Arknox does not know stays in the audit log only. API under
  `/api/v1/admin/gateway-payments`: `GET /uncredited`, `POST /{pid}/credit` `{note?, code}`,
  `POST /{pid}/refunded` `{refund, code}`. `GET /overview` answers `attention.uncredited` to those
  who may see billing.

Decided by the user, 24 Dec 2026: R1, the place is Billing, Approvals tab. R2, Owner and Finance
decide with an authenticator code, as for bank transfers; Support sees nothing.

## Refunds, disputes and the balance (24 Dec 2026)

**Decided by the user, 24 Dec 2026: B**, "Staff take it back with a button". Nothing leaves the
balance by itself (20 Dec 2026). Built the same day on the approved wireframe below.
`balance.md` has the older rule, that such money is taken back by new entries which reopen the
bills it paid; this says when and by whom.

| | What happens | Good | Risk |
| :-- | :--- | :--- | :--- |
| A | As now: audit row only; staff change the balance by hand | Nothing wrong happens by itself; nothing to build | Easy to miss, as it is only in the audit log. Until then the client can spend money that went back. By hand no paid bill is reopened |
| B | The refund or dispute shows on the Approvals tab with "Take back from balance", which staff press with a code | A person decides, nothing is missed, and the arithmetic of `balance.md` is done for them | Between the refund and the press auto-pay may spend the money |
| C | As B, and the amount is held at once: auto-pay and paying from the balance leave it alone until staff decide | Closes B's gap | A wrong or withdrawn dispute stops a client's payments for a while; a new idea ("held money") in the balance and its screens |
| D | The webhook takes it back by itself | No work for staff | `payment.dispute.created` is not a loss: the money may come back. Bills are reopened and become overdue with nobody looking. Events arrive late, in parts and out of order |

When the money was already spent, B, C and D follow `balance.md`: the newest bills it paid are owed
again and held from auto-pay, the balance never goes below zero, and money staff already refunded
from the balance is not taken twice (`insufficient_balance`; staff settle it with the client). An
order opened for a project takes the project's payment back first, as "Reverse payment" does today.

### Wireframe (approved by the user, 24 Dec 2026)

Billing, Approvals tab, under "Online payments not credited". The tab's count and Home › Needs
attention include the cards that can be decided.

```
Money Razorpay took back
Razorpay returned this money, but it is still in the client's balance.

+---------------------------------------------------------------------------+
| INR 5,000.00     Asha Studio >                                  Refund     |
| Payment    pay_A1  [Copy]   INR 5,000.00, added 20 Dec 2026                |
| Refund     rfnd_K7 [Copy]   24 Dec 2026, 10:05                             |
|              ( Close without taking back... )  ( Take back from balance... )|
+---------------------------------------------------------------------------+
| INR 3,000.00     Meher Works >                            Dispute, open    |
| Payment    pay_C3  [Copy]   INR 3,000.00, added 18 Dec 2026                |
| (i) Nothing to do yet. If Razorpay reports it lost, you can take the money |
|     back here. If it is won, this card goes.                               |
+---------------------------------------------------------------------------+

Recently decided                                              [ Show all ]
  INR 900.00   Asha Studio   Taken back   20 Dec   Riya
```

```
Take back from balance                                  (dialog)
-------------------------------------------------------------
INR 5,000.00, refund rfnd_K7 of payment pay_A1

Asha Studio's balance now                       INR 1,200.00
These bills are owed again:
  Website, part 2      paid 22 Dec            + INR 4,500.00
Taken back                                    - INR 5,000.00
Balance after                                     INR 700.00

(!) The balance had already paid this bill. Auto-pay will not
    pay it again until you release it. The client gets a mail.

Note (optional)      [ _______________________________ ]
Authenticator code   [ ______ ]
                             ( Cancel )  ( Take back INR 5,000.00 )
```

When the balance holds enough, the dialog has no list of bills and no warning.

```
Take back from balance                                  (dialog)
-------------------------------------------------------------
INR 5,000.00, refund rfnd_K7 of payment pay_A1

(!) This cannot be taken back: INR 4,000.00 already left the
    balance by a staff refund on 23 Dec. Settle the rest with
    the client, then close this without taking back.
                    ( Cancel )  ( Close without taking back... )
```

```
Close without taking back                               (dialog)
-------------------------------------------------------------
The balance stays as it is. Use this when the money was
settled another way.

Reason               [ _______________________________ ]
Authenticator code   [ ______ ]
                                       ( Cancel )  ( Close )
```

### Rules

- **Who:** Owners press either button, as for a refund or adjustment of a balance and for "Reverse
  payment" (`AdjustBalance`). Finance sees the cards and reads that an Owner can decide. Support
  sees nothing.
- **Which money:** only a payment that was credited. One card for each refund, and one for each
  dispute whatever number of events it sends. Money refunded before staff credited a payment was
  never added, so it makes no card.
- **How much:** what the refund or dispute took, and never more than the payment brought in less
  what was already taken back of it, so a refund and a dispute of one payment do not count twice.
  Staff cannot edit it.
- **Already spent:** first the project payment made with this very money, if the order was opened for
  a project; then the newest bills the balance paid after it, one by one, until the balance can give
  the amount. A bill is taken back whole and what is left of it stays in the balance, as in the
  example. Those bills are owed again and held from auto-pay. A payment that brought its own money
  is left alone (`balance.md`).
- **Never below zero.** When staff had already taken the money out by a refund or adjustment, nothing
  changes and the answer is `insufficient_balance`; the card is then closed with a reason.
- **Preview:** the server works out the bills and the balance after; on submit it works them out
  again under the lock and refuses when they changed (`changed`), so the Owner always sees what
  happens.
- **Disputes:** the button comes only once Razorpay reports `payment.dispute.lost`. The webhook also
  reads `payment.dispute.won`, which ends the card; it joins the events listed in Settings › Payments
  and must be turned on in Razorpay. Events may come in any order: a late `created` changes
  nothing. A row staff decided never changes, whatever comes after.
- **The client** sees a line "Razorpay refund" or "Payment dispute" in the balance, and gets the
  notice a reversal sends today when bills are owed again. Staff names and notes are never shown.
- **Final and audited:** a ledger entry with its own `source_key`, so one refund is taken back once,
  and an audit row with the balance before and after. Closing is audited with its reason.
- **Until the button is pressed** the client or auto-pay can spend the money: the known risk of B.
- **Events before this is built** come in as cards from their audit rows. Where staff already changed
  a balance by hand, the card is closed without taking back.
- **Loading, error, empty, phone:** as "Online payments not credited".

### Decided with the wireframe (24 Dec 2026)

T1: Owners only press it. T2: a dispute can be taken back only once it is lost. T3: the client gets
the notice a reversal sends today when bills are owed again.

### As built (24 Dec 2026)

- Table `gateway_reversals` (migration `m20261224_000204_gateway_reversals`): `pid`, organization,
  order, gateway, payment, kind `refund` or `dispute`, the gateway's id of it (unique per gateway),
  amount, currency, status, ledger entry, note, who, when. The webhook writes it with the audit row.
  Status: `open` (dispute not decided) or `won`; `waiting` (staff decide); `never_added` (a refund
  left out when staff added its payment); `taken`; `closed`. Triggers keep a decided row final and
  allow no delete. The migration fills it from the audit rows. Money in a currency Arknox does not
  know stays in the audit log only.
- A row is kept also when its payment is not in a balance (yet); staff see it only once the payment
  was added. "Payments that were not credited" reads its refunds and disputes from this table too;
  a won dispute no longer shows there.
- Ledger kinds `gateway_refund` and `dispute` (always negative; the note is optional), `source_key`
  `razorpay:<refund or dispute id>`. Bills are reversed exactly as "Reverse payment" does, each
  with the reason `Razorpay refund <id>` or `Razorpay dispute <id>`, never the Owner's note.
- The preview is the real command run in a transaction that is rolled back, so it cannot differ from
  the press. The press sends back what the Owner saw (amount, balance and the bills) and is refused
  with `changed` when any of it differs; the dialog then shows the new figures.
- **Money staff took out.** A staff refund or reduction blocks the button (`insufficient_balance`)
  when, at that moment, the balance and the payments made with this money together held less than
  what is to be taken: then staff took part of this money, whatever came in later. Anything else
  staff took out after the payment does not block it, but the ledger cannot tell whether it was the
  same refund done by hand, so the dialog names the amount and the date and says to close the card
  if it was.
- A bill that is not owed again (its store order was refunded, or only this payment had made it) is
  listed apart, without the auto-pay warning.
- When a later refund, dispute or take-back leaves nothing of the payment to take, the dialog says so
  and offers only to close.
- API under `/api/v1/admin/gateway-payments/reversals`: `GET` the list (Owner, Finance); for Owners
  `GET /{pid}/preview`, `POST /{pid}/take-back` `{take, balance, bills, note?, code}` and
  `POST /{pid}/close` `{reason, code}`. Errors: `not_found`, `dispute_open`, `already_decided`,
  `insufficient_balance`, `changed`, `invalid_code`. `GET /overview` answers `attention.reversals`
  to those who may see billing.
- Audit: `gateway_reversal_taken_back` (amount, the balance before and after, the note) and
  `gateway_reversal_closed` (reason), besides `payment_reversed` for each bill.
- The dialog that closes a card names its button "Close without taking back", as the dialog's own
  corner button is already called "Close".
