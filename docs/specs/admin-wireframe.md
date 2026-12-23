# Admin, first release: flow and wireframes

Status: approved by the user on 2026-12-19, all 13 recommendations below.

## Decisions (2026-12-19)

The user accepted every recommendation in the table at the end, with two limits they set:
new screens still need their own text wireframe and approval, and tax rules stay open.

- Look: dark rail with the STAFF tag (built). Home: attention list (built). Search: name,
  member or billing email, and key prefix (built). Roles: Owner, Support and Finance now
  (built; Support now sees the client list and client page, without money).
- Suspend: Owner only, at organization level; API keys and new keys stop, sign in still works
  with a notice. Built 2026-12-19 after the user approved `admin-client-account.md`.
- Resend verification and password reset from admin: approved and built on the client page's
  Members tab (`admin-client-account.md`), each with a reason.
- Full audit log Owner only, others their own actions (built). The Home page's recent staff
  actions follow the same rule.
- 2FA code again on staff changes (built). Items 9, 11 and 12 were settled in `staff-auth.md`.
- Since this wireframe, Customers became Clients (`/clients`), so the customer screens below
  live on the client list and client page.

### What Home counts (built 2026-12-19)
- Organizations: those with an account; clients that staff added without one are not counted.
- Repeated failed sign-ins: a member with three or more failed sign-ins in the last 24 hours.
- Unverified: a member who has not verified their address three days after signing up.
- Each attention line opens the client list filtered by the same rule, so the counts match.
- Sign-ups: one point per UTC day for the last 90 days.
- Suspended: organizations an Owner has suspended.

### What makes it a different app
- A permanent dark ink rail at the inline start. The customer panel has no sidebar.
- A "STAFF" tag beside the mark, on every screen including sign in.
- A cool grey stage instead of warm off-white, and denser tables.
- Same tokens, font and coss ui components. Orange stays the main-action colour.
- Plain option: the panel's top bar painted dark. I recommend the rail, because it is recognisable at a glance and holds the Planned items.

### What the backend has today
- **Exists:** users (pid, name, email, verified, created), organizations, memberships, API keys (prefix, last used, revoked), and 7 audit events (sign in, failed sign in, password reset and change, organization renamed, key created and revoked).
- **New work:** staff accounts, TOTP, backup codes and sessions; a suspended state and its enforcement; audit `pid`, staff actor, target and reason; recording IP (the column exists, but `record` never writes it); admin search and paging.
- Sign-up is not audited. New sign-ups come from `users.created_at`.

### Flow
```
Invite email -> /invite/<token> -> set password -> 2FA setup -> backup codes -> Home
/sign-in -> /two-factor -> Home  (or back to the address first asked for)
Home -> /customers -> /customers/<org pid>?tab=members|keys|activity
Rail -> /staff, /staff/<pid>, /staff/roles, /audit
```

### 1. Staff sign in (`/sign-in`), and accepting an invite
```
                 (A) Arknox  [STAFF]
        +--------------------------------+
        | Staff sign in                  |
        | Email     [__________________] |
        | Password  [______________] (o) |
        | [          Continue          ] |
        | Staff only. Activity is logged.|
        +--------------------------------+
                  Language v
/invite/<token>: same card. Email (read only), Name, New password, [Continue]
```
- No sign up, social button or "remember me". Forgotten password: ask an Owner for a new invite.
- **States:** the button spins while sending. A wrong email, password or disabled account gives one message. Too many tries says try later. A network error keeps the input. An expired or used invite says so and asks for a new one.
- **Mobile:** full-width card.
- **Components:** Card, Form, Field, Input, InputGroup, Button, Spinner, Alert, Select.

