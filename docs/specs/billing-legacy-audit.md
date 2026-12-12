# Billing: legacy audit

Scope: projects, instalments, offline and online payments, SEO services, store orders, monitor
invoices. Read-only audit; no code was run, so behaviour is derived from source and table
definitions.

Paths: `app/` = `arknox-legacy-code/code/application/`, `db/` = `arknox-legacy-code/code/`,
`cl/` = `creativlab-laravel/`. `PC` = `app/controllers/PaymentController.php`,
`PM` = `app/models/PaymentModel.php`. `arknox-legacy-laravel` showed no files to compare.

## 1. Tables

The dump `db/datbase/u180592607_arknox_offecal.sql` (path below: `dump`) is older than the code.
It lacks `project_orders.gst_applicable/service_type/monthly_amount/billing_day`,
`payment_periods.billing_month`, `razorpay_orders.payment_id/gst_breakdown`, `cashfree_orders`
and the monitor columns. `db/seo_service.sql:1` refers to a `gst_applicable.sql` that is not in
the repo. The live schema must be confirmed before any data import.

| Table (definition) | Columns that matter | Keys and constraints |
| :-- | :-- | :-- |
| `project_orders` (dump:824) | user_id, project_status varchar, project_price decimal(10,2) null, mode_of_payment, payment_structure free text, start/end date; later gst_applicable, service_type `project`/`seo`, monthly_amount, billing_day | PK only. No FK to users. No currency |
| `payment_periods` (dump:567) | user_id, project_order_id, payment_date, last_payment_date, payment_status varchar(50), amount, currency default INR, hold_note, label, billing_month char(7) | FK to project_orders, ON DELETE CASCADE (dump:1593). Unique (project_order_id, billing_month) (`db/seo_service.sql:9`) |
| `offline_payments` (dump:455) | payment_id (means payment_periods.id), user_id, name, uft_number, amount, screenshot, status `pending/success/rejected` | PK only. No unique reference, no currency, no reviewer or review time |
| `online_payments` (dump:509) | payment_id, transaction_id, order_id, status enum `completed/failed/refunded`, payment_method, payment_details text | PK only. No amount, no currency, no unique transaction_id |
| `razorpay_orders` (dump:862; `db/migration_database/razorpay_gst_update.sql:5-16`) | order_id, user_id, payment_id, amount, gst_breakdown, status, tokens varchar(255), nonce, token_expiry | Unique order_id. Shared by project and store flows |
| `cashfree_orders` (`db/migration_database/cashfree_integration.sql:9`; also created at runtime, PM:634-656) | order_id, payment_id, user_id, base/tax/total, cashfree_order_id, status | Unique order_id. No FK, no currency |
| `store_orders` (dump:998) | user_id, product_id, product_title, price, discount_amount, total_amount, payment_status, order_status, razorpay ids, order_number, download_expires_at | PK only. order_number and payment id not unique. No tax or currency columns |
| `product_orders` (dump:791) | second, older store order table | Unique order_number. No writer in the code; only read (`app/models/Admin_model.php:769`). `app/migrations/009` adds tax columns to it |
| `product_downloads` (dump:734) | order_id, user_id, file_id, token, IP, user agent | PK and indexes only |
| Monitor invoices | none. The invoice and its paid flag live in an external service; `users.monitor_api_url/secret` point to it (`app/migrations/arknox_monitor_*.sql`) | No local record of amount, rate, tax or payment |

Also: `payment_security_keys` (dump:631) and `settings` hold gateway and signing secrets in clear
text. `app/migrations/010_add_gst_fields_to_payment_periods.php:33-40` adds base/rate/tax columns
and backfills them assuming 18% inclusive; the current code never writes them
(`app/models/ProjectOrderModel.php:17-20`).

Relations implied only by code: `offline_payments.payment_id`, `online_payments.payment_id`,
`cashfree_orders.payment_id`, `razorpay_orders.payment_id` all point to `payment_periods.id`;
every `user_id` points to `users.id`; `project_orders` doubles as the SEO subscription table;
store orders link to their gateway order only by `razorpay_order_id` text.

