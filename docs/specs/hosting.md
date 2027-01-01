# Hosting: legacy rules (Arknox Monitor)

The legacy "client site monitor and usage invoices" feature is the user's hosting service and is
called **Hosting** in the new platform. The monitor API stays exactly as it is.

Paths are under `arknox-legacy-code/code/application/` unless stated. `Admin`, `Users`, `PC`
(PaymentController) are controllers; `lib` is `libraries/Creativlab_monitor.php`; `uview` is
`views/users/db_monitor.php`; `aview` is `views/admin/users.php`.

## 1. The monitor server

- Each hosted site runs the server itself: the Composer package
  `mdakashhossain1/arknox-monitor` (Laravel, MIT; `creativlab-laravel/composer.json:20`,
  `composer.lock:3439-3487`, locked at v1.4.5).
- **Its source is not in this repo** (no `vendor/`). The lock file gives its GitHub repository.
- Known from its host app only: env setting `ARKNOX_MONITOR_SECRET`
  (`creativlab-laravel/.env.example:65`); tables `arknox_r2_daily`, `arknox_r2_monthly`
  (`app/Services/UploadManager.php:13-15`); config `arknoxmonitor.cache_ttl_seconds`
  (`app/Providers/AppServiceProvider.php:52`); middleware `EnforcePaymentStatus`
  (`tests/Feature/WebinarBuilderTest.php:11,38`), whose behaviour is unknown.
- A handoff note says package v1.3.0 added an "INR total"
  (`creativlab-laravel/docs/CLOUD_RUN_NEON_HANDOFF.md:26`). The legacy code does not read it.

## 2. Data, configuration and authentication

| Item | Rule | Source |
| :-- | :-- | :-- |
| Per client | `users.monitor_api_url` varchar(500), `users.monitor_api_secret` varchar(255), both nullable, plain text | `migrations/arknox_monitor_*.sql`, `models/User_model.php:771-797` |
| Has hosting | The URL is non-empty. One URL per user, so one site per client | `Dashboard.php:187-191`, `uview:73` |
| Company's own site | Settings `creativlab_monitor_url`, `creativlab_monitor_secret` (env `CREATIVLAB_MONITOR_URL`, `CREATIVLAB_MONITOR_SECRET`); the URL has a hard-coded default | `config/creativlab.php:8-9` |
| Base URL | Full API root, trailing slash trimmed, endpoint appended. The default ends in the path `arknox-monitor` | `lib:19`, `:122` |
| Auth | Header `X-Monitor-Token: <secret>`, a static shared secret. Per-client calls omit it when none is stored. No signature, expiry or nonce | `lib:109`, `Admin:4133`, `Users:1756` |
| Local billing data | None: no invoice, amount, rate, tax or payment is stored | |

## 3. Endpoints

GET unless stated. POST bodies are JSON `{year, month}`. Every response the code uses carries
`success`, except `health` and the ones marked unused.

| Endpoint | Parameters | Fields relied on | Callers |
| :-- | :-- | :-- | :-- |
| `health` | none | `status` (`healthy`, `unhealthy`), `ping_ms` (nullable) | client, admin, own site |
| `usage` | `year`, `month` | `request_count`, `total_time_ms`, `avg_response_ms` | client, own site |
| `usage/daily` | `days` (30) | `daily[]`: `date`, `request_count`; newest first | client |
| `invoice` | `year`, `month` | `invoice` object, below | client, admin, own site, payment code |
| `invoices` | none | `invoices[]`: `period{year,month}`, `status`, `request_count`, `base_rent_usd`, `overage_amount`, `r2_overage_amount`, `total_usd` | client, admin, own site |
| POST `invoice/mark-paid` | body | `success`, `error` | payment code, admin, own site |
| POST `invoice/mark-unpaid` | body | `success`, `error` | admin, own site |
| POST `invoice/generate` | body | not read | accepted by the server code; no screen sends it (`Admin:4175`, `:4245`) |
| `r2/estimate` | `year`, `month` | `estimate{storage_gb_used, within_free_tier}` | admin, own site |
| `redis/usage` | `year`, `month` | `enabled`, `estimate{commands_used, total_usd, command_cost_usd, peak_gb_used, storage_cost_usd}` | admin, own site |
| `r2/usage`, `r2/usage/daily`, `r2/summary`, `redis/usage/daily` | `year,month` or `days` | unused | library methods only (`lib:65-93`), allowed by the client proxy |
| `r2/live`, `redis/live` | unknown | unused | allowed by the client proxy only (`Users:1740-1741`) |