### 2a. First-time two-factor setup (`/two-factor/setup`)
```
  Step 1 of 2: Connect your authenticator app
  +-----------+  1. Scan this code
  |  [ QR ]   |  2. Or type this key: JBSW Y3DP ... [Copy]
  +-----------+  3. Enter the 6 digits  [_][_][_][_][_][_]
                                        [ Verify ]
  Step 2 of 2: Save your backup codes
  Shown once. Each works one time.
     4F7K-92QD    M3XT-8LPA    ... (10)
  [Copy]  [Download]
  [ ] I have saved these codes                [ Finish ]
```
- Cannot be skipped. 2FA is on only after a correct code, and Finish needs the checkbox.
- **States:** skeleton while the secret loads; a wrong code clears the boxes; a load error offers Retry. Leaving before Finish restarts setup at next sign in.
- **Mobile:** the key and Copy come first, since a phone cannot scan itself.
- **Components:** Card, OTPField, Button, Checkbox, Alert, Skeleton, Toast. QR is drawn in the browser by a local library (for example `qrcode.react`; check its licence), never a third-party service.

### 2b. Code entry (`/two-factor`)
```
        +--------------------------------+
        | Enter your code                |
        |      [_][_][_][_][_][_]        |
        | [           Verify           ] |
        | Use a backup code              |
        | Lost both? Ask an Owner        |
        | Back to sign in                |
        +--------------------------------+
```
- "Use a backup code" swaps the boxes for one input. After use, show how many are left.
- **States:** wrong or used code on the field; after 5 failures, a timed lock; an expired step returns to sign in.
- **Components:** OTPField, Input, Button, Alert.

### 3. Home (`/`)
```
+-------------+-----------------------------------------------------------+
| (A) STAFF   | [ Find email, organization or key prefix  Ctrl K ]   (RK) |
|             |-----------------------------------------------------------|
| > Home      | Needs attention                                           |
|   Customers |  ! 3 accounts with repeated failed sign-ins (24h)  View > |
|   Staff     |  ! 5 accounts unverified for over 3 days           View > |
|   Audit log |  ! 1 suspended organization                        View > |
|             |                                                           |
| PLANNED     | Last 24 hours                                             |
|  Billing    |  4 sign-ups . 6 keys created . 1 key revoked              |
|  Projects   |                                                           |
|  Support    | Recent staff actions                         Audit log >  |
|  Settings   |  10:42  Riya  revoked key ak_9fQ2xLm  (Asha Studio)       |
|  Store      |                                                           |
|  Content    |                                                           |
|  HR         |                                                           |
+-------------+-----------------------------------------------------------+
(sample names and numbers, to show layout only)
```
- **Plain option:** four count cards (users, organizations, keys, events). **Recommended:** the list above, where every line opens the records behind it.
- **Move:** View opens a filtered list. Planned items are grey text, not links. The avatar menu has profile, language, theme and sign out.
- **States:** empty shows "Nothing needs attention"; each block has its own skeleton and Retry. A warning dialog appears 2 minutes before the session ends.
- **Mobile:** the rail becomes a menu button opening a Sheet; the dark header and STAFF tag stay. Find becomes an icon.
- **Components:** Sidebar, Command, Card, Badge, Menu, Empty, Skeleton, Alert, Sheet, AlertDialog.

### 4a. Customers (`/customers`)
```
| Customers                                                              |
| [ Search name, member email or key prefix___ ]   [ Status: All v ]     |
| Organization   Owner              Members  Keys  Created     Status    |
| Asha Studio    asha@example.com         1     2  3 Dec 2026  Active    |
| Meher Works    meher@example.com        3     0  1 Dec 2026  Suspended |
|                                                   [ < Previous  Next >]|
```
- A row opens the detail. An email or prefix match shows why it matched under the name. Filters stay in the address.
- **Plain option:** search by organization name only. **Recommended:** also email and key prefix, which is what a support request usually contains.
- **States:** none yet; no match with "Clear search"; skeleton rows; error with Retry.
- **Mobile:** each row becomes a card (name, owner, status).
- **Components:** Table, InputGroup, Select, Badge, Pagination, Empty, Skeleton, Alert.

