# Date range filter

Status: proposal, 2026-12-25. Nothing here is built. Every "Proposed" item waits for the
owner's accept or refuse (see Decisions at the end). No application code is part of this
document.

## 1. Why, who, and the job

The owner wants every screen that shows numbers over time to work per year. When 2027
starts the numbers start fresh for 2027 by default, and the person can change the span:
last week, last 3 months, last 6 months, this year, last year, or a custom range.

| Who | Where | The job they come to do |
| :--- | :--- | :--- |
| Owner (super admin) | Admin app, every screen | See how the company is doing this year, compare with last year, check a closed period, export it for the accountant. |
| Finance staff | Admin app: Home, Billing, Clients, Projects, Store | Reconcile a month or quarter: what was received, what is still due, which balances moved. |
| Support staff | Admin app: Home (no money), Clients, Audit (own actions) | See recent sign-ups and what changed on a client account in a stated window. |
| Client (organization manager) | Client panel: Balance, Payments, Projects, Services, Store orders | Find a payment or order, see what they spent this year, download a CSV for their own books. |

Roles in the admin app today are `owner`, `support` and `finance`
(`apps/admin/src/permissions.ts`). A range never widens what a role may see: support still
never sees money, and Support and Finance still see only their own audit rows. The range
only narrows rows the person could already see.

## 2. Inventory of time-based screens

Read from `apps/admin/src`, `apps/panel/src` and `apps/api/src` on 2026-12-25. Rows marked
"confirm" were located by route and file name but their query was not opened line by line;
the backend-builder confirms them first when the screen is reached.

Time handling today: none = no time filter; fixed = a window hard-coded in the server or
the screen; filter = the person can already choose dates.

### Admin app (staff)

| # | Screen | Data shown | Endpoint | Time handling today | Who sees it | Range applies |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| A1 | Home: KPI strip | Total users, organizations, active keys (all time); sign-ups, keys created and revoked in the last 24 hours; sign-ups last 7 days vs the 7 before (computed in the browser from the 90-day series) | `GET /api/v1/admin/overview` | Fixed (all time, 24 hours, 7 days) | Owner, Finance, Support | Yes. Flow numbers follow the range; the three totals stay as live stocks. |
| A2 | Home: sign-ups chart | Sign-ups per UTC day | `GET /api/v1/admin/overview` (`signUps`) | Fixed 90 days, UTC days; 7/30/90 tabs in the browser | Owner, Finance, Support | Yes (replaces the tabs) |
| A3 | Home: revenue chart and to-collect card | Payments received per currency and month; what is still due | `GET /api/v1/admin/overview/revenue?months=` | Fixed: months must be 6 or 12 | Owner, Finance (billing permission) | Yes (replaces the 6/12 tabs) |
| A4 | Home: attention list | Failed jobs, uncredited payments, reversals, failed sign-ins, unverified, suspended | `overview`, `jobs/summary`, `activity/months` | None (live state) | Role dependent | No. Work queue, always now. |
| A5 | Home: recent staff actions | Latest 6 audit rows | `overview` (`recent`) | Fixed: newest 6 | Owner all, others own | No (a "latest" list); links to A15 with the range carried over |
| A6 | Billing > Due | Instalments due and overdue | `GET /api/v1/admin/billing` (confirm) | None / by `due_on` | Owner, Finance | Optional: filter by due date; default All time, because an overdue item must never hide |
| A7 | Billing > Approvals | Bank transfers waiting, uncredited gateway payments, reversals | `admin/transfers/deposits`, `admin/uncredited`, `admin/reversals` | None (status queues) | Owner, Finance | No for the queue; a "recently decided" part could take a range later |
| A8 | Billing > Balances | One balance per client and currency | `GET /api/v1/admin/balances` | None (current) | Owner, Finance, Support (view) | Yes, as "balance as of the end date" (section 3.5) |
| A9 | Client balance page and client detail > Balance tab | Ledger entries with the balance after each | `GET /api/v1/admin/balances/{client}` | None (all entries) | Owner, Finance, Support (view) | Yes: opening balance, money in, money out, closing balance, entries |
| A10 | Billing > History | Payment and receipt history across clients | list filtered in the browser (`History.tsx`); endpoint to confirm | Browser-side filter only | Owner, Finance | Yes, server side |
| A11 | Clients list | Client accounts, sign-up date, status | `GET /api/v1/admin/clients/list` | None | All staff | Optional "joined in range"; default All time |
| A12 | Client detail > Activity | Last 50 events for one client | `GET /api/v1/admin/clients/{pid}/activity?scope=` (accounts controller) | Fixed: newest 50 | All staff; money only with billing | Yes |
| A13 | Sales: Leads and Quotations lists, lead page | Leads, quotations, status, dates | `admin/leads`, `admin/quotations` | None (status filter) | Owner, Finance | Yes for a "created / issued in range" filter, default All time; a funnel summary on top follows the range |
| A14 | Projects list | Projects, amounts, status | `GET /api/v1/admin/projects` | None | Owner, Finance | List: optional, default All time. Summary tiles (new, completed, collected): follow the range. |
| A15 | Project detail > Payments and amount changes | Payments, changes | `admin/projects/{pid}` | None (all rows) | Owner, Finance | Optional |
| A16 | Services (recurring) and bills | Recurring services, bills by period | `GET /api/v1/admin/services` | None; bills carry a period | Owner, Finance | Summary only (billed in range) |
| A17 | Store > Orders | Orders, totals, status | `GET /api/v1/admin/store/orders` | None | Owner, Finance | Yes (created date), default All time for the list; totals follow the range |
| A18 | Hosting list and site detail | Sites, usage chart per day, monthly payments | admin hosting data is sample data today (`data/mockHosting.ts`) | Fixed month | Owner, Finance | Later, when real data exists |
| A19 | Audit > Events | Staff and client actions | `GET /api/v1/admin/audit?from&to` | Filter: `from`/`to` as RFC 3339 instants | Owner all; others own | Yes (already; move to the shared contract) |
| A20 | Audit > Activity | Activity log events | `GET /api/v1/admin/activity?from&to` | Filter: `from`/`to` as instants | Owner | Yes (already; move to the shared contract) |
| A21 | Audit > Retention and archives | Months kept, archived, deleted | `GET /api/v1/admin/activity/months` | By month, fixed 24 | Owner | No. It is about months, not a view of data. |
| A22 | Operations > Jobs and schedule runs | Background jobs by status and kind; schedule runs | `GET /api/v1/admin/jobs`, `/jobs/summary` | None (status, kind, page) | Owner | Yes (created or finished date) for history; failed queue stays live |
| A23 | Staff list, Content, Settings | Staff, posts, settings | various | None | Owner | No. Not time-series. Content "publish date" is a field, not a report. |