`invoice` object: `status`, `period{year,month}`, `paid_at`, `total_usd`, `base_rent_usd`,
`request_count`, `free_quota`, `overage_requests`, `overage_amount`, `total_time_ms`,
`avg_response_ms`, `r2_overage_amount`, `r2_storage_cost`, `r2_class_a_cost`,
`r2_class_b_cost`, `redis_amount`, `redis_command_cost`, `redis_storage_cost`
(`uview:424-548`, `views/admin/dashboard.php:1427-1435`). Admin code also falls back to
`total_amount` (`aview:1011`, `:1112`).

## 4. Who calls it

| Caller | What | Source |
| :-- | :-- | :-- |
| Client page `users/db_monitor` | Health, usage, 30-day chart, current invoice, cost breakdown, estimator, history, Pay | `Users:1336-1353`, `uview` |
| Client proxy `users/db_monitor_proxy?ep=` | Endpoint allow-list; forwards every query parameter, and the body on POST | `Users:1719-1783` |
| Admin users list | Assign URL and secret; per-client modal with month navigation, history, mark paid or unpaid | `Admin:4073-4102`, `aview:392-402`, `:1043-1199` |
| Admin dashboard "Client Overview" | All clients, current month: health, requests, overage, average ms, total, status, actions | `views/admin/dashboard.php:1402-1485` |
| Admin proxy and action | `admin/monitor_proxy/{id}`, `admin/monitor_action/{id}` | `Admin:4106-4208` |
| Admin status bar for the company site | `admin/creativlab_monitor_data`, `..._action` through `lib` | `Admin:4213-4254`, `aview:998-1037` |
| Razorpay verify, Cashfree return and webhook | Fetch invoice, mark paid | `Users:1497-1548`, `:1665-1717`, PC:1090-1137 |

No cron job, email or SMS exists for hosting. Admin routes require role `admin`
(`Admin:9`), client routes role `user` (`Users:12`); the webhook has a signature only.

`views/users/probe/arknox-probe.txt`, downloaded from `users/cost_probe` (`Users:1328-1332`), is a
separate PHP script a client installs to measure traffic. It does not call the monitor API.

## 5. States and calculations

| Status | Meaning in the UI |
| :-- | :-- |
| `accumulating` | Month in progress; no Pay or Mark buttons |
| `unpaid` | Payable |
| `paid` | `paid_at` shown; admin can revert to unpaid |
| `pending` or other | Admin code's fallback when `status` is missing (`aview:1110`) |

The monitor server owns invoices, their amounts and their status. No due date, overdue state,
late fee, partial payment, refund or invoice number appears in the legacy code.

- Currency: `total_usd` and the `*_usd` fields are treated as USD. Admin screens show `$`;
  the client screen converts to INR in the browser (`uview:313-316`).
- Rate: USD to INR from ExchangeRate-API open access, then Frankfurter; cached one hour in the
  temp directory; values of 50 or less rejected; then stale cache; then 84.0 (`Users:1357-1412`).
- Charge: `base = round(total_usd * rate, 2)`, `tax = round(base * 0.18, 2)`. GST 18% is added
  for every client (`Users:1449-1454`, `:1583-1588`). Razorpay paise are truncated by `(int)`.
- Admin dashboard shows base rent 7 USD when the field is missing
  (`views/admin/dashboard.php:1433`).
- Estimator only: activity 0.0002 USD per request above `free_quota`, server time 0.40 USD per
  hour, usage charge is the higher of the two, plus rent, files and cache (`uview:528-651`).

## 6. Payment and marking paid

The client picks Cashfree or Razorpay (the active keys in settings) for one `year, month`.