### 4b. Customer detail (`/customers/<org pid>`)
```
| Customers / Asha Studio                                                |
| Asha Studio  [Active]                                 [ Suspend... ]   |
| Owner asha@example.com . Created 3 Dec 2026 . 1 member . 2 active keys |
| [ Members ]  [ API keys ]  [ Activity ]                                |
|------------------------------------------------------------------------|
| Members   Name    Email              Role    Verified   Last sign in   |
|           Asha    asha@example.com   Owner   Yes        2 h ago    [:] |
| API keys  Name    Prefix       Last used   Status                      |
|           Live    ak_9fQ2xLm   2 h ago     Active          [Revoke...] |
| Activity  Time    Who      Action            IP                        |
|           10:42   Asha     Created a key     203.0.113.7               |
```
```
+-- Suspend Asha Studio? ---------------------+
| Its API keys stop working at once. Members  |
| can sign in and see a "Suspended" notice.   |
| Reason (required) [_______________________] |
| Type the organization name [______________] |
|                  [Cancel]  [Suspend]        |
+---------------------------------------------+
```
- **Actions:** Suspend and Unsuspend (reversible), and Revoke key (permanent). Each needs a reason and is logged. Revoke uses the same dialog without the typed name.
- **Optional:** the member [:] menu with "Resend verification" and "Send password reset". Both emails exist today.
- **Not offered:** delete, edit, sign in as the customer, or showing a full key.
- **Activity:** this organization's events. Members' sign-ins are a separate filter, because they belong to the person and not to the organization.
- **Plain option:** all three sections stacked on one page. **Recommended:** tabs, so activity can page without pushing keys out of view.
- **States:** "Not found" for an unknown pid; no keys; no activity; an already revoked key refreshes the list; a failed action keeps the typed reason.
- **Mobile:** tabs stay, rows become cards, the dialog becomes a bottom sheet.
- **Components:** Breadcrumb, Badge, Tabs, Table, Menu, AlertDialog, Field, Textarea, Input, Drawer, Toast, Empty.

### 5a. Staff (`/staff`, `/staff/<pid>`)
```
| Staff                                     [ Roles ]  [ Invite staff ] |
| Name     Email                Role      2FA     Last sign in     |    |
| Riya     riya@example.com     Owner     On      Today            [:]  |
| Sam      sam@example.com      Support   Setup   Invited          [:]  |

+-- Invite staff ------------------------------+
| Email [_____________________________]        |
| Role  ( ) Owner  (o) Support  ( ) Finance    |
| Link expires in 24 hours.                    |
| Your 6-digit code [_][_][_][_][_][_]         |
|                   [Cancel]  [Send invite]    |
+----------------------------------------------+
```
- [:] menu: change role, reset 2FA, disable or enable, resend or cancel invite. Each needs a reason. The last Owner cannot be demoted or disabled. A row opens that person's details and actions.
- **States:** only you, with "Invite your team"; already invited; email failed, with resend; skeleton and error as above.
- **Mobile:** cards; the invite is a full-height sheet.
- **Components:** Table, Badge, Menu, Dialog, RadioGroup, OTPField, Toast.

### 5b. Roles (`/staff/roles`, read only)
```
|                               Owner   Support   Finance |
| See customers                  yes      yes       yes   |
| Revoke key, resend emails      yes      yes       -     |
| Suspend or unsuspend           yes      -         -     |
| Manage staff                   yes      -         -     |
| Audit log                      all      own       own   |
| Billing (planned)              yes      -         yes   |
```
- Fixed roles, no editor. Controls a role lacks are hidden, and the API answers "not found".
- **Mobile:** one block per role. **Components:** Table.