### Client panel

| # | Screen | Data shown | Endpoint | Time handling today | Who sees it | Range applies |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| P1 | Home | Attention strip, start-here, product map | `GET /api/v1/organizations/{pid}/attention` | None; no numbers over time | Manager | No. Optional later: "Spent this year" tile. |
| P2 | Balance | Balance per currency, ledger entries, forecast | `GET /api/v1/organizations/{pid}/balance` | None (all entries, newest first) | Manager | Yes: ledger and in/out totals follow the range; the current balance and the forecast stay live |
| P3 | Payments | Project payments and money added, with receipt | `GET /api/v1/organizations/{pid}/payments?from&to&project&page&perPage` | Filter: `from`/`to` as dates in the billing time zone (two native date inputs) | Manager | Yes. This is the model to follow. |
| P4 | Payments CSV | The same rows as a file | `GET /api/v1/organizations/{pid}/payments/export` | Same `from`/`to`; capped at 1000 rows read at once | Manager | Yes, same range as the screen |
| P5 | Projects and project detail | Projects, instalments, payments | `GET /api/v1/organizations/{pid}/projects` | None | Manager | List: no (open work must not vanish). Project payments table: optional. |
| P6 | Services | Monthly services, bills by period | `GET /api/v1/organizations/{pid}/services` | None | Manager | Summary "billed in range" only |
| P7 | Store orders | Orders and downloads | `GET /api/v1/organizations/{pid}/store/orders` | None | Manager | Yes (created date), default All time for the list |
| P8 | Hosting and site | Usage and payments | `GET /api/v1/organizations/{pid}/...` sample data today (`hosting/sample.ts`) | Fixed | Manager | Later |
| P9 | Account > Sign-ins, Notifications | Recent sign-ins, notices | account and notifications endpoints | Newest N | Any user | No. Recent-N lists. |

Size: 23 admin rows and 9 client-panel rows, 32 in all. Counting each real screen or card
once, 18 of them take a range now or in the next phases (A1 to A3, A8 to A10, A12, A13, A14,
A17, A19, A20, A22, P2, P3, P4, P7), 6 take it later or only for a summary, and the rest are
live work queues or "latest N" lists that stay as they are, on purpose.

## 3. Behaviour

### 3.1 Default range: calendar year to date, with an Owner financial-year setting

Proposed. The default is the current calendar year, from 1 January to today, in the
platform's billing time zone. In January 2027 every flow number starts at zero and nothing
needs to run on 1 January: the default is computed from "today" at request time, so there is
no cron, no reset and no deploy.

Why not the Indian financial year (1 April to 31 March) as the default: Arknox is global
(project rule: no India assumptions), and a calendar year is the one reading a client in any
country already expects. Why not leave it out: the company's own accounts, GST and the CA
work in April to March today. So:

- A new Owner setting `fiscal_year_start_month` (1 to 12, default 1) in the billing
  settings, beside the time zone. One platform-wide value.
- "This year" and "Last year" follow it: with 4, "This year" in November 2027 is
  1 April 2027 to today, and "Last year" is 1 April 2026 to 31 March 2027.
- The Owner can set 4 once and the whole admin follows the company's books. The client panel
  uses the same value so the client's statement matches the invoice year. When the value is
  not 1 the preset reads "This financial year" and the control always shows the real dates.