## 2. Writer map

| Table | Writers (operation, file:line) |
| :-- | :-- |
| `project_orders` | insert: `app/models/ProjectOrderModel.php:8` (from `Admin.php:269-284`), `Seo_model.php:36-50`. update: `ProjectOrderModel.php:62` (`Admin.php:994-1010`), `Seo_model.php:57-58`, `:99-100`, PM:469, `Admin_model.php:843`. delete: `ProjectOrderModel.php:54` (`Admin.php:1023`), `Seo_model.php:92` |
| `payment_periods` | insert: `ProjectOrderModel.php:23` (`Admin.php:311`, `:1052`), `Seo_model.php:133`. update: PM:388, PM:601, `Admin_model.php:178`, `ProjectOrderModel.php:147` (`Admin.php:1088`), `Seo_model.php:61-63`, `:78`. delete: `ProjectOrderModel.php:156` (`Admin.php:1113`), `:175` (no caller found), `Seo_model.php:91`, FK cascade |
| `offline_payments` | insert: PM:84 (PC:135-147). update: `Admin_model.php:167` (`Admin.php:2506-2527`) |
| `online_payments` | insert: PM:365-373 (Razorpay), PM:587 (Cashfree) |
| `razorpay_orders` | insert: PM:242. update: PM:341 |
| `cashfree_orders` | insert: PM:502. update: PM:606 |
| `store_orders` | insert: `Store_model.php:388` (`StorePayment.php:78`). update: `Store_model.php:422` (`StorePayment.php:100`, `:174`, `:197`) |
| `product_downloads` | insert: `Store_model.php:438` (`StorePayment.php:249`, `Admin.php:3842`) |
| Monitor paid flag (remote) | PC:1120-1132, `Users.php:1804-1823` (from `:1545`, `:1707`), `Admin.php:4241-4244` through `libraries/Creativlab_monitor.php:55-63` |

`payment_periods` has nine writing code paths plus the cascade. Where they disagree:

| Point | Disagreement |
| :-- | :-- |
| Meaning of `amount` | Base while unpaid; overwritten with base+tax by online payment (PM:381-384, 596-598); stays base after offline approval (`Admin.php:2522-2525`) and manual edit |
| Meaning of `last_payment_date` | Due date on creation (`Seo_model.php:126`, `Admin.php:302`); overwritten with the paid date on success (PM:378, 592; `Admin.php:524`) |
| Format of that date | datetime from gateways, date from offline approval |
| Who may set `success` | Gateway verification, offline approval, or any admin form value with no payment record (`Admin.php:303`, `:1044`, `:1080`) |
| Currency | `INR` hard-coded (`Admin.php:308`, `Seo_model.php:129`); free input on add/edit (`Admin.php:1046`, `:1082`); gateways always charge INR (PM:151, PC:728) |
| Project completion | Same function copied (PM:431-481, `Admin_model.php:805-856`); promotes to `success` only, never reverts; admin form sets the status freely (`Admin.php:997`) |
| SEO rules | `Seo_model` blocks re-pricing paid months and deleting paid services (`:68-95`); the generic project screens edit and delete the same rows with no such rule (`Admin.php:1010`, `:1023`, `:1088`, `:1113`) |
| Price | `project_price`, `monthly_amount` and the sum of periods are independent |
| Online status | Code writes `success`, a value the enum does not contain (PM:369, 577 against dump:514). MySQL stores an empty string or rejects the insert, depending on SQL mode. Reports that filter on `success` cannot work (`Dashboard.php:154-156`) |

## 3. History and integrity problems

Overwritten or deleted:

- Base price of an online-paid bill (replaced by gross) and the due date of every paid bill.
- Currency, label, amount and status of paid bills can be edited (`Admin.php:1077-1088`); SEO
  "apply to unpaid" re-prices every unpaid month, not only the current one (`Seo_model.php:60-63`).
- Project delete cascades to all periods, paid ones included, and leaves payment rows orphaned.
  Single paid periods can be deleted (`Admin.php:1113`).