| Path | Flow | Source |
| :-- | :-- | :-- |
| Razorpay | Server fetches the invoice, converts, creates an INR order with `year, month, user_id` notes. Browser posts the signature; server checks HMAC and the order notes, then calls `mark-paid` | `Users:1414-1548` |
| Cashfree | Server creates an order with id `DBMON_{userId}_{year}_{month}_{time}` (orders API 2023-08-01). The return URL asks Cashfree for the order; `PAID` leads to `mark-paid` | `Users:1550-1717` |
| Cashfree webhook | Signature checked; `PAYMENT_SUCCESS_WEBHOOK` with a `DBMON_` id calls `mark-paid` | PC:1090-1137 |
| Manual | Admin presses Mark Paid. No proof, method, amount or reason is recorded | `Admin:4158-4208` |

There is no offline or bank-transfer flow and no receipt for hosting.

## 7. Failure handling

| Case | Behaviour | Source |
| :-- | :-- | :-- |
| Timeouts | Library 8 s, admin proxy 10 s, client proxy 15 s, payment helpers 10 s; no retry | |
| Unreachable | Admin proxy 503 with cURL error; client proxy 200 with `success:false`; library `{error}` | `Admin:4147`, `Users:1776`, `lib:129-132` |
| Non-JSON or error status | Proxies pass the body and status through; library ignores the status unless decoding fails | `Admin:4153`, `lib:132` |
| Invoice fetch fails or total is 0 | No order created | `Users:1436-1447` |
| `mark-paid` fails after payment | Ignored, never retried. Razorpay answers `success:true` anyway, Cashfree return flashes success, webhook answers `ok` | `Users:1545-1547`, `:1707-1708`, PC:1131-1136 |

## 8. Security holes (do not carry over)

| Severity | Hole | Where |
| :-- | :-- | :-- |
| High | TLS verification off on calls that carry the secret, including mark-paid | `Admin:4139`, `:4190` |
| High | Admin proxy appends any `ep` to any stored URL and returns the raw response (SSRF). URL check accepts non-HTTP schemes such as `file://`, and cURL protocols are not restricted | `Admin:4081`, `:4119-4154` |
| High | Fields returned by a client's server are written into `innerHTML`: a hosted site can run script in an admin session | `views/admin/dashboard.php:1381`, `:1420`, `aview:1005-1017`, `:1129-1136`, `uview:333-505` |
| High | Full secret printed in the admin users page, both as text and in an `onclick` (the JSON endpoint that masks it has no caller) | `aview:269-273`, `:393`, `Admin:4100` |
| High, untested | Cashfree return checks only the start of `order_id`, then puts it unencoded into the API path; a crafted value may reach another paid order and mark an arbitrary month paid | `Users:1674-1707` |
| Medium | No CSRF protection on assign, action and order endpoints (session cookie is `SameSite=Lax`) | `config/config.php:390`, `:462` |
| Medium | Secrets stored in plain text | `migrations/arknox_monitor_secret.sql` |
| Medium | Redirects followed while sending the custom token header | `lib:112`, `:114` |
| Medium | Exchange-rate call that sets the price has TLS off | `Users:1387` |
| Medium | cURL and gateway error texts returned to the client | `Users:1493`, `:1777` |
| Low | Client proxy forwards arbitrary query parameters and POST bodies | `Users:1749-1763` |
| Low | Database row ids in URLs, gateway order ids, receipts and notes | `Users:1472-1473`, `:1601`, `:1613` |

## 9. Bugs (do not carry over)

- Create-order does not check invoice status: a paid month can be charged again, and the
  running month can be paid at its partial total and marked paid (`Users:1428-1447`,
  `:1565-1580`). Only the browser hides the button (`uview:436-447`, `:678`).
- Paid amount is never compared with the current invoice before `mark-paid`.
- A lost Razorpay browser callback leaves money captured and the invoice unpaid (no webhook).
- A payment and its `mark-paid` leave no local record, so neither can be reconciled.
- Admin can save an empty secret over an existing one without warning (`Admin:4078-4087`).
- A missing exchange-rate service silently charges at 84.0.

## 10. Third-party or licensed code

- `mdakashhossain1/arknox-monitor`: MIT per `composer.lock`; the account name suggests it is the
  user's own. Confirm.
- Razorpay PHP SDK (`third_party/vendor`), Razorpay and Cashfree browser SDKs, Chart.js,
  SweetAlert, jQuery/Bootstrap (SB Admin 2 theme), Font Awesome. None is needed for the port
  except gateway SDKs or APIs.