- The default range for every screen is "This year" under that setting.

First week of the year: on 1 to 7 January every default view is nearly empty. Proposed: a
one-line hint under the control, "A new year has started. Show last year", that disappears
after 7 days or when dismissed. It does not change the default.

### 3.2 Presets and labels

Codes are stable API values; labels go through Paraglide (en, hi, ar) and are never hard-coded.

| Code | Label | Meaning (days in the platform time zone, both ends included) |
| :--- | :--- | :--- |
| `today` | Today | today to today |
| `last_7_days` | Last 7 days | the 7 days ending today |
| `last_30_days` | Last 30 days | the 30 days ending today |
| `last_3_months` | Last 3 months | from the day after (today minus 3 months) to today |
| `last_6_months` | Last 6 months | same, 6 months |
| `this_year` | This year (or This financial year) | start of the current (financial) year to today |
| `last_year` | Last year | the whole previous (financial) year |
| `all_time` | All time | from the first record of that data to today; only where cheap |
| custom | Custom range | person picks two dates; sent as `from` and `to` |

Suggestions the owner may take or leave: add `this_month` and `last_month` (Finance closes
by month; cheap), and add `last_4_months` if "4 months" in the request was meant literally
(see open questions). The preset list is one shared constant; a screen may hide presets that
make no sense for it (for example hide Today on a monthly revenue chart).

### 3.3 Time zones

- Storage stays UTC (project rule). A range is a pair of calendar dates, never a pair of
  instants, so the person never types a time of day.
- Day boundaries follow the platform billing time zone, `billing_settings.time_zone`, for
  everyone in phase 1: staff and clients. The code already uses this zone for "today" and
  for payment dates (`billing_settings::today`, `days`), and the client payments report
  already reads `from`/`to` in it. One zone means a payment received at 23:30 on 31 December
  falls in the same year for the staff who book it and the client who downloads the
  statement.
- No per-client time zone exists in the data today. Giving a client their own zone would let
  their year differ from the invoice year, so it is not proposed. The control shows the zone
  in its footer ("Days follow Asia/Kolkata") so there is no surprise.
- Resolution: `from` starts at 00:00 of that date in the zone, `to` ends at the start of the
  next day in the zone (half open), converted with `AT TIME ZONE` in the database so
  daylight saving and 23 or 25 hour days are handled by Postgres.
- The Home sign-ups series currently groups by UTC day (`DAYS_SQL`); it moves to the billing
  zone so its days match the money screens.

### 3.4 What a range means per kind of data

| Kind | Rule | Examples |
| :--- | :--- | :--- |
| Events (a thing happened) | Rows whose event time falls in the range. The date used is named per endpoint: created, paid on, issued, finished. | Sign-ups, payments, store orders, audit rows, jobs |
| Money flow | Sums of events in the range, per currency, never added across currencies. | Revenue, money in on a balance |
| Balance and other stocks | Value as of the end date: the balance after the last ledger entry on or before the end of `to`. Show opening (as of the day before `from`), in, out, closing. | Client balance, balances list |
| Live state | Not affected by the range; the screen labels it "Now". | Attention list, failed jobs queue, active keys, suspended accounts |
| Work lists (entities) | The range filters one stated date and defaults to All time so an open project, lead or overdue instalment never disappears on 1 January. Summary tiles above the list follow the range. | Projects, leads, clients, due items |
| Running totals | Cumulative from the start of the range, not from the beginning of time, unless the tile says "all time". | Collected so far this year |

Honest limit: "as of the end date" is exact only for append-only ledgers (balances,
payments). For users and organizations the past count is "created up to that date"; people
who deleted their account are not in it, because history of deletions is not kept. The tile
says so in its note ("deleted accounts not counted").

### 3.5 Comparison with the previous period

Worth it for KPI tiles on Home and Billing, not for lists or charts. Proposed for a later
phase as a switch, `compare=previous` (the same length immediately before) or
`compare=year_ago` (the same days one year earlier). For "This year" the useful comparison is
year to date against the same days last year, so that is the default when comparing. The
tile shows a small change chip ("+12%") with the old number in its tooltip. The server
returns both numbers; the browser does no arithmetic on rows (today it computes the 7-day
change itself from the 90-day series, which stops working for longer ranges).

### 3.6 How the choice persists

- The URL is the source of truth: `?range=last_3_months` or `?from=2027-01-01&to=2027-03-31`.
  It survives refresh, can be shared with a colleague (same range, their own permissions) and
  works with the back button. No range in the URL means the default (this year).
- Home and its cards share one range. Each other screen reads its own query. Screens with
  tabs (Billing, Audit) keep the range when the tab changes.
- Remembering: proposed, per person and per screen, in `sessionStorage` only, presets only
  (never custom dates). It is dropped on sign-out or a new session, and a stored preset is
  ignored if the URL has one. Reason for not remembering for good: a person who once chose
  "Last year" would otherwise open next January on last year's numbers and think the new
  year is empty, which is the opposite of what the owner asked for. No server storage.
