# Billing backend, first slice: technical design

Status: every step of the build order is built, the panel and admin screens included, with the
reversal button in the admin. The hold on exchange rates that jump (decision 13) is built
in the API and in the admin app (Billing > Approvals). The
decisions at the end are approved, and "As built" lists where the API differs from this design.
Business rules come from `projects-billing.md`,
`balance.md`, `hosting.md` and `jobs.md`. Screen data contracts are `apps/panel/src/{projects,balance}/types.ts`
and `apps/admin/src/data/{types,balance}.ts`.

## Recommendation

Build billing inside the existing API, in the same database. Money moves only through two
append-only records (the balance ledger and project payments), and PostgreSQL itself refuses a
negative balance, an over-paid instalment and a repeated request. One row lock per organization
serialises every money command. Reuse staff permissions, step-up, `audit_logs`, `coded_error`,
`ts-rs` and Loco tasks. No new service, queue or table-per-status.

## Scope

In, in order: (1) ledger and client balance, (2) projects, amount changes, instalments and
payments, (3) the panel and admin endpoints for both, staff recording a payment, auto-pay.

Out, each with a seam:

| Later | Seam left now |
| :--- | :--- |
| Bank transfer proof and approval | `bank_references`; `source_key`; `reserved(instalment)` returns 0; empty `transfers` |
| Razorpay, Cashfree | `source_key` unique (`razorpay:<payment id>`); `method` is free text; the ledger kind `deposit`. Razorpay is built in test mode (2026-12-19): `payments-razorpay.md` |
| Hosting | ledger kind `hosting`; `auto_pay_hosting`; auto-pay takes a list of bills, projects being the first source |
| Cloud Tasks and Scheduler | `settle` is one function, called by requests and by a Loco task |
| Email | `project_notices` rows are what an email is later made from |
| Invoices | each payment already stores amount, tax, rate and currency |

## Core and service

| Part | Owner |
| :--- | :--- |
| Organizations, memberships, sessions, staff, permissions, step-up, audit log | Platform core (exists) |
| Money arithmetic, balance ledger, auto-pay, tax setting | Billing (platform module; Hosting uses it too) |
| Projects, changes, instalments, project payments, notices | Projects service, on top of Billing |

Core changes: `organizations.billing_email`; `audit_logs.balance_before`, `balance_after`;
`organization_id` on `StaffEvent`.

**Deploying alone later.** Billing, Projects and Hosting payments must stay one deploy unit and
one database, because a deduction and its bill are one transaction. That unit can run as the same
binary with only its routes, behind the same `/api` path. With its own database it would also
need from core: an internal "who is this session and what is their role in this organization"
call, an audit intake, and `organization_pid` in place of the foreign key. Build none of this now.

## Code layout (in `apps/api/src`)

| Path | Holds |
| :--- | :--- |
| `money.rs` | currency allow-list with minor digits, tax, inverse tax, conversion |
| `exchange_rates.rs`, `models/exchange_rates.rs` | daily rate fetch and the stored rates (step 10) |
| `billing.rs` | money commands: lock, record payment, balance change, `settle` |
| `models/{billing_profiles,balance_entries,projects,instalments,project_payments}.rs` | queries |
| `controllers/billing.rs` | panel routes |
| `controllers/admin/{billing,balances,projects}.rs` | staff routes |
| `dtos/billing.rs` | request and response types, `ts-rs` |
| `tasks/billing_autopay.rs` | due-date run, rates fetched first |
| `tasks/exchange_rates.rs` | rate fetch alone |

Each billing table is written only by `billing.rs` and its models.

## Money rules

- Amounts are `bigint` minor units with an ISO currency code. JSON numbers. One operation is at
  most 10^13 minor units and a balance at most 9 x 10^15, so JavaScript stays exact.