- Exchange-rate APIs: check their usage and attribution terms before relying on them.

## 11. Requirements that follow for the new platform

- The Rust API is the only caller. No generic proxy: one typed call per endpoint, fixed paths,
  TLS on, no redirects, HTTPS URLs only, private addresses blocked, response size and schema
  checked, values rendered as text.
- Secret encrypted at rest, write-only in the UI. Staff and clients see sites by `pid`;
  ownership checked on every request.
- "Received" and "pending" come from `invoices` (`paid`, `unpaid`; `accumulating` shown as in
  progress). Keep a local record per site and period (amount in minor units, currency, rate,
  tax, gateway payment, `paid_at`), unique on site plus period.
- The local verified payment is the truth; `mark-paid` is sent from an outbox with retries until
  `success`. The remote flag lives on the client's server, so reconcile and flag differences
  instead of trusting it for money received.
- Cache monitor responses so staff overview pages survive slow or dead sites, showing the age.
- Months marked paid before the port have no amount or method here; show them as such.

## 12. Unknown from this repo (questions for the user)

1. May we read the `arknox-monitor` package repository? Needed for exact responses, error
   statuses, and how and when invoices are generated.
2. Do all hosted sites run the same package version? Are there non-Laravel sites?
3. What is the unit of `total_usd`: USD? What is the "INR total" field, and which amount and
   rate should be charged?
4. Does `EnforcePaymentStatus` suspend an unpaid site? After how long, and can staff override?
5. Is `mark-paid` safe to repeat? What happens for an `accumulating` or missing month?
6. Is GST 18% right for every client, and are prices tax-exclusive? What applies outside India?
7. Which gateways and currencies for Hosting? Is bank transfer or cash needed?
8. Can one client have several sites? (Legacy allows one.)
9. Were any invoices paid outside the gateways, and is there a record to import?
10. Is the company's own site listed as an ordinary hosted site, or left out?
11. Do the cost probe and estimator belong in Hosting?

## Decided by the user (2026-12-13)

- The feature is called "Hosting". It is the company's own hosting service.
- The monitor API stays as it is. The new platform reads it and shows payments received and
  pending, to the client and to staff.
- We collect the money ourselves through the platform's gateways. Nothing new is built
  inside the monitor; we only call its API.
- A client can be in any country, pays in their local currency, and the company receives
  rupees.
- Days 1 to 5 of the month are the grace period. After the 5th an unpaid site stops working
  automatically.
- `total_usd` is the source amount. It is converted to the client's currency with the live
  rate at the time of payment, and tax is added on top. The monitor's `total_inr` is not used.
  Each payment stores the USD amount, the rate with its source and time, the tax and the
  amount charged.

## Decided by the user (2026-12-19)

Approved, but work on Hosting stays paused until the user attaches the `arknox-monitor`
repository to the project.

- A client can have many hosted sites (answers question 8).
- The company's own site is not in the hosting list (question 10).
- No cost probe or estimator for now (question 11).
- Payments made outside the gateways are imported where a record exists (question 9).
- Payment starts with bank transfer (question 7).
- Migration cutoff: the first day of the month after launch.
- Tax is not settled: GST and tax outside India wait for the user's CA (question 6). The tax
  steps above stay a proposal until then.

## What the monitor does (read from the package, commit 8aae210)

- `GET invoices` lists past months only; `GET invoice` for the current month returns
  `accumulating`. Statuses of a past month are `pending`, `unpaid` or `paid`.
- Amounts are `total_usd` and `total_inr`. `total_inr` uses a fixed rate set on each site
  (default 95). No tax is included.
- A month falls due on the 1st of the next month. The site locks (503) at due date plus
  `grace_days` (default 5), in the site's own time zone. Both the lock and the grace days can
  be changed or turned off per site.
- Every unpaid past month must be marked paid before the site unlocks.
- `mark-paid` clears the lock cache of the server that received it; other servers can lag by
  up to the cache time (5 minutes, or 6 hours with a shared cache store).
- A `pending` invoice is recalculated on every read, so we store the amount when a payment
  starts.
- Visitors of an overdue or locked site are not told that payment is due, so the reminder has
  to come from us (email and panel notification).

## Proposed for the new platform