- Changing the range resets paging to the first page and clears an open cursor.

### 3.7 States

- Loading: the first load shows the existing skeletons. A range change keeps the old numbers
  on screen, dimmed, with `aria-busy`, and swaps them when the new data arrives. An older
  slow response never overwrites a newer one (the request key includes the range; the
  superseded request is cancelled).
- Empty: a zero tile shows "0", not a dash. A list or chart with no rows says what was
  searched ("No payments from 1 Jan 2027 to 25 Dec 2027") and offers two buttons, "Show last
  year" and "All time". Never a blank panel.
- Error: the existing failure card with retry; the range stays in the URL.
- Invalid URL values (`from` after `to`, unknown preset): the screen falls back to the
  default and shows a small notice, never a crash.

### 3.8 Accessibility, keyboard, right to left, formatting

- The control is a button, `aria-haspopup="dialog"`, whose text names the range, for example
  "Range: This year, 1 Jan 2027 to 25 Dec 2027". Presets are a single-choice list
  (radio group semantics). Applying a range announces the result in a polite live region
  ("Showing 1 Jan 2027 to 25 Dec 2027, 42 payments").
- Keyboard: Enter or Space opens; Up/Down moves through presets; Enter picks and closes;
  Esc closes and returns focus to the button. In the calendar, arrow keys move by day,
  Page Up/Down by month, Home/End by week, as the calendar component provides. The two date
  fields can be typed into, so a keyboard or screen reader user never needs the grid.
- Right to left: logical properties only (`ms-`, `pe-`, `start`, `end`), chevrons rotate in
  RTL, the calendar follows the locale (admin already has `calendarLocales.ts` including
  Arabic). Charts stay `dir="ltr"` as they are today; numbers and dates inside use `bdi`.
- Text: ranges are formatted with `Intl.DateTimeFormat(...).formatRange`, numbers and money
  with `Intl.NumberFormat`, in the person's language. No month or "to" word is hard-coded.
  Dates in the URL and API are ISO (`YYYY-MM-DD`) in every language.
- Touch targets at least 44 px on the phone; the preset list is a full-width list, not a menu
  of tiny items.

## 4. API contract

One shared way for every endpoint. The backend-builder writes one range resolver used by all
handlers, so no handler parses dates on its own.

### 4.1 Request

- `range=<code>`: one of the preset codes in 3.2, or
- `from=YYYY-MM-DD&to=YYYY-MM-DD`: both required together, dates in the billing time zone,
  both ends included.
- Sending `range` with `from` or `to` is an error. Sending none uses the endpoint's
  documented default, which is `this_year` unless the endpoint says All time (work lists).
- Optional: `bucket=day|week|month` (default: day up to 92 days, month above that),
  `compare=previous|year_ago` (phase 3).
- Each endpoint declares which date column the range filters (for example `created_at`,
  `paid_on`, `issued_at`) in its documentation and in its response.

### 4.2 Response

Every ranged response carries the resolved range so the screen shows what the server used:

- `range.from`, `range.to` (dates), `range.zone`, `range.preset` (code or null),
  `range.bucket`, `range.dateField`.
- With `compare`, `range.previous.from` and `range.previous.to`.
- Rows refer to people, projects and orders by `pid` only. Row ids never appear, in the
  range block, the cursors or the CSV (project rule). Existing cursors encode a time and a
  `pid` and stay as they are.

### 4.3 Validation and error codes

Errors return a code, never a sentence (project rule). Status 400 for all of them.

| Code | When |
| :--- | :--- |
| `invalid_range` | A date is not `YYYY-MM-DD`, `from` is after `to`, only one of `from`/`to` is given, or `range` is sent together with `from`/`to` |
| `unknown_range_preset` | `range` is not one of the codes |
| `range_preset_not_allowed` | The preset exists but this endpoint refuses it (for example `all_time` on an expensive aggregate) |
| `range_too_long` | A custom span is longer than the maximum |
| `range_in_future` | `from` is after today on an endpoint that only reports past events |

Maximum span: 1,830 days (5 years) for a custom range. `all_time` is not limited by this
number because the server resolves it to the first record, and is allowed only where the
endpoint says so. A `to` after today is clamped to today for event data and allowed up to
366 days ahead only for forward-looking data (instalments due). The existing generic
`invalid_request` stays for other malformed queries.

### 4.4 How existing endpoints and exports adopt it