- User deletion is a hard delete with no FK from billing tables (`User_model.php:346`, `:504`).
  Product delete is hard (`Store_model.php:170`).
- Store order reads replace the stored product title with the current one
  (`Store_model.php:394`).

Cannot be reconstructed:

- Who changed what and when; previous price, status or due date.
- Tax rate and tax amount of a bill: the rate is read live from the project
  (PM:665-675), so toggling `gst_applicable` changes the invoices of past payments.
- Amount actually received: `online_payments` has no amount column; Cashfree breakdown is taken
  from any order of that bill, not the paid one (PM:558-566).
- No invoice table or invoice number sequence: number is `PAY-<row id>`
  (`helpers/pdf_helper.php:96`). Store invoices are dated today and recompute 18%
  (`helpers/pdf_helper.php:39-40`, `StorePayment.php:288-292`).
- Seller and buyer name, address and tax id at issue time.
- Monitor invoices: USD amount, exchange rate (fetched live, `Users.php:1449-1450`), INR total
  and payment id are stored nowhere.
- No refunds, partial payments, credits or reversals. Rejected offline payments have no writer
  or reason.

Calculations and tax:

- Tax is a fixed 18% or 0 (PM:674; `Admin.php:1059`; `Users.php:1452`, `:1586`).
- Online: tax added on top (PC:221-223). Offline: the user must pay exactly the base amount
  (PC:90), but the invoice treats it as tax-inclusive (`pdf_helper.php:93`). Same bill, two
  totals, and a fabricated tax split on the offline one.
- A bill paid online and set back to `pending` holds the gross amount and is taxed again.
- Money is decimal/float; `Users.php:1454` truncates to paise with an `(int)` cast.

Transactions and races:

- No transaction around project plus instalment creation (`Admin.php:284-312`); no validation
  of amounts, owner or status there.
- "Already paid?" is check-then-write without row lock or unique key (PM:287-292, PC:1043).
- Two gateway orders, or gateway plus offline, can be paid for one bill; verification does not
  check that the period is still pending (PM:286-298).
- Re-pricing while a gateway order is open marks the new price paid with the old amount.
- SEO delete counts paid rows outside the transaction and ignores pending offline submissions
  and open gateway orders (`Seo_model.php:86-92`).
- Gateway order rows are saved after the order exists and a failed save is ignored
  (PM:178, PC:801-803), leaving money with no local match.

Callbacks, webhooks, idempotency:

- Razorpay has no webhook. If the browser does not return, or returns after the one-hour token
  (PM:295), money is captured and the bill stays pending.
- Cashfree webhook checks "already processed" against `paid` (PC:1044) while the code writes
  `success`; the callback checks nothing (PC:873-884). Callback plus every redelivery inserts
  another `online_payments` row, moves the paid date and resends email and SMS.
- The two Cashfree paths store different transaction ids (order id PC:882, payment id PC:1052).
- Neither path compares the paid amount or currency with the bill. The webhook answers success
  even when processing failed (PC:998-1001), so no retry.
- A repeated Razorpay verify of a paid order is reported as failure and triggers a
  "payment failed" SMS (PC:362).
- Monitor mark-paid ignores failures (PC:1131, `Users.php:1545-1547`, `:1707-1708`); a paid
  customer can stay unpaid with nothing to retry from.

## 4. Failure scenarios

| Scenario | Cause |
| :-- | :-- |
| Double charge | Two open orders, or offline plus online, for one bill |
| Charged, shown unpaid | No Razorpay webhook; failed gateway-row save; monitor mark-paid lost |
| Paid marked unpaid or cancelled | A bad signature posted with any order id sets that store order to `failed` (`StorePayment.php:197-200`) |
| Unpaid marked paid | Store replay or forged Cashfree webhook (section 6); admin status dropdown |
| Paid record disappears | Project, period, user or product delete |
| One payment counted several times | Duplicate `online_payments` rows, joined into sums (`Admin_model.php:308`, `:444-455`) |
| Invoice changes after the fact | Live tax flag, live product title, recomputed tax |
| SEO month never billed | Only the current month is generated (`Seo_model.php:110-139`) |
| Wrong amount chased | Reminders include future bills and show base without tax (`Cron.php:92-138`, `User_model.php:757-768`) |