### 6. Audit log (`/audit`)
```
| Audit log                                                              |
| [Who v] [Action v] [Organization____] [Date range]           [Clear]   |
| Time (your zone)  Who            Action        Target          IP      |
| 13 Dec, 10:42     Riya (Staff)   Revoked key   ak_9fQ2xLm   203.0.113.7|
|   > Reason: key posted publicly                                        |
| 13 Dec, 10:30     Asha (Customer) Signed in    -            198.51.100.4|
|                                                   [ Load more ]        |
```
- Read only: no edit or delete. A row expands to show the reason; targets link by pid. Older rows have no IP or target and show "-".
- **States:** no events; no match with Clear; skeleton; error with Retry.
- **Mobile:** a timeline list, filters in a Sheet.
- **Components:** Table, Select, Combobox, DatePicker, Badge, Collapsible, Button, Sheet, Empty.

### All screens
- **Right to left:** the rail and sheets move to the right and arrows mirror. Emails, key prefixes, codes, IPs and OTP boxes stay left to right.
- **Text and dates:** Paraglide in en, hi and ar; audit actions are translated codes; dates use `Intl`.
- **Icons:** Hugeicons stroke-rounded.
- **Components:** only some coss ui files are in `E:\my own project\arknox\arknox-platform\apps\panel\src\components\ui`. Sidebar, Table, Tabs, OTPField and others must be added. Confirm each against the current coss ui registry. How the two apps share them is for the architect.

## Open decisions

| # | Decision | Recommendation |
| :-- | :--- | :--- |
| 1 | Look: dark rail, or the panel's top bar in dark | Dark rail with STAFF tag |
| 2 | Home: attention list or count cards | Attention list |
| 3 | Search: name only, or also email and key prefix | All three |
| 4 | Roles now: Owner, Support, Finance | Ship all three. Finance is read only until Billing exists |
| 5 | Who can suspend | Owner only |
| 6 | What suspend does | Block API keys and new keys; sign in still works and shows a notice. This needs a small change in the customer panel |
| 7 | Suspend level: organization or also a person | Organization only now |
| 8 | Resend verification and password reset from admin | Include; low risk and useful for support |
| 9 | Session length | 30 minutes idle, 8 hours maximum |
| 10 | Who sees the full audit log | Owner only; others see their own actions, plus activity on a customer page |
| 11 | How the first Owner is created | A server command, with no web sign-up |
| 12 | Staff forgot password | A new invite from an Owner; no public reset page |
| 13 | Ask for a 2FA code again before risky actions | Yes for staff changes (invite, role, reset, disable); a reason is enough for the others |


## Proposed: Settings > Company > Bank account (waits on approval, 20 Dec 2026)

The server already stores the bank account (`/admin/settings/bank-transfer`, owner only, saved
with an authenticator code, audited without the numbers), and quotation PDFs print it when
"Show on documents" is on. The only form for it sits on the hidden Billing > Bank transfer tab,
so today nobody can enter it. Proposal: edit it where it is shown, on Settings > Company.

```
Settings › Company
…
┌ Bank account ─────────────────────────────────────────────────┐
│ Printed on quotations when "Show on documents" is on.         │
│                                                                │
│ No bank account yet.                     [ Add bank account ]  │   ← empty
│                                                                │
│ HDFC Bank, account ending 4321, HDFC0001234       [ Edit ]     │   ← saved
│ (●) Show on documents                                          │
└────────────────────────────────────────────────────────────────┘

[ Add bank account ] / [ Edit ] opens a side sheet:
┌ Bank account ──────────────────────────────────────────── ✕ ┐
│ Account holder *            [                             ] │
│ Bank name                   [                             ] │
│ Account number or IBAN *    [                             ] │
│ IFSC (India only)           [            ]                   │
│ SWIFT / BIC                 [            ]                   │
│ UPI ID (India only)         [                             ] │
│ Note under the bank details [                             ] │
│   e.g. "Please quote the quotation number"                  │
│                                                              │
│ Remove bank account                   [ Cancel ]  [ Save ]  │
└──────────────────────────────────────────────────────────────┘
Save → "Enter your authenticator code" → saved; the audit says the bank account changed,
never the numbers. Remove asks once, then the same code.
```