- Only the Rust API calls the monitor: TLS on, fixed endpoints, token stored encrypted and
  never shown again.
- Our own payment record is the truth for money; the remote "paid" flag mirrors it, with retry
  until the site confirms. A paid or still accumulating month cannot be charged.
- A client organization may have several hosted sites.

## Backend security requirements (from review, 2026-12-13)

- The server computes amount, tax, currency and rate. An amount sent by a browser is ignored.
- `total_usd` comes from a server the client controls. Keep the expected rates per site, reject
  negative or non-finite values, hold amounts far from the site's history for staff review, and
  store the amount when a payment starts.
- Only our payment records count as money received. A remote `paid` month without a record is
  a mismatch for staff, except months before the migration cutoff (the first day of the month
  after launch, decided 2026-12-19).
- Monitor calls: HTTPS on an allowed port, no redirects, private and metadata addresses blocked
  after DNS resolution, connection made to the checked address, timeouts and a size limit.
- A stored token is never sent to a different origin. It is encrypted, never returned or logged.
- One open payment per site and month, enforced by a database constraint. `mark-paid` is sent
  from an outbox after verified money.
- Webhooks: verify the signature on the raw body and match order, amount and currency. A return
  URL never marks anything paid. Poll to recover lost webhooks.
- Every endpoint checks the role and that the site belongs to the organization. Rate-limit
  connection tests, sync, transfer submission and order creation.
- Rich text is sanitised on the server and again where it is rendered, including email.

## Short and extra payments (decided by the user, 2026-12-13)

- Money received below the month's charged amount does not mark the month paid. It is recorded
  as a part payment, the balance stays owed, and `mark-paid` is not sent to the monitor.
- Money received above it becomes an advance against the next bill.
- Each payment covers `received / (rate × (1 + tax))` US dollars of the bill, at its own rate
  and tax. The balance is kept in US dollars and converted at the live rate when it is paid. A
  payment of the full charged amount covers the month exactly, with no rounding remainder.
- To confirm before invoices are built: the CA's view on tax for an advance.

## Build plan (decided 1 Jan 2027: pay from balance, old structure kept)

The monitor keeps owning invoices and the paid flag; the platform never stores a parallel invoice.
Each hosted site works like a monthly service (`billing/services.rs` is the template): the site
owns one project, and each finished month becomes an instalment of that project, so paying,
balance, bank transfer, receipts, reminders and reversals all come from the existing billing code.

1. Migration: `hosting_sites` (pid, organization, name, monitor URL, secret sealed with
   `secrets.rs`, status) and `hosting_bills` (site, year, month, USD minor units, rate with source
   and time, tax, instalment, `remote_paid_at`, unique on site + period).
2. `hosting.rs` monitor client: HTTPS only, no redirects, private addresses blocked, 8 s timeout,
   size cap, typed parse of `health`, `usage`, `usage/daily`, `invoice`, `invoices`,
   `invoice/mark-paid`. Secret sent as `X-Monitor-Token`, never returned.
3. Daily job `hosting.bills`: for each active site, fetch `invoices`; for every past month with
   status `unpaid` and no local bill, convert `total_usd` at the live rate, add tax per the tax
   settings, create the instalment (as `bill_one` does) and mail the pay link.
4. Payment hook: when such an instalment becomes paid, queue `hosting.mark_paid` on the jobs
   outbox; it calls `invoice/mark-paid` and retries until `success`, then sets `remote_paid_at`.
   A daily reconcile lists bills paid here but unpaid there (and the reverse) for staff.
5. Client API (ownership checked by organization): list sites, site detail (health, usage,
   30-day chart, current month as `accumulating`, history with pay state). Staff API: assign,
   change URL, replace secret (write-only), remove, overview of all sites with cached answers.
6. Panel: replace `hosting/sample.ts` with the API, keep the screens. Admin: replace
   `mockHosting.ts`; add the site assignment dialog on the client page.
7. Tests for the client (blocked URLs, oversize, bad JSON), idempotent billing, the mark-paid
   outbox and ownership, before any deploy.

Grace rule: days 1 to 5 are grace; the monitor stops an unpaid site after the 5th. Tax outside
India waits for the CA (see above); until then bills carry the tax of the client's billing profile.