## 5. Proposed direction (concept only)

- Separate documents, each written once: **agreement** (project or subscription and its
  schedule), **invoice** with lines, **payment** (money received or attempted), **allocation**
  (payment to invoice), **refund**, **credit note**.
- Issued documents are immutable. Corrections are new documents (void, credit note, reversal).
  No delete; users and products are deactivated and their details snapshotted on the invoice.
- Balance and status (due, part-paid, paid, overdue, refunded) are derived from allocations.
  Project progress is a separate field and never a payment state.
- Append-only event log with actor, time, reason and source (user, admin, webhook, job).
- One billing module is the only writer of each table; screens, webhooks and jobs call its
  commands. Each command is one DB transaction with row locks.
- Money: integer minor units plus ISO currency. Store exchange rate and its source when
  converting. Rounding rule fixed per line.
- Tax per jurisdiction, snapshotted on each invoice line: name, rate, inclusive or exclusive,
  amount, seller and buyer tax ids, place of supply. No rate constant in code.
- Gapless, per-legal-entity, per-series invoice numbers assigned at issue; public references
  use a random `pid`.
- Gateway-neutral adapter. The signed webhook (verified on the raw body) plus reconciliation is
  the source of truth; the browser return only shows status. Server checks order, amount and
  currency.
- Unique keys on (gateway, event id), (gateway, payment id), (agreement, billing period), and an
  idempotency key on every create or pay request. Outbox for email, SMS and remote calls.
- Daily reconciliation against gateway settlements with an exceptions queue.
- Store and monitor charges go through the same invoice and payment model.

Questions only the user can answer:

1. Who is the legal seller (one entity or several, which countries, registered for which
   taxes)? Should a tax engine or a merchant of record be used?
2. Which currencies do customers see and pay? Who sets the exchange rate, and when is it fixed?
3. Are prices tax-inclusive or exclusive? For offline payments so far, did the customer's
   amount include GST?
4. Which gateways and manual methods at launch? Who may approve manual payments, with what
   proof, and is a second approval needed?
5. Partial payments, overpayments, advances and customer credit: allowed?
6. Refund and cancellation rules for projects, SEO months and store products.
7. Instalments: fixed schedule, milestone-based or both? What happens to the schedule when the
   project price changes?
8. SEO: auto-charge (saved mandate) or pay-per-invoice? Missed months, proration, pause, stop,
   price-change notice, due days.
9. Overdue: reminders only, late fee, or service suspension? Which timezone defines a day?
10. When an account is deleted, how long must billing records be kept?
11. Import old records? If yes, against which gateway and bank statements are they reconciled
    (stored amounts alone are ambiguous)?
12. Are monitor invoices (external usage billing) part of the new platform, and which system
    owns their paid state?
13. Do admins need roles (view, issue, approve, refund)?

## 6. Security holes (do not carry over)

| Severity | Hole | Where |
| :-- | :-- | :-- |
| Critical | Store total and tax rate come from the browser: any price can be paid | `StorePayment.php:38-40` |
| Critical | Store verify has no login, ownership or order-id match: one valid signature completes any store order; replay extends access | `StorePayment.php:129-181` |
| Critical | Cashfree webhook skips the signature check when no webhook secret is set | PC:951-962 |
| High | Cron runs without authentication; the token check is never called and the token is hard-coded | `Cron.php:204`, `:383-389`; `CronTest.php:11` |
| High | No CSRF protection; approve and delete actions reachable by simple requests | `config/config.php:462`, `Admin.php:2506`, `:1017` |
| High | Project invoice view loads any project by id | `Users.php:268-282` |
| High, untested | Monitor return puts a loosely matched order id into the gateway API path; another paid order's status may be accepted | `Users.php:1674-1706` |
| Medium | Failed-payment SMS sent to user and bill ids taken from the request | PC:306-362 |
| Medium | TLS verification off on the exchange-rate call that sets the charge | `Users.php:1387` |
| Medium | Payment screenshots in the web root with guessable names; wildcard CORS on submit | PC:60, `:99-119` |
| Medium | Gateway and signing secrets in database tables and the SQL dump; raw webhook body logged; gateway errors returned to the client | dump:631, PC:940, `:763`, `:831` |
| Low | Row ids used in URLs, forms, invoices and receipts | throughout |