- Owner only, as today. Other staff see the summary without Edit.
- The "clients can pay by bank transfer" switch is not on this sheet: client transfers have no
  server side yet, so Billing > Bank transfer stays hidden until they do.
- Only the last four digits show outside the sheet; the sheet shows the full number to the owner.

### Added: "Show to clients" (approved 2026-12-21, built)

```
│ HDFC Bank, account ending 4321, HDFC0001234       [ Edit ]     │
│ (●) Show on documents                                          │
│ ( ) Show to clients                                            │
│     Clients see this account in their pay dialogs and on their │
│     balance page.                                              │
```

- A second switch under "Show on documents", shown once an account is saved. Owner only, with a
  fresh authenticator code, audited as `settings_updated` with target `bank shown_to_clients`
  or `bank hidden_from_clients`, never the numbers.
- Stored in `bank_account.show_to_clients` (migration `m20261221_000003_bank_for_clients`, off by
  default). `transfers_on` stays untouched for a later client-reports-a-transfer flow.
- `PATCH /api/v1/admin/settings/bank-transfer/clients` with `{show, code}`; the company view's
  `bank` adds `clients`. Messages `company_show_to_clients` and `company_show_to_clients_hint` in
  en, hi and ar. The client side is in `projects-billing.md`, "Bank details for the client".

## Home: money cards (approved 2026-12-21, built)

```
| [Stats: users · clients · keys · this week]                    |
| [Sign-ups chart]                    | [Needs attention]       |
| ┌ Payments received ─ [INR][USD] [6M|12M] ┐ ┌ To collect ─────┐ |
| │ This month ₹4,20,000 · last ₹3,10,000   │ │ INR ₹80,000 due │ |
| │ ▂▃▅▂▇▆▃▅▆▇▅█  (one bar per month)       │ │     ₹20,000 late│ |
| │                  Billing history ›      │ │ USD $1,200 due  │ |
| └─────────────────────────────────────────┘ │  View due ›     │ |
|                                             └─────────────────┘ |
| [Recent staff actions]                                          |
```

- **Who:** Owner and Finance (the `billing` permission). Support never sees money, so the
  cards read their own endpoint, `GET /api/v1/admin/overview/revenue?months=6|12` (default 6),
  not `/admin/overview`, which Support can read. Support gets not found there.