- Currency allow-list in `money.rs`: INR, USD, EUR, GBP, AED, SAR, JPY, CAD, AUD, SGD (the
  admin's current list), each with its minor digits (JPY 0). Arithmetic is integer, `i128`
  inside.
- Rates of tax are basis points. `T(x) = round_half_up(x * bp / 10000)`.
- **Tax on part payments is cumulative.** For an instalment with `c` already covered, covering
  `a` more costs `a + T(c + a) - T(c)`. The parts therefore always add up to `T(amount)`.
- **Money to pre-tax.** For `g` available, take the largest `a <= open` whose cost is `<= g`.
  Some `g` are not reachable; at most 1 minor unit is left and it stays in the balance.
- **Conversion** (USD bill, other balance): a full payment costs `round_half_up(usd_gross * rate)`.
  A short balance is used completely and credits `floor(local / rate)` US cents, then the rule
  above. Credited amounts round down.

## Tax stays configurable

- `billing_settings.tax_rate_bp` (starts at 1800) is copied to `projects.tax_rate_bp` at
  creation. Every payment stores its rate and tax.
- The balance holds gross money with no tax split. Tax is recorded when money is applied to a
  bill. If the CA requires a receipt voucher for advances, that is a new document read from
  ledger credits; the ledger does not change.
- If exports are zero rated, only the choice of rate at project creation changes.

## Tables

One migration for the ledger and one for projects, raw SQL like `staff_auth`. Times are
`timestamptz` UTC; due and paid days are `date`. Actors are copied as `by_pid` and `by_name`
(no foreign key to staff or users, as in `audit_logs`). Billing foreign keys are
`ON DELETE RESTRICT`. Rows with no `pid` are never referred to from outside.

"Append only" means a trigger rejects `UPDATE`, `DELETE` and `TRUNCATE`.

### Ledger

**organizations** (core), add `billing_email?`, unique on `lower(billing_email)` when set.

**billing_settings**: `id smallint` primary key checked `= 1`, `tax_rate_bp` checked 0..10000,
`time_zone` (default `Asia/Kolkata`, the billing day of decision 4; the totals view reads it),
`updated_at`. The migration inserts the row.

**billing_profiles**: `organization_id` primary key and FK, `auto_pay_hosting` default true,
`auto_pay_projects` default true. Created when first needed. It is also the money lock.

**balance_entries** (append only):

| Column | Rule |
| :--- | :--- |
| `id`, `pid` | `pid` unique |
| `organization_id` | FK to `billing_profiles` |
| `currency` | three capitals |
| `seq` | set by trigger |
| `amount` | signed, not 0 |
| `balance_after` | set by trigger; **check `>= 0`** and `<=` the cap |
| `kind` | `deposit`, `extra` (> 0); `project`, `hosting`, `refund`, `gateway_refund`, `dispute` (< 0); `adjustment`, `reversal` (either) |
| `payment_id?` | FK to `project_payments` (added by the second migration) |
| `subject?` | text copied at the time, for example "Shop website: Design" |
| `reason?` | required for `refund`, `adjustment`, `reversal` |
| `by_pid?`, `by_name`, `created_at` | empty name for auto-pay |
| `request_key?` | uuid, **unique** |
| `source_key?` | text, **unique** |

Constraints: **unique `(organization_id, currency, seq)`**; **unique `(payment_id, kind)`** where
`payment_id` is set; index `(organization_id, created_at, pid)`.

Insert trigger: lock the `billing_profiles` row (`FOR NO KEY UPDATE`), read the latest entry of
that organization and currency, set `seq` and `balance_after = previous + amount`. The
application never supplies either. There is no balance column that gets edited: the balance is
the last `balance_after`, and a test checks it equals the sum of `amount`.

### Projects

**projects**: `id`, `pid`, `organization_id` FK, `name` (2..150), `description` (plain text,
default empty), `currency`, `initial_amount` (> 0), `tax_rate_bp`, `status` (check `ongoing`,
`on_hold`, `completed`), `request_key` unique, `by_pid`, `by_name`, `created_at`. Unique
`(id, currency)`. A trigger rejects changes to organization, currency, first amount and tax rate,
and any delete.

**project_changes** (append only): `id`, `pid`, `project_id` FK, `delta` (not 0), `reason`
(3..500), `request_key` unique, `by_pid`, `by_name`, `created_at`.

**instalments**: `id`, `pid`, `project_id` FK, `title` (1..120), `amount` (> 0), `due_on?`,
`removed_at?`, `request_key?` unique, `created_at`. Unique `(id, project_id)`. A trigger rejects:
any change once fully covered; an amount below what is covered; removal when anything is
covered; delete.

**project_payments** (append only): `id`, `pid`, `number` (identity column, unique, shown as
`PAY-<number>`, never the row id), `project_id` and `currency` (composite FK to
`projects (id, currency)`), `amount` (pre-tax), `tax`, `tax_rate_bp`, `method`,
`reference?`, `paid_on`, `charged_currency?`, `charged_amount?`, `fx_rate?` (numeric),
`fx_source?`, `fx_at?` (charged fields all set or all empty), `by_pid?`, `by_name`,
`request_key?` unique, `source_key?` unique, `reverses_id?` unique,
`reason?`, `created_at`. Unique `(id, project_id)`.

A payment has `amount > 0` and `tax >= 0`. A reversal (`reverses_id` set, FK within the same
project) has a `reason`, is the exact negative of the payment and of each of its allocations, and
cannot itself be reversed. `charged_amount` has the sign of `amount`.

**payment_allocations** (append only): `id`, `payment_id`, `instalment_id`, `project_id`,
`amount` (not 0), `tax`. Composite FKs `(payment_id, project_id)` and
`(instalment_id, project_id)`, so money cannot cross projects. Unique
`(payment_id, instalment_id)`.

**bank_references** (append only): `reference_key` primary key (upper case, spaces and dashes
removed), `payment_id?`, `created_at`. Inserted in the transaction that records `bank_transfer`,
`upi` or `cheque`. A row can be deleted only once its payment is reversed, so the same bank money
can be recorded again on the right project. Transfers and deposits use the same table later.

**project_notices**: `id`, `pid`, `project_id` FK, `kind` (`amount_changed`,
`payment_received`), `amount?`, `from_amount?`, `to_amount?`, `method?`, `created_at`,
`read_at?` (read by the organization, not per person).

**project_totals** (view): per project `total` (first amount plus changes), `paid`, `scheduled`,
`overdue`, `next_due`. Lists sort and page on it; no total is stored. It reads the billing time
zone as one value, never as a join: the planner guesses hundreds of settings rows for a join, and
then compiles (JIT) every list with totals, which takes over a second.

### Invariants enforced by the database

| Risk | Guarantee |
| :--- | :--- |
| Balance below zero, concurrent spending | ledger trigger lock, `balance_after >= 0`, unique `seq` |
| Instalment paid twice | allocation trigger locks the instalment and keeps `0 <= sum <= amount`; refuses a removed one |
| Payment not matching its parts | deferred trigger: payment `amount` and `tax` equal the sums of its allocations at commit |
| Schedule or money above the total | deferred trigger on instalments and changes locks the project: live instalments `<=` total, total `> 0`. So paid `<=` total too |
| Same request twice | unique `request_key` |
| Same gateway payment or approval twice | unique `source_key` |
| Same bank money twice | `bank_references` |
| Two debits or two extra credits for one payment | unique `(payment_id, kind)` |
| Partial, repeated or moved reversal | unique `reverses_id`, reversal and allocation triggers |
| Stale snapshot passing a lock | unique `seq` on the ledger; the allocation and schedule triggers refuse repeatable read |

The application still checks first, so that the answer is a clear error code.

## Concurrency and idempotency

Every money or schedule command is one transaction, in this lock order:

1. staff row, through the existing `CurrentStaff::lock` (staff routes);
2. `billing_profiles` row of the organization, `FOR UPDATE` (insert if missing);
3. the bank reference of a payment or an approved transfer, when it has one;
4. project, then instalment, then payment counter and ledger (the triggers).

The lock is per organization, which is stricter than the "organization and currency" of
`balance.md` and cannot deadlock across currencies. Money commands run under read committed (the
default); the triggers refuse repeatable read.

`Idempotency-Key: <uuid>` is required on `POST` that creates a project, amount change,
instalment, split, payment or balance change. It is stored as `request_key`. A repeat with the
same target, amount and currency answers 200 and changes nothing; with different ones,
`idempotency_mismatch`. The app makes one key per opened form. For a balance change the repeat
still needs a fresh authenticator code, then returns the earlier result.

## Commands

**Record a payment** (staff). Input `amount` is pre-tax in project currency. The target owes
`open` pre-tax.

1. With `instalmentPid`: the target is that instalment (`already_paid` if covered). Without: it
   is the unscheduled part, and an instalment with the given title, due on `date`, is created.
2. `covered = min(amount, open)`, taxed cumulatively. Received is that cost plus `extra`.
3. `extra` is 0 unless `amount > open`, then
   `(amount + T(amount)) - (open + T(open))`. It becomes a ledger `extra`, in the charged
   currency when one was given (`floor(charged * extra / received)`), else the project currency.
4. Notice, audit `payment_recorded`, then `settle`.

Working from the pre-tax input means recording the exact remainder always settles the
instalment. The dialog's preview can differ from the stored tax by 1 minor unit.

This matches the approved dialog and "extra money goes to the balance". The client's "pay any
amount", oldest first, is the same command with a list of targets and comes with gateways.

**Balance change** (staff): `refund` (positive input, stored negative) or `adjustment` (signed).
Reason and code required. Audit with balance before and after. A credit runs `settle`.

**`settle(organization)`** (auto-pay). Skips if the projects switch is off. Takes instalments due
on or before today, of projects not on hold (completed ones included), with something open, by
due date then creation. For each: use `min(balance, cost)`; write a payment (`method` balance),
its allocation, the ledger debit of exactly that cost, audit `balance_deducted` (actor: the
system) and a notice. A second run finds nothing open, so it is safe to repeat.

It runs inside the same transaction after: money credited to the balance, a payment recorded,
auto-pay turned on, a project leaving hold, and an instalment added or changed with a due day
today or earlier.

"Today" is the day in one company billing time zone (open question 4).

**Different currency.** The balance in the bill's currency is used first. Converted balances pay
only USD bills (`balance.md`). Until the rate step is built, or when no fresh rate is available,
converted bills are skipped and nothing is guessed. The rate is fetched before the lock is taken.

## Access

| Action | Who | Step-up |
| :--- | :--- | :--- |
| Panel: view projects, balance, notices; change auto-pay | organization Owner or Admin | no |
| Staff: view and manage projects, instalments, payments, balances, clients | `Billing` (Owner, Finance) | no |
| Staff: balance refund or adjustment | `AdjustBalance` (Owner) | code |
| Staff: tax rate | `ManageSettings` (Owner) | no |
| Staff recording a payment that credits the balance | open question 1 | |

Panel routes use the existing `find_for_member` and `can_manage` pattern: a stranger gets
`not_found`, a Member `forbidden`. Every project, instalment and notice query is filtered by the
organization; a `pid` from another one is `not_found`. Staff routes use `gate` and sit behind the
admin proxy; Support gets 404. Nested `pid`s must belong to their parent. CSRF is covered by the
existing header-mode protection. Panel responses never carry staff names, internal reasons or
`by_pid`.

## Audit

Written in the same transaction, with `organization_id`, IP, `amount`, `currency`, and
`balance_before` and `balance_after` when the ledger moved.

| Event | Action |
| :--- | :--- |
| Project created, edited, status changed | `project_created`, `project_updated`, `project_status_changed` |
| Amount change | `amount_changed` (with reason) |
| Instalment added, edited, split, removed | `instalments_changed` |
| Payment recorded | `payment_recorded` |
| Refund, adjustment | `balance_refunded`, `balance_adjusted` (with reason) |
| Tax rate saved | `settings_updated`, target `tax` |
| Auto-pay switch, by a client | `auto_pay_changed` (new), target such as `projects:on` |
| Auto-pay deduction | `balance_deducted` (new) |
| Gateway payment not credited; added to the balance or marked refunded by staff | `gateway_payment_uncredited`, `gateway_payment_credited`, `gateway_payment_refunded` |
| Gateway refund or dispute reported; taken back from the balance or closed by an Owner | `gateway_payment_reversed`, `gateway_reversal_taken_back`, `gateway_reversal_closed` |
| Exchange rate held, confirmed, rejected (decision 13) | `exchange_rate_held`, `exchange_rate_confirmed`, `exchange_rate_rejected` |

The two new names go into `audit_logs.rs`, the admin `auditActions` and en, hi and ar messages.

## Endpoints

JSON in camelCase. Errors are `{"error": "<code>", "description": "..."}`; apps read the code.
Every route can answer `not_found` and `invalid_request`. Writes answer `{}` unless shown.

### Panel, under `/api/v1/organizations/{org}`

| Method and path | Request | Response | Errors |
| :--- | :--- | :--- | :--- |
| GET `/projects` | | `Project[]` | `forbidden` |
| GET `/balance` | | `Wallet` | `forbidden` |
| PUT `/balance/auto-pay` | `{hosting, projects}` | `Wallet` | `forbidden` |
| GET `/notifications` | | `ProjectNotification[]` | `forbidden` |
| POST `/notifications/read` | `{pids}` | `{}` | `forbidden` |

- `Project`: `pid, name, status, currency, agreedAt, initialAmount, taxBasisPoints, gateways: [],
  international: false, transfers: [], changes[{pid, at, delta, reason, billPeriod?}],
  instalments[], storeOrder?`. `storeOrder` is on every answer that names a project (`store.md`),
  `billPeriod` on what a monthly service's bill made (`seo-service.md`).
- `Instalment`: `pid, title, amount, dueOn?, covered, held, overdue, paid?{at, method,
  charged{amount, currency}, exchangeRate?}, fromBalance?{amount, charged}`. `covered` is
  pre-tax. `overdue` is the server's: not fully paid and due before the billing day.
- `Wallet`: `balances[{currency, amount}], autoPay{hosting, projects}, gateways: [],
  international: false, deposits: [], localPerUsd?, billingDay, entries[{pid, at, kind, amount,
  currency, after, method?, subject?, period?, storeOrder?, billPeriod?}]`. `billingDay` is today in the billing time zone
  (`YYYY-MM-DD`); the balance forecast and the auto-pay question go by it.

### Staff, under `/api/v1/admin`

| Method and path | Needs | Request | Response | Errors |
| :--- | :--- | :--- | :--- | :--- |
| GET `/clients` | Billing | | `Client[]` | |
| GET `/projects` | Billing | `ProjectQuery` as query (`pageSize` max 100) | `ProjectPage` | |
| POST `/projects` | Billing | `NewProjectInput` | `{pid}` | `invalid_name`, `invalid_amount`, `invalid_currency`, `over_unscheduled`, `client_exists`, `reference_required`, `reference_used` |
| GET `/projects/{pid}` | Billing | | `Project` | |
| PATCH `/projects/{pid}` | Billing | `{name, description}` | | `invalid_name` |
| POST `/projects/{pid}/status` | Billing | `{status}` | | `service_project`, `store_order_bill` |
| POST `/projects/{pid}/amount-changes` | Billing | `{delta, reason}` | | `invalid_amount`, `below_paid`, `below_scheduled`, `store_order_bill` |
| POST `/projects/{pid}/instalments` | Billing | `{title, amount, due?}` | | `invalid_amount`, `over_unscheduled`, `store_order_bill` |
| PUT `/projects/{pid}/instalments/{ipid}` | Billing | `{title, amount, due?}` | | above, `already_paid`, `below_paid` |
| POST `/projects/{pid}/instalments/{ipid}/split` | Billing | `{title, amount, due?}` | | `already_paid`, `below_paid`, `invalid_amount`, `store_order_bill` |
| DELETE `/projects/{pid}/instalments/{ipid}` | Billing | | | `already_paid`, `below_paid`, `store_order_bill` |
| POST `/projects/{pid}/payments` | Billing | `PaymentInput` | | `invalid_amount`, `invalid_date`, `invalid_currency`, `already_paid`, `reference_required`, `reference_used` |
| GET `/billing` | Billing | | `BillingOverview` | |
| GET `/balances` | Billing | | `BalanceSummary[]` | |
| GET `/balances/{client}` | Billing | | `ClientBalance` | |
| POST `/balances/{client}/changes` | AdjustBalance | `BalanceChange` | | `invalid_amount`, `invalid_currency`, `insufficient_balance`, `invalid_code`, `too_many_attempts` |
| GET `/settings/tax` | ManageSettings | | `{taxRate}` | |
| PUT `/settings/tax` | ManageSettings | `{rate}` | | `invalid_amount` |

- `Client` is an organization: `pid`, name, email (Owner's, else `billing_email`), `customer`
  (has a member). A new client in `NewProjectInput` creates an organization with
  `billing_email` and no member; an email already in use is `client_exists`.
- `Project`, `ProjectPage`, `ClientBalance`, `BalanceSummary` are the types in `apps/admin`.
  `agreedAmount` is the first amount. `pending` is what is still to be paid before tax, worked out
  as in the project lists (0 for a cancelled or refunded store order, `store.md`). `messages`
  come from notices (channel `notification`).
- `BillingOverview.transfers` is `[]` and `bankTransfer.on` is false in this slice. `due` lists
  ongoing projects.
- Ledger lists are returned whole for now; add a cursor before they grow large.
- A payment `date` after today is `invalid_date`. `Project.billingDay` is today in the billing time
  zone.
- What a payment charged in another currency is shared out over the bills it paid in proportion,
  and the shares add up to all of it.

### Error codes

| Code | HTTP | New |
| :--- | :--- | :--- |
| `invalid_request`, `invalid_name`, `invalid_amount`, `invalid_code` | 400 | |
| `reference_required` | 400 | |
| `invalid_currency`, `invalid_date` | 400 | yes |
| `forbidden` | 403 | |
| `not_found` | 404 | |
| `already_paid`, `below_paid`, `below_scheduled`, `over_unscheduled`, `insufficient_balance` | 409 | |
| `client_exists`, `reference_used`, `idempotency_mismatch` | 409 | yes |
| `store_order_bill`, `service_project` | 409 | yes |
| `already_decided` (a held exchange rate, decision 13) | 409 | yes |
| `too_many_attempts` | 429 | |

`rate_unavailable` is not returned in this slice: a missing rate only skips a converted bill.

## Where the UI has to change

Panel:

1. Status `onHold` becomes `on_hold`; method `bankTransfer` becomes `bank_transfer`; entry kind
   `instalment` becomes `project`.
2. `Wallet.currency` becomes `balances[]` (one balance per currency). Entries carry `after`.
3. `dueOn` may be missing (staff can leave a date off).
4. Totals use `covered`, not only `paid` and `fromBalance`, so a part paid in cash is counted.
5. `changes[].by` is not sent; `Project.tsx` shows it today.
6. Turning auto-pay on: the server pays what is due today or earlier; the confirmation counts
   only earlier days (`on < now`). Use `<=`. The server does the deduction, so `payOverdue.ts`
   goes. The forecast stays in the browser for display.
7. Forecast uses `localPerUsd` only when present; the rate provider needs a visible credit link.
8. Bank transfer, deposit and gateway actions stay hidden.

Admin:

1. `recordPayment`, `createProject`, `changeAmount`, instalment and balance calls send
   `Idempotency-Key`.
2. A reference is required for bank transfer, UPI and cheque, including a new project's advance,
   which has no reference field today (`advance.reference`).
3. New error codes and audit actions, with messages in en, hi and ar.
4. Remind and Resend wait for email; hide them. Transfers and deposits show empty.
5. Overdue comes from the server's billing day, not the browser's date.

## Background jobs

None on the queue. `cargo run -- task billing_autopay` runs `settle` for every organization with
something due, one transaction each. Until Cloud Scheduler exists (`jobs.md`), production must
run it daily by other means, or due-date deductions happen only when another trigger fires.

## Third parties and cost

Only the exchange rate, and only in the last build step. No other new paid service; the database
and host are unchanged.

| Option | Cost and limits (web search, 2026-12-13; confirm before coding) |
| :--- | :--- |
| **ExchangeRate-API open access** (recommended) | Free, no key. Updated once a day. Rate limited (threshold not published; 429 clears after 20 minutes). Attribution link required; caching allowed, redistribution not. [Docs](https://www.exchangerate-api.com/docs/free) |
| Frankfurter | Free, no key, fair use. Confirm AED and SAR at `/v2/currencies`. [Site](https://frankfurter.dev/) |

Use one provider, cache the answer, refuse a rate older than the maximum age, and store rate,
source and time on each converted payment. Legacy's fixed fallback rate is not carried over.

## Money tests, written before the code

Amounts are minor units; tax 18% unless said.

Arithmetic:

1. `T(2000000) = 360000`; `T(25) = 5` (4.5 rounds up); `T(2) = 0`; `T(3) = 1`; rate 0 gives 0.
2. Instalment 2000000, available 1000000: covers 847458, tax 152542, costs exactly 1000000.
   The rest covers 1152542 with tax 207458. Totals: 2000000 and 360000.
3. Available 3: covers 2, costs 2, 1 stays in the balance.
4. Any split of an amount into parts has tax summing to `T(amount)` (property test).
5. USD 10000 at 95 into an INR balance: full cost 1121000. With 500000: debit 500000, credit
   4460 cents, tax 803.
6. JPY has no minor digits; a currency outside the list is refused.
7. Amounts 0, negative, above the cap and overflow are refused.

Ledger (database):

8. A debit of 1 more than the balance fails; so does a debit on an empty currency.
9. Twenty parallel debits of 100 against 1000: exactly 10 succeed, balance 0.
10. `seq` is gapless and `balance_after` equals the running sum; a supplied value is overwritten.
11. Two currencies and two organizations never affect each other.
12. `UPDATE`, `DELETE`, `TRUNCATE` on ledger, payments, allocations and changes fail.
13. A repeated `request_key` or `source_key` fails; a second debit for one payment fails.

Payments and schedule:

14. Instalment 2000000 paid in full: payment 2000000 + 360000, state paid.
15. Two parallel full payments of it: one applies; the other is `already_paid`; no double credit.
16. An allocation written directly beyond the instalment amount fails in the database.
17. Staff records 2500000 against it: covered 2000000, ledger `extra` 590000.
18. Same, charged USD 30000: `extra` is USD 6000.
19. Unscheduled payment creates a paid instalment; beyond the unscheduled part goes to balance.
20. Same key twice (also in parallel): one payment. Same key, other amount:
    `idempotency_mismatch`.
21. The same bank reference on two projects: `reference_used`, nothing written.
22. Reduce total below paid: `below_paid`; below scheduled: `below_scheduled`; the first amount
    is unchanged after any change.
23. Parallel amount reduction and instalment addition never leave scheduled above total.
24. A paid instalment cannot be edited, split or removed; a partly paid one cannot go below
    covered or be removed; splitting keeps the sum.
25. Changing the tax setting leaves existing projects and payments unchanged.

Auto-pay:

26. Balance 3000000, two due instalments of 2000000: the older is paid (2360000), the newer
    gets the remaining 640000 (covers 542373, tax 97627), balance 0.
27. Run twice, and twice in parallel: the second changes nothing.
28. Not due tomorrow or undated; on hold is skipped; completed is paid; switch off skips.
29. Leaving hold, turning the switch on and a credit each pay what is due at once.
30. Parallel refund and auto-pay never make the balance negative.
31. Converted: fresh rate pays a USD bill; stale or missing rate pays nothing; a non-USD bill is
    never converted; same-currency balance is used first.

Access:

32. Member `forbidden`; other organization and unknown `pid` `not_found`; signed out 401.
33. Support and wrong session get 404 on every staff billing route; Finance gets 404 on balance
    changes; a missing or reused code changes nothing.
34. No response has a row id. `public_ids.rs` treats any key ending in "id" with a number as a
    leak, which would flag `paid`; match `id`, `Id` and `_id` instead.
35. No panel response contains a staff name or an internal reason.
36. Each command writes exactly one audit row per event with amounts and balances; a failed
    command writes no money row and no audit row.

## As built (steps 2, 3 and 5 to 8)

Where this differs from the text above, this is what the API does. The screens follow it in step 9.

### Reversal

`POST /api/v1/admin/projects/{pid}/payments/{paymentPid}/reversal`, `{reason, code}` with an
`Idempotency-Key`. Needs `AdjustBalance` (Owner). `reason` is 3..500. Errors: `not_found`,
`invalid_request`, `invalid_code`, `too_many_attempts`, `already_reversed` (409, new, also for
reversing a reversal), `insufficient_balance`, `idempotency_mismatch`.

- If the payment's extra has been spent by auto-pay, the newest later deductions in that currency
  are reversed too, each as its own reversal, until the extra can be taken back. If a refund or a
  negative adjustment after the extra left the balance in that currency below the extra, nothing
  is reversed and the answer is `insufficient_balance`, even when later credits have made up the
  difference. A payment that brought its own money (a gateway payment or an approved bank
  transfer) is no such deduction and is never reversed this way.
- Every bill a reversal leaves owed (those the payment covered and those of the reopened
  deductions) is held from auto-pay: the daily task and every trigger skip it. It stays overdue,
  payable and recordable as usual. The hold ends when the bill is fully paid or staff release it,
  and a split gives the new part the same hold. Column `instalments.held_at`.
- `POST /api/v1/admin/projects/{pid}/instalments/{instalment}/release`, no body, needs `Billing`.
  It runs `settle` at once, so a due bill is paid then if the balance and the switches allow.
  Releasing a bill that is not held answers 200 and changes nothing; a paid one is
  `already_paid`. Audit `instalments_changed`, target `<project>; released <title>`.
- An instalment created by an unscheduled payment (`instalments.unscheduled`) is removed when
  that payment is reversed.
- Tax of a new part is `T(covered after)` minus the tax recorded on the instalment, never below 0.
- New audit action `payment_reversed` and notice kind `payment_reversed` (migration
  `m20261213_000004_reversal_notice`). The admin needs the action name, the message kind, the
  balance entry kind `reversal` and messages in en, hi and ar; so does the panel for the
  notification.
- The reversal notice and audit row give all the money the payment brought, in the project's
  currency. For a charged payment with an extra it is worked out from the stored charged amount
  and `fx_rate`.

### Requests

- `PaymentInput` also takes `code`. It is required when the record would credit the balance;
  without it the answer is `invalid_code`. A repeat of a recorded payment answers 200 without
  spending a code, also when both copies arrive at once. The code is spent only when the payment
  is saved; a wrong code still counts as an attempt. `charged.currency` equal to the project currency is `invalid_currency`.
  A bank transfer, UPI or cheque reference must be ASCII.
- `Idempotency-Key` missing or not a UUID is `invalid_request`.
- Method must be `razorpay`, `cashfree`, `bank_transfer`, `upi`, `card`, `cash`, `cheque` or
  `other`. A bad title or reason is `invalid_request`.
- A payment without `instalmentPid` when nothing is unscheduled is `already_paid`.
- Splitting off the whole instalment or more is `invalid_amount`.
- `GET /projects` defaults: `status=ongoing`, `sort=nextDue`, `page=1`, `pageSize=20`. Rows
  without a next due date sort last in both directions.
- `client_exists` covers a billing email and the address of any registered user.
- Creating a project with an advance runs `settle` once, after the advance and every instalment
  are in, so the oldest bill is paid first.
- The panel writes (`PUT .../balance/auto-pay`, `POST .../notifications/read`) are rate limited
  per client address with the sign-in limits, on a counter of their own: 429
  `too_many_attempts` with `Retry-After`.

### Responses

- Admin and panel instalments add `held: boolean`. The admin needs a held label and a release
  button, the panel a held label, in en, hi and ar.
- Balance entries are newest first by the order they were written, not by `createdAt`.
- `number` (`PAY-<n>`) comes from `payment_counter`, not from the row id: one series, never
  reused. Row ids start at a random point above 1,000,000.
- Admin `Payment` adds `reverses?`, `reversedBy?` and `reason?` (set on the reversal). A
  reversal has negative `amount`, `tax`, `charged.amount` and `extra.amount`, and its
  `applications` are negative. `by` is empty for auto-pay.
- Admin `Project.messages` are notices only: channel `notification`, status `delivered`, `to`
  the client's address.
- Admin balance entries have no `period`.
- Panel `Wallet` omits `localPerUsd`.
- Panel `Instalment.paid.at` is the paid day (`YYYY-MM-DD`). `paid.charged` is the money
  including tax, in the charged currency when every payment of the instalment used it, else in
  the project currency. `fromBalance.charged` includes tax.
- Panel notification kinds stay `amountChanged` and `paymentReceived`, plus `paymentReversed`.
  Their `amount` includes tax and any extra in the project currency.
- `fx_rate` is charged currency per unit of the project currency (the panel's `exchangeRate`),
  kept to 18 decimals; the admin's `charged.rate` is its inverse.

### Audit

- `payment_recorded` and `payment_reversed` hold the received amount in the project's currency.
  The target adds `; charged USD 300.01`, and `; removed <title>` for a removed instalment. A
  balance in another currency cannot go in the balance columns, so the target says
  `; balance USD 0.00>60.00`.
- Other targets say what changed: `<project>; tax 1800` (the rate copied, in basis points) on
  creation, `<project>; ongoing>on_hold`, `<project>; added Design INR 20.00 2030-01-05`,
  `...; <old title amount date>><new>`, `...; split <old> into <amount left> and <new part>`,
  `...; removed <title amount date>`, and `tax 1800>500` for the setting. `-` is no due date.

### Code

`billing.rs` has `billing/payments.rs` and `billing/projects.rs`; response building is in
`views/billing.rs`. The `reserved(instalment)` seam is not written; `settle` is where it goes.

## As built (step 9)

- Panel: projects, balance, notifications and auto-pay read the API (`projects/source.ts`,
  `balance/source.ts`); the sample sources and `payOverdue.ts` are gone. Pay and add-money buttons
  appear only when the server offers a gateway or bank transfer, so they stay hidden now. The
  balance forecast pays each bill only from the balance in its own currency, skips undated and
  held bills, and counts a bill due today as payable at once. Hosting is still sample data, so only
  the hosting pages put hosting bills in the forecast.
- Admin: `data/billingApi.ts` covers projects, billing and balances. Every create, amount change,
  new instalment, split, payment and balance change sends one `Idempotency-Key` per opened form.
  A reference is required for bank transfer, UPI and cheque, including a new project's advance; a
  payment above what is owed asks for the authenticator code. Held instalments show a label and a
  release action. Built since then: reminders, the bank details in Settings > Company, approvals
  of real bank transfers (`projects-billing.md`), and clients, leads and quotations on the API
  (`sales-backend.md`).
- Reversal in the admin: a payment's row menu offers Owners "Reverse payment". The
  dialog says where the money goes for a payment taken online, by bank transfer or by staff, asks
  for a reason and the authenticator code, and keeps one `Idempotency-Key` while it is open. A
  reversed payment and its reversal name each other in the list.
- Overdue (2026-12-19): the server decides. Panel instalments and the admin project's
  instalments carry `overdue`; the panel's `Wallet.billingDay` dates the forecast, the next bill
  and what auto-pay would pay at once. The hosting pages are still sample data and use the
  browser's date.
- Client page tabs (after sales-core made clients real): `GET /api/v1/admin/clients/{pid}/projects`
  (Billing permission) lists every project of that client, running first, then on hold, then
  completed, newest first within each. The client page's projects tab reads it, and its balance
  tab shows again for staff with Billing, with or without a customer account. Balance and project
  links open the client page (`/clients/{pid}?tab=balance`, `/clients/{pid}`) again;
  `/billing/balances/{pid}` stays as a direct address.
## As built (step 10): exchange rates and converted auto-pay

Built on 2026-12-19. Where it differs from "Different currency" above, this is what the API
does.

- Provider: ExchangeRate-API open access, `GET https://open.er-api.com/v6/latest/USD` (free,
  no key, updated daily, 429 for 20 minutes when overused; caching allowed, redistribution
  not). Confirmed against its docs on 2026-12-19. Setting `exchange_rate_url`
  (`EXCHANGE_RATE_URL`); empty turns fetching off, production requires https. Tests never
  fetch.
- `billing_autopay` fetches before it takes any lock; a failed fetch is logged and the task
  goes on. Task `exchange_rates` fetches alone. Payments, credits and the auto-pay switch only
  read the stored rates; they never wait on the network.
- Table `exchange_rates` (migration `m20261219_000001_exchange_rates`): one row per currency,
  units per US dollar in millionths (`per_usd_micros`), `source`, the provider's own time
  (`rated_at`) and `fetched_at`. An answer older than the stored one changes nothing. Only
  allow-list currencies with a positive number are kept; an answer that is not a successful
  USD list, is dated more than 10 minutes ahead, or is over 256 KB is refused. No redirects,
  10 second timeout.
- A rate is usable while its `rated_at` is within 36 hours (decision 8) and not more than
  10 minutes ahead. No markup.
- Order: the bill's own currency first, then the other balances in allow-list order (INR,
  EUR, GBP, AED, SAR, JPY, CAD, AUD, SGD), each only with a usable rate. Only USD bills are
  converted (decision 7).
- A converted payment has method `balance`, `charged_currency` and `charged_amount` (the
  debit), `fx_rate` (units per USD, 6 decimals), `fx_source` `exchangerate-api` and `fx_at`
  (the provider's time). The ledger debit is in the balance's currency.
- Audit `balance_deducted` holds the money in USD; the target is
  `Site; charged INR 11210.00; balance INR 20000.00>8790.00` and the balance columns are
  empty, as for charged payments. Reversal works as for any charged payment: the money goes
  back to the currency it came from.
- Credit (2026-12-19): the provider's terms ask for a visible link, `Rates By Exchange Rate
  API` to `https://www.exchangerate-api.com`, wherever a rate is shown. The panel project page
  shows it under the payments whenever one shows `paid.exchangeRate` (message
  `payment_rate_credit`, in en, hi and ar). Only converted auto-pay sets that rate today; a
  gateway that converts would need its own source shown. `Wallet.localPerUsd` stays omitted.
- The open question on rates that move too far was decided on 2026-12-19 (decision 13);
  see "As built: a rate that jumps is held" below.

## As built: a rate that jumps is held

Built on 2026-12-19 for decision 13. Rates are still fetched as step 10 says; this changes
what a refresh keeps and when converted auto-pay may use a currency.

- **What counts as a jump.** A new rate is compared with the stored rate of its currency and
  with its day rate: the newest stored rate that was at least 23 hours older than the rate
  that replaced it (`exchange_rates.day_micros`). It is held when, against either, the larger
  of the two is more than 1.2 times the smaller (100 to 120 is not held, 100 to 120.000001
  is; 100 to 83.33 is held), so the limit is the same whichever way the rate is quoted, and
  several answers in one day cannot add up past it.
- **A currency's first rate** is stored as it comes when no client has ever had money in
  that currency; otherwise it is held too, so an Owner confirms it. In production every
  currency that clients already hold needs one confirmation after this ships.
- **What a hold does.** The held rate is not stored. While a currency has a pending hold, no
  balance in that currency pays a converted bill (`exchange_rates::Model::fresh` leaves it
  out, in one query), and no new rate is stored for it, so the stored rate staff see is the
  one a rejection returns to. Same-currency auto-pay and conversions from other currencies
  go on. Nothing is shown to the client: the bill only stays owed.
- **Later answers.** The same answer fetched again changes nothing. A newer rate that would
  be held again replaces the pending hold (the old one becomes `superseded`), so staff
  always decide on the latest one. A newer rate within the limit waits with the hold and is
  not stored.
- **Confirm** (Owner, with the authenticator code): the held rate becomes the stored rate,
  and the currency converts again on the next auto-pay run or balance change.
- **Reject** (Owner, with the authenticator code and a reason of 3 to 500 characters): the
  stored rate stays and the currency converts again while that rate is within its 36 hours.
  Both answers let client money convert again, so both need an Owner and a code; Finance
  can see the list.
- **Table** `exchange_rate_holds` (migration `m20261219_000030_exchange_rate_holds`, which
  also adds `day_micros` and `day_rated_at` to `exchange_rates`): `pid`, `currency`, the held
  rate and the rate it was compared with (none for a first rate; millionths per USD),
  `source`, the provider's time, `status` (`pending`, `confirmed`, `rejected`,
  `superseded`), who decided and when, and the reason of a rejection. At most one pending
  hold per currency. Refreshes and staff decisions lock `exchange_rates` against each other;
  reading rates is not blocked. A conversion that read the rates a moment before a hold was
  written may still use the previous stored rate once.
- **Audit**: `exchange_rate_held` (a task run on the server, so no staff name),
  `exchange_rate_confirmed`, `exchange_rate_rejected` (with the reason). The target is
  `INR 95.000000>120.000000 (+26.32%)`, the change measured from the rate it was compared
  with, or `INR first 95.000000`; a replaced hold adds `; replaces 120.000000`. A confirmation that leaves a newer stored rate in
  place adds `; a newer rate stays`. The admin app names the three actions in en,
  hi and ar.
- **Endpoints**, staff only, under `/api/v1/admin`:

  | Method and path | Needs | Request | Response | Errors |
  | :--- | :--- | :--- | :--- | :--- |
  | GET `/exchange-rates/holds` | Billing | | `RateHold[]` | |
  | POST `/exchange-rates/holds/{pid}/confirm` | AdjustBalance | `{code}` | | `invalid_code`, `too_many_attempts`, `already_decided` |
  | POST `/exchange-rates/holds/{pid}/reject` | AdjustBalance | `{reason, code}` | | `invalid_request`, `invalid_code`, `too_many_attempts`, `already_decided` |

  `RateHold` is `pid`, `currency`, `rateMicros`, `previousRateMicros` (whole numbers of
  millionths of a unit per US dollar), `changeBp` (signed basis points from that rate),
  `storedRateMicros` and `storedRatedAt` (the rate in use now, which a rejection keeps),
  `source`, `ratedAt`, `heldAt`, `status`, and `decidedAt` and `reason` when set. The
  previous rate, change and stored rate are missing when there is none.
  Pending holds come first, then the 50 most recently decided. Other roles get 404.
- **Staff screen** (wireframe below, approved by the user on 2026-12-19 with both rules:
  Owner and code for Confirm and Reject, and a first rate held too): built in the admin app
  at Billing > Approvals, above the bank transfers (`pages/billing/RateHolds.tsx`). The
  Approvals tab count includes pending holds. Finance sees the list and a note that only an
  Owner decides. The recently decided list shows five and a Show all button. The section
  carries the provider's credit link. If the list cannot load, the transfers still show. A
  staff email when a rate is held is not built and needs a decision.

### Wireframe: held exchange rates (approved 2026-12-19, built)

Suggested place: Billing, Approvals tab, above the bank transfers, because confirming a
rate is an approval like the others. The tab label shows a count while anything waits.

```
Billing
[ Due ]  [ Approvals (1) ]  [ Balances ]  [ History ]
-----------------------------------------------------------------------------
Exchange rates waiting for you
Converted auto-pay from these currencies is paused until you decide.

+---------------------------------------------------------------------------+
| INR  (Indian rupee)                                       Waiting          |
| Stored rate   95.000000 per US dollar   (published 18 Dec, 05:30)          |
| New rate     120.000000 per US dollar   (published 19 Dec, 05:30)          |
| Change       +26.32%                    Source: ExchangeRate-API           |
| Held at      19 Dec, 06:00                                                 |
|                                                                           |
|                                 ( Reject... )   ( Confirm new rate... )   |
+---------------------------------------------------------------------------+

Recently decided                                              [ Show all ]
  EUR   0.900000 > 1.150000   +27.78%   Rejected   17 Dec   "Provider error"
  GBP   0.780000 > 0.990000   +26.92%   Replaced   16 Dec
-----------------------------------------------------------------------------
Bank transfers waiting for you
  ...existing list...
```

```
Confirm new rate                                        (dialog)
-------------------------------------------------------------
Converted auto-pay will use 120.000000 INR per US dollar.
A USD 100.00 bill would cost INR 12,000.00 (it was 9,500.00).

Authenticator code   [ ______ ]

                                   ( Cancel )  ( Confirm )
```

```
Reject new rate                                          (dialog)
-------------------------------------------------------------
The stored rate 95.000000 stays in use while it is fresh.

Reason               [ _______________________________ ]
Authenticator code   [ ______ ]

                                   ( Cancel )  ( Reject )
```

- Only an Owner sees Confirm and Reject; Finance sees the list only; Support does not see
  the section.
- A first rate shows "First rate for this currency" in place of the stored rate and change.
- Numbers and dates use `Intl` in the staff member's language; the layout uses logical
  sides, so it mirrors in Arabic.
- The example bill line in the confirm dialog is a suggestion: it shows what the new rate
  means in money before the code is asked for.
- Open for the user: whether Billing home shows a notice too; whether staff get an email
  when a rate is held.

## Build order

Each step ends with tests, review and a security check.

| # | Who | Step |
| :--- | :--- | :--- |
| 1 | database-engineer | Ledger migration, core columns, triggers, entities; schema tests 8-13 first |
| 2 | backend-builder | `money.rs`, tests 1-7 |
| 3 | backend-builder | Lock and balance commands; staff clients and balance routes; panel `GET /balance` |
| 4 | database-engineer | Projects migration, triggers, view, entities; tests 12, 16, 23 |
| 5 | backend-builder | Project, amount change and instalment routes |
| 6 | backend-builder | Record payment, advance on create, billing overview, tax setting |
| 7 | backend-builder | `settle`, auto-pay switch, task, triggers on earlier commands |
| 8 | backend-builder | Panel projects and notifications |
| 9 | frontend-builder | Replace sample data in both apps; the UI changes above |
| 10 | backend-builder | Rate provider and converted auto-pay (test 31) |

## Decisions

Approved by the user on 2026-12-13: every recommendation below. The reversal (2) is built with
step 6, so it exists before real money is recorded. Decisions 10 and 11 were made after the
reviews of that build, the same day.

1. **Should recording a payment that adds to the balance need more than `Billing`?** Finance
   cannot adjust a balance, yet could create credit by recording a large payment.
   Recommendation: require an authenticator code whenever the record credits the balance.
2. **How is a wrongly recorded payment undone?** No screen or endpoint does it, and paid
   instalments cannot be edited. Recommendation: add an Owner-only reversal with reason and code
   (new negative rows, bill owed again) before real money is recorded; the schema is ready.
3. **How does a client that staff added by email get into the panel?** Recommendation: when a
   user verifies that exact email, make them Owner of that organization. Build it separately;
   until then only staff see it.
4. **Which time zone decides "due today"?** Recommendation: one setting, `Asia/Kolkata`, as the
   company's billing day.
5. **What does a client see of an amount change?** Recommendation: the reason yes, the staff
   name no.
6. **If the tax rule changes, do unpaid instalments of existing projects keep their rate?**
   Recommendation: keep it; add an audited per-project change once the CA has answered.
7. **May a non-USD bill be paid from a balance in another currency?** Recommendation: no.
8. **Exchange rate maximum age and markup.** Recommendation: 36 hours, no markup.
9. **Is a reference required when staff record bank transfer, UPI or cheque?** Recommendation:
   yes, as Hosting already does; it is what stops the same money being entered twice.
10. **May auto-pay collect a bill that a reversal left owed again?** No. Every such bill (those
    the reversed payment covered and the auto-pay deductions it reopened) is held until it is
    paid or staff release it. It stays overdue, and the client can pay it or staff record it.
11. **May a payment be reversed after its extra was refunded?** No. It stays refused with
    `insufficient_balance`.
12. **Which payment gateway first?** (2026-12-19) Razorpay, in test mode only; live keys and
    real money are the user's to add later. India first; an international gateway is a later
    decision. Tax rules wait for the CA, so Razorpay money only credits the balance. See
    `payments-razorpay.md`.
13. **What if a new exchange rate moves more than about 20% in a day?** Approved by the user
    on 2026-12-19: converted auto-pay from that currency is held until staff confirm the
    rate. Same-currency auto-pay keeps running. How it is built is under "As built: a rate
    that jumps is held".