| Endpoint | Change |
| :--- | :--- |
| `GET /admin/overview` | Accept the range. `lastDay` and the 7-day math move behind it: return `range totals` (sign-ups, keys created and revoked in the range, with `compare`), keep `totals` as live stocks, return `signUps` bucketed by the range in the billing zone. `attention` unchanged and live. |
| `GET /admin/overview/revenue` | Replace `months=6\|12` by the range. Keep `months` for one release as an alias, then remove. Per currency, per bucket; the "currencies listed from a fixed 12 months" rule becomes "currencies with any payment in the range". |
| `GET /admin/audit`, `GET /admin/activity` | Replace the RFC 3339 `from`/`to` instants with the shared dates and resolve them in the billing zone. The admin front end is the only caller, so both change in one release. |
| `GET /admin/balances`, `GET /admin/balances/{client}` | Add the range: opening, in, out, closing from the ledger's running balance column; entries filtered, paged. |
| `GET /organizations/{pid}/balance` | Same as above for the client. |
| `GET /organizations/{pid}/payments` | Already takes dates in the billing zone. Move to the shared resolver and presets; keep `project`, `page`, `perPage`. |
| `GET /organizations/{pid}/payments/export` | Same range as the screen, so the file matches what the person saw. The file name carries the range (`payments_2027-01-01_2027-12-25.csv`; the panel already builds the name from the filter). Rows read at once stay capped at 1,000 and the export pages until the range is done. |
| Admin store orders, leads, quotations, projects, clients, jobs, balances history, billing history | Add `range` and name the date field. Lists default to All time; their summary blocks default to this year. |
| Hosting (admin and panel) | After real data replaces the sample data. |

No endpoint needs a new "per year" resource; a year is just `range=this_year` or `last_year`.

### 4.5 Indexes needed

For the database-engineer to confirm with `EXPLAIN` on realistic row counts; the list below
comes from reading the migrations, not from measuring.

| Table | Existing | Needed |
| :--- | :--- | :--- |
| `audit_logs` | `(created_at, pid)`, `(staff_id, created_at)`, `(user_id, action, created_at)` | none |
| `users` | none on `created_at` | `(created_at)` for sign-ups per bucket |
| `api_keys` | none on dates | `(created_at)` and `(revoked_at)` where not null |
| `project_payments` | `(project_id, created_at)`; the report filters `paid_on` | `(project_id, paid_on)` |
| `balance_entries` | `idx_balance_entries_history` (columns to confirm) | `(organization_id, currency, created_at, id)` if the existing one does not cover it |
| `store_orders` | `(organization_id, created_at DESC)` | `(created_at DESC)` for the cross-client admin list |
| `leads`, `quotations` | status and organization only | `(created_at)`; `(issued_at)` if that is the filter date |
| `jobs` | `(status, created_at DESC, id DESC)`, `(kind, created_at)` | `(created_at)` for all statuses if the range is used without a status |
| `bank_transfers`, `gateway_uncredited` | `(status, created_at)` | none unless a history range is added |
| `billing_settings` | single row | new column `fiscal_year_start_month smallint not null default 1` with a 1 to 12 check |

Expensive aggregates (revenue, all-time sign-ups) may later get a short cache keyed by role
scope and range. Not needed at today's volume.

## 5. Navigation and where it sits

The control lives in the page header, on the end side of the title row, in the admin
`PageHeader` actions slot and the panel `Page` header. It is not a new menu item and not a
setting page. It is shown only on screens in the inventory marked "Yes".

What is dropped or moved, and why:

| Old | Now | Reason |
| :--- | :--- | :--- |
| 7/30/90-day tabs on the Home sign-ups chart | Page-level range | Two controls for one question confuse; the chart tabs could not show a year |
| 6/12-month tabs on the revenue card | Page-level range | Same; "6 or 12 months" cannot express this year or last year |
| "Last 24 hours" and "last 7 days" notes on Home tiles | The range's own flow numbers; the "last 24 hours" detail moves to the tooltip | One meaning of time on the page |
| Two native date inputs on client Payments | The shared control, with the same two dates inside "Custom" | One control everywhere; typing a date stays possible |
| Browser-side date filtering on Billing History | Server-side range | Needed for correctness over a year and for the export |
| RFC 3339 instants in audit and activity `from`/`to` | Dates | A person picks days, not instants |

Suggested shorter path (the owner decides): on Home, make each flow tile and the chart a
link that opens the matching screen with the same range already in the URL, so "Revenue this
year" is one click from the dashboard to the list that explains it.

## 6. Wireframes (text, for approval before any build)

Components: coss ui `Button`, `Popover`, `Calendar`, `Select` or `Menu`, `Sheet` or `Drawer`
on the phone, `Skeleton`, `Card`. Icons: Hugeicons stroke-rounded (`Calendar03Icon`,
`ArrowDown01Icon`, `Tick02Icon`, `ArrowRight01Icon`). The admin app already has Popover,
Calendar, Sheet, Drawer and Chart; the client panel has none of Popover, Calendar or Chart
yet, so the frontend-builder adds them from coss ui and checks the licence first.

### 6.1 The control, desktop (closed)

```
+----------------------------------------------------------------------------+
| Home                                                  [ (cal) This year v ]|
| Good morning, Asha                                     1 Jan - 25 Dec 2027 |
+----------------------------------------------------------------------------+
```

The button shows the preset name on the first line and the real dates under it (smaller,
muted). When the range is custom the first line says "Custom".

### 6.2 Preset menu open (desktop popover, 320 px)