The dump also holds real personal data and bank details; keep it out of any repository.

Other bugs: only the first cart item is ordered although the client total covers the cart
(`StorePayment.php:42-45`); `request_token`/`response_token` are varchar(255), shorter than the
signed tokens written to them (dump:868-870); store flow never closes its `razorpay_orders` row;
instalment labels all use the suffix "st" (`Admin.php:305`).

## 7. Related rules found

| Kind | Rule | Where |
| :-- | :-- | :-- |
| Statuses | Project `active/hold/success`; period `pending/success/hold` (free varchar); offline `pending/success/rejected`; store payment `pending/completed/failed` | `SeoServices.php:103`, `Admin.php:304`, `StorePayment.php:166-200` |
| SEO | Bill on billing_day (1-28), due +7 days, one per month, active services only; amount 0 < x <= 1,000,000 | `Seo_model.php:6-7`, `:49`, `:108-139`, `:169-173` |
| Store | Download access one year; a product cannot be bought twice | `StorePayment.php:48-52`, `:171` |
| Permissions | Single `admin` or `user` role per controller; payment and cron controllers have no central check | `Admin.php:9`, `Users.php:12` |
| Email | Project created; payment receipt with PDF; store receipt; new SEO bill; pending reminder (cron and manual) | `Admin.php:381`, PC:483, `StorePayment.php:326`, `Seo_model.php:158`, `Cron.php:127`, `Admin.php:2732` |
| SMS | Payment received, payment failed, reminder (last 5 of an unordered list), store thank-you | PC:566, `:619`; `Cron.php:105-138`; `StorePayment.php:183` |
| Cron | One master job: birthday mail, reminders (configurable days), token cleanup, SEO bills. SEO bills are also generated on opening the admin page | `Cron.php:204-264`, `SeoServices.php:23` |
| Third parties | Razorpay, Cashfree (orders API 2023-08-01), monitor service, public exchange-rate APIs, SMS provider, SMTP | PM:113, PC:693, `Users.php:1382`, `libraries/Sms_lib.php` |

## 8. creativlab-laravel comparison

Tables `client_projects` and `client_project_installments`
(`cl/Modules/Subscription/Database/Migrations/2026_06_13_000001...` and `...000002...`).

- Better: base, tax and total stored per instalment; tax percent per project; `paid_at`; unique
  invoice number.
- Same flaws: the instalment is bill, payment and invoice in one row; no currency, ledger,
  refund or history; decimals; cascade delete (`...000002...:25`); number given at payment, not
  issue.
- Razorpay captures whatever payment id the browser sends, with no signature, order or amount
  match (`ClientProjectPaymentController.php:196-205`).
- Overdue instalments cannot be paid: the job sets `overdue`
  (`cl/app/Console/Commands/GenerateMonthlyInstallments.php:21-24`), checkout accepts only
  `pending` (`ClientProjectCheckoutController.php:38`).
- Monthly generation has no unique key (`GenerateMonthlyInstallments.php:37-66`); bank approval
  has no status check (`Admin/ClientProjectController.php:267-275`).

Do not reuse its billing code.

## 9. Third-party or licensed code

- `app/third_party/vendor/`: razorpay-php (MIT), Google API client (Apache-2.0), TCPDF (LGPL-3.0);
  CodeIgniter 3 (MIT). Licences are stated from general knowledge; verify before reuse.
- `creativlab-laravel` looks like a purchased script (demo-mode guards in payment controllers).
  Origin and licence are unconfirmed; treat its code as not reusable until checked.