- **Revenue:** project payments of every method (balance and Razorpay included), before tax,
  less reversals (their negative rows count in the reversal's month), grouped by the project's
  currency and the payment day's month; the current month is the billing day's. Money put on a balance is not revenue until it
  pays a bill. Months without payments are 0.
- **One series per currency:** amounts are never added across currencies; the currency tabs
  pick one. Tabs list the currencies with a payment in the last 12 months, the one with most
  money moved first, so they stay the same at 6M and 12M. The admin loads 12 months once and
  shows the last 6 for 6M.
- **To collect:** the Billing > Due list summed per currency: dated instalments of running
  projects with money left, before tax; "late" is the part whose due day has passed in the
  billing time zone. Undated instalments and projects on hold or completed are left out.
- **States:** each card has its own skeleton and Retry; "No payments yet" and "Nothing to
  collect" when empty. Bars mirror right to left; money uses `Intl.NumberFormat` with the
  currency. Links: Billing history (`/billing?tab=history`) and View due (`/billing?tab=due`).
  The cards stack on mobile.
- **Icons:** Hugeicons Money03 and Invoice01.

## Settings › Payments and Operations (built 2026-12-21)

Decided by the design agent under the user's 2026-12-21 go-ahead ("no more wireframe approvals;
build as the design agents recommend"); the user reviews the look later. Both are Owner only.

- **Settings › Payments** is a read-only status card for Razorpay, since its keys live only on
  the API host: On · Test / On · Live / Off badge, key id's last four characters, webhook secret
  set or not, webhook address with Copy, events, currencies, largest payment, last payment
  credited, and warnings that link to the filtered audit log. No form, switch or secret field.
  Drawing and rules: `payments-razorpay.md`, "Settings › Payments: read-only status".
- **Operations** (`/operations`, rail item under Audit for Owners): a "Scheduled runs" card with
  the last daily, monthly and sweep run, a warning when no daily run finished in 26 hours, and the
  background job list with status tabs, a Kind filter, paging and a details sheet. Read only; no
  Retry yet. Drawing and rules: `jobs.md`, "Operations screen".
- Why these placements: payment keys are a setting, so their status stays on the Settings tab
  staff already look in; jobs are live system health, not a setting, so they get their own rail
  item, the one already reserved in the Planned list. Owners also see failed jobs on Home's
  Needs attention list, so a failure is seen without opening Operations.
- Components: coss ui Card, Badge, Alert, Tabs, Sheet, Table (through `DataTable`), Select
  (through `FilterSelect`), Skeleton, Empty. Icons: Hugeicons stroke-rounded. Text in en, hi, ar.

## Billing, quotations and shared behaviour (built 2026-12-23)

- **Reverse a payment** (project page, Payments received): the row menu in the table and on the
  phone card offers "Reverse payment…" to an Owner, on a payment that is no reversal and has none.
  The dialog says what happens and asks for a reason (3 to 500 characters) and the authenticator
  code. It keeps one `Idempotency-Key` while it is open. Finance reads under the heading that an
  Owner can do it. A reversal and its payment name each other by receipt or payment number.
  Money that came through the balance stays there after a reversal, so the dialog says so and names
  Balance > Adjust: always for an online payment, and for a bank transfer when the client reported
  it (a payment does not tell a reported transfer from one staff wrote down, so it says both).
- **A store order's bill** is shown as "Store order SO-00001" in the reader's language wherever a
  project is named. Its amount and instalments are fixed, so those actions are left out with a
  line that says why; recording a payment, reminding and reversing stay. The bill of a closed
  order cannot be reopened: the button is off, with the same line.
- **Monthly bills**: balance entries and amount changes name the month in the reader's language.
- **Dates**: a payment starts on the company's billing day (`billingDay`), and a quotation and a
  new monthly service on the server's `today`, never on the browser's date.
- **Quotations**: one draft at a time, so "Continue draft" opens it. The preview carries the
  version, total and date of what it shows. Download gives the issued version; a first draft has
  none. A failed mail can be sent again only for the current version. Recording an acceptance
  sends the version on screen; if another was issued meanwhile, the dialog shows that one. The
  client's own acceptance reads "Accepted by", one staff wrote down "Recorded by".
- **Builder**: every client can be picked, and the quotation's own client is always there. What
  the server would refuse is marked on its field before saving: a stage without its date, an
  amount or quantity of 0, more than 2 decimals, a discount that leaves nothing, stages over the
  total. Amounts are rounded in whole hundredths exactly as the server rounds them. What an
  issue still lacks is listed in words. Everything wrong is marked on the first try.
- **Approvals** hold project and balance transfers; hosting transfers join when hosting is real.
- **Forms with language tabs** open the first tab whose required field is empty.
- **Currencies** offered are the ones the server takes.
- **Amounts, quantities and percentages** take a decimal comma: `12,50` is 12.50. A comma before
  groups of digits still separates thousands. A currency without decimals has no decimal comma.
- **Required dates** cannot be emptied by choosing the selected day again; optional ones can.
- **Nobody's name**: work of the server reads "System", a deleted client "Deleted account".
- **Lists**: a page past the end moves to the last page.
- **Errors**: a screen that fails to draw, or whose code file is gone after a release, shows
  "Something went wrong" with Reload; the second case first reloads by itself once.
- **Maintenance mode** closes the whole customer panel, sign-in included (it shows only the
  notice), clients' quotation links and API access. The public website and this admin stay open,
  and the texts say so.