```
                                          +------------------------------+
                                          | Today                        |
                                          | Last 7 days                  |
                                          | Last 30 days                 |
                                          | Last 3 months                |
                                          | Last 6 months                |
                                          | (tick) This year             |
                                          | Last year                    |
                                          | All time                     |
                                          | ---------------------------- |
                                          | Custom range            >    |
                                          | ---------------------------- |
                                          | Days follow Asia/Kolkata     |
                                          +------------------------------+
```

Picking a preset applies it at once and closes the menu. "Custom range" opens the next view
in the same popover.

### 6.3 Custom range popover (desktop, 560 px wide)

```
+---------------------------------------------------------------+
| < Back                Custom range                            |
|                                                               |
| From [ 2027-01-01 ]        To [ 2027-03-31 ]                  |
|                                                               |
|   < January 2027 >                 < February 2027 >          |
|  Mo Tu We Th Fr Sa Su            Mo Tu We Th Fr Sa Su         |
|               1  2  3  4          1  2  3  4  5  6  7         |
|   5  6  7 ...                     8  9 10 ...                 |
|  [selected days are filled, days between are tinted]          |
|                                                               |
|  Shortcuts: [This month] [Last month]                         |
|                                                               |
|  Max span 5 years. Days follow Asia/Kolkata.                  |
|                                                [Cancel][Apply]|
+---------------------------------------------------------------+
```

- The two fields accept typed dates in the person's locale format and show an inline error
  (code to text, e.g. "End date is before the start date") without closing.
- Apply is disabled until both dates are valid. Esc cancels.

### 6.4 Phone, 390 px

Closed, inside the header under the title:

```
+--------------------------------------+
| Home                                 |
| Good morning, Asha                   |
| [ (cal) This year        1 Jan - 25 Dec v ] |
+--------------------------------------+
```

Open: a bottom sheet, full-width list, 44 px rows.

```
+--------------------------------------+
| ----                                 |
| Show data for                    [x] |
| Today                                |
| Last 7 days                          |
| Last 30 days                         |
| Last 3 months                        |
| Last 6 months                        |
| (tick) This year                     |
| Last year                            |
| All time                             |
| Custom range                      >  |
| Days follow Asia/Kolkata             |
+--------------------------------------+
```

Custom on the phone: two native date inputs stacked (From, To), then [Apply]; no two-month
grid, because the native picker is better on a phone and easier for screen readers.

### 6.5 Owner Home with the range applied (desktop, 1280 px)

```
+------------------------------------------------------------------------------+
| Home                                                [ (cal) This year v ]    |
| Good morning, Asha                                   1 Jan - 25 Dec 2027     |
| A new year has started. Show last year                       (first 7 days)  |
+------------------------------------------------------------------------------+
| Users now   Orgs now   Active keys now | New sign-ups  Keys created           |
|   1,204       311          1,980       |     212           340                |
|   (live)      (live)       (live)      |  +12% vs 2026     +4% vs 2026        |
+------------------------------------------------------------------------------+
| Sign-ups, 1 Jan - 25 Dec 2027 (by month)        | Needs attention (now)      |
|  ##                                              |  3  failed jobs         >  |
|  ##  ##  ##                                      |  2  uncredited payments >  |
|  ##  ##  ##  ##  ##                              |  1  suspended account   >  |
|  Jan Feb Mar Apr May ...                         |                            |
+------------------------------------------------------------------------------+
| Revenue received, 1 Jan - 25 Dec 2027   [INR] [USD]      Still to collect    |
|  bars per month, one currency tab at a time      | INR 4,20,000 (now)          |
|  Total INR 18,40,000   vs 2026: +9%              |                            |
+------------------------------------------------------------------------------+
| Latest staff actions (always the newest 6)                  [ All activity > ] |
+------------------------------------------------------------------------------+
```

Notes: the live tiles say "now" so a person never reads them as year figures; the "All
activity" link opens Audit with the same range in the URL. The Finance view is the same minus
nothing but staff actions not its own; the Support view has no revenue block (no billing
permission).

### 6.6 Empty state (chart or list)

```
+--------------------------------------------------------------+
|                         (calendar icon)                      |
|     No payments from 1 Jan 2027 to 25 Dec 2027               |
|             [ Show last year ]  [ All time ]                 |
+--------------------------------------------------------------+
```

### 6.7 Client panel, Payments with the range

```
+------------------------------------------------------------------------------+
| Payments                                           [ (cal) This year v ]     |
|                                                     1 Jan - 25 Dec 2027      |
| Project [ All projects v ]                                  [ Download CSV ] |
+------------------------------------------------------------------------------+
| Date         Project          Method     Receipt        Amount               |
| 12 Mar 2027  Website build   Bank        R-0412         INR 50,000           |
| ...                                                                          |
+------------------------------------------------------------------------------+
| Showing 42 payments. The file has the same range: payments_2027-01-01_...csv |
+------------------------------------------------------------------------------+
```

## 7. Phased rollout, agents and tests

### 7.1 Order, by value and effort

| Phase | Scope | Effort |
| :--- | :--- | :--- |
| 0. Foundation | Shared range resolver and error codes in the API; `fiscal_year_start_month` column and its Owner setting on the billing settings screen; shared `RangePicker`, range hook (URL, sessionStorage) and Paraglide messages in en, hi, ar for admin; the same for the panel | Medium |
| 1. Owner dashboard | A1 to A3 (Home tiles, sign-ups chart, revenue) and A19, A20 (Audit, Activity moved to the shared contract). Highest value: it is the screen the owner opens first, and the new-year behaviour shows here. | Medium |
| 2. Money | P3, P4 (client Payments and CSV, mostly adopting what exists), P2 and A8, A9 (balances as of a date), A10 (Billing History). Finance needs these for year close. | Medium to high |
| 3. Lists and summaries | A17 store orders, A13 leads and quotations, A14 projects summary, A22 jobs history, A12 client activity, A11 clients, P7 store orders | Low each |
| 4. Comparison and polish | `compare` chips on Home and Billing tiles, "this month / last month" shortcuts, hosting once real data exists (A18, P8) | Low to medium |

Phase 0 and 1 are one release; phases 2 to 4 follow one screen group at a time, in line with
the project's "one finished module at a time".

### 7.2 Who does what

| Agent | Work |
| :--- | :--- |
| architect | Decide where the shared picker lives, since admin and panel have separate `components/ui` folders and no shared package was found; decide the resolver's module and the settings column placement |
| database-engineer | Migration for `fiscal_year_start_month` and the indexes in 4.5, checked with `EXPLAIN`; running-balance query for "as of" |
| backend-builder | Resolver, error codes, adoption per endpoint in the order above, CSV file name and paging, billing-zone day grouping for sign-ups |
| frontend-builder | `RangePicker`, popover, calendar and sheet (panel needs Popover, Calendar and chart pieces added), URL and session persistence, empty and loading states, messages in en, hi, ar, RTL |
| wireframer | Per-screen wireframes beyond 6.5 and 6.7 as each phase starts |
| qa-tester | Test plan below; browser checks one tab at a time (owner's rule) |
| code-reviewer, security-reviewer | Review each phase; security for the money endpoints and CSV (scope not widened, no ids, cost of long ranges) |

### 7.3 Test plan

- Resolver, unit: every preset on ordinary days; 31 December and 1 January; 29 February; the
  day daylight saving starts and ends; zones at the extremes (+14 and -11) so a payment at
  23:30 local lands on the right day; fiscal start month 1 and 4 on 31 March and 1 April;
  `from` after `to`; only one date; preset together with dates; unknown preset; span over
  the maximum; future `to` clamped; `all_time` on an endpoint that refuses it.
- Clock test: freeze time at 2026-12-31 23:59 and 2027-01-01 00:00 in the billing zone and
  check the default range, the totals and the chart flip with no other change.
- API: for each adopted endpoint, a row on the first and last day of the range is included
  and the day after is not; a client cannot read another organization's rows with any range;
  support gets no money fields under any range; the audit scope (own vs all) is unchanged;
  no `id` field and no numeric row id in any response, cursor or CSV; the CSV rows equal the
  screen rows for the same range; error bodies hold codes only.
- Front end: range survives refresh and back; shared URL opens the same range; an invalid URL
  falls back with a notice; a slow old response does not replace a newer one; empty state
  buttons work; first-week hint appears and goes away; sessionStorage preset is ignored when
  the URL has one and cleared on sign-out.
- Accessibility and layout: full keyboard run of the control (open, choose, custom, type
  dates, apply, Esc); screen reader names and live region; 390 px sheet; right to left in
  Arabic with the calendar mirrored; dates, numbers and money through `Intl` in en, hi, ar;
  touch targets.
- Performance: the heaviest aggregate (revenue and sign-ups for 5 years) on seeded data with
  the new indexes; the plan shows index use.

## 8. Open questions for the owner

1. Financial year: is the default calendar year (proposed) right, and should the Owner
   setting start at 4 (April) for the company's own books now?
2. "Last 4 or 6 months": do you want 3, 4 and 6 months all, or only 3 and 6 (proposed)?
3. Work lists (projects, leads, clients, overdue items): default to All time (proposed, so
   open work never hides) or also to this year?
4. Clients: is one platform time zone for every client acceptable, or must a client's own
   zone decide their year?
5. Remembering the choice: session only (proposed), or never, or kept for good?
6. Show the first-week hint ("A new year has started. Show last year") or leave the new year
   plain?
7. Comparison against the same days last year on the Home tiles: yes now, or later?
8. Should the client panel Home get a "Spent this year" tile, or stay free of numbers?

## 9. Decisions

| # | Proposal | Status |
| :--- | :--- | :--- |
| 1 | Default range is the calendar year to date, via an Owner financial-year start month | Proposed |
| 2 | Day boundaries in `billing_settings.time_zone` for staff and clients | Proposed |
| 3 | Range as dates, `range` preset or `from`/`to`, error codes in 4.3, 5 year maximum | Proposed |
| 4 | Entity lists default to All time; summaries and flows default to this year | Proposed |
| 5 | URL is the source of truth, session-only memory of presets | Proposed |
| 6 | Page-level control replaces the card-level tabs | Proposed |
| 7 | Comparison chips in a later phase | Proposed |

### Owner decisions, 25 December 2026

The owner approved building the range filter with these decisions. They replace the
proposals above where they differ.

| # | Decision |
| :--- | :--- |
| 8 | The default is the calendar year to date. The Owner setting `fiscal_year_start_month` (default 1) changes what "This year" and "Last year" mean. |
| 9 | Presets: Today, Last 7 days, Last 30 days, Last 3 months, Last 6 months, This year, Last year, All time (only where a screen allows it) and Custom. No Last 4 months. |
| 10 | Work lists default to All time. Flow numbers and summary tiles default to This year. |
| 11 | One platform time zone, `billing_settings.time_zone`, sets the day boundaries for everyone. |
| 12 | The choice lives in the URL (`range=<preset>` or `from` and `to` dates) and is remembered per screen for the session only, presets only. |
| 13 | The optional extras of phase 4 (comparison chips, first-week hint) are not built now. |

### API decisions, phase 0 to 2 (25 December 2026)

Built in `apps/api/src/range.rs`; handlers call `Range::resolve` and never parse dates.

| # | Decision |
| :--- | :--- |
| 14 | `fiscal_year_start_month` lives in `billing_settings`. Owner reads and saves it at `GET`/`PUT /api/v1/admin/settings/fiscal-year` (`{ month, code }`, the authenticator code like the other settings saves; `invalid_month` for a value outside 1 to 12; audit row `settings_updated`). It is also in the admin settings read (`billing.fiscalYearStartMonth`, `billing.timeZone`) and in the public platform status (`fiscal_year_start_month`, `time_zone`), which the pickers read. |
| 15 | Two rule sets: flow numbers (Owner Home, revenue) default to `this_year` and refuse `all_time` with `range_preset_not_allowed`; lists (audit, activity, payments, balances, billing history) default to `all_time`. |
| 16 | A range with `all_time` resolves to `from: null` in the response, not to the first record; list endpoints simply apply no lower bound. |
| 17 | `to` after today is clamped to today. `from` after today is `range_in_future`. `from` after `to` is checked first and is `invalid_range`. The 1,830 day limit counts the clamped span. |
| 18 | Every ranged JSON body carries `range { from, to, zone, preset, dateField, bucket? }`. Payments and the CSV export are bare arrays, so the same facts travel in the headers `x-range-from`, `x-range-to`, `x-range-zone`, `x-range-preset` beside `x-has-more`. |
| 19 | Old parameters keep working. Audit and activity still take RFC 3339 `from`/`to` (a value with a `T`); then no `range` block is returned. Payments still take a lone `from` (to today, no 5 year limit) or a lone `to`. `months=6\|12` on revenue stays one more release as a custom range of whole months. Only `from=yesterday`-style garbage changed its code, from `invalid_request` to `invalid_range`. |
| 20 | Owner Home: `lastDay` stays (rolling 24 hours); new `rangeTotals { signUps, keysCreated, keysRevoked }` and `signUps` bucketed by billing-zone day, week (Monday) or month; the bucket is `bucket=day\|week\|month`, default day up to 92 days and month above. Each point's `date` is the first day of its bucket. Without parameters the default is now this year in months, no longer the last 90 days, so the browser's 7-day math must move to the server numbers. |
| 21 | Revenue: per currency `buckets`, `months`, `total`, `thisMonth` and `lastMonth`; "this month" is the month of the range's last day. Only currencies with a payment in the range are listed. `paid_on` is already a billing-zone day, so no instants are involved. |
| 22 | Balances (`/admin/balances/{client}`, `/organizations/{pid}/balance`): `balances` stays the live balance; new `summary` per currency (`opening`, `moneyIn`, `out` as a positive number, `closing`) and `entries` limited to the range. A currency with no entry by the end of the range is left out. The list `GET /admin/balances` ("as of" per client) and paging of entries are not built yet. |
| 23 | Billing history is the `history` list of `GET /admin/billing`; the range narrows it by `paid_on` and leaves `due` alone. |
| 24 | Instants for event tables come from Postgres (`date AT TIME ZONE zone`), start included and end excluded, so 23 and 25 hour days are right; filters that include their end use the last microsecond. |
| 25 | Indexes added in `m20261225_000501_range_filter`: `users(created_at)`, `api_keys(created_at)`, `api_keys(revoked_at)` where not null, `project_payments(paid_on)` and `(project_id, paid_on)`, `store_orders(created_at desc)`, `leads(created_at)`, `quotations(created_at)`, `jobs(created_at)`. `balance_entries` and `audit_logs` already have a usable index. Not yet checked with `EXPLAIN` on realistic row counts. |
