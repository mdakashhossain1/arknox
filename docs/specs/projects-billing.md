# Projects and billing

Status: approved 2026-12-13. Code findings on the old system are in
`billing-legacy-audit.md`.

## Problems the user had

- Finished and running projects appeared in one list.
- Creating a project was long and asked for data that was never used.
- A client with several projects could not see what each one still owed.
- The agreed amount could not be raised (50,000 to 60,000); it needed a separate payment.
- A project did not hold all its payments, done and upcoming, in one place.
- SMS after a payment was integrated but did not arrive.

## Rules

1. A project is the folder: agreed amount, changes, instalments, payments and messages.
2. The list opens on Ongoing. On hold and Completed are separate tabs.
3. Creating needs client, name and amount. Schedule and description are optional and can be
   added later.
4. The agreed amount changes through a recorded change (amount added or removed, reason, who,
   when). The first amount is never overwritten.
5. Unpaid instalments can be edited, split or added. A paid one is never edited or deleted.
6. Total, paid, pending and overdue are calculated from the records, never typed.
7. Instalments not yet scheduled are shown, so the schedule always adds up to the total.
8. The total cannot go below the amount paid without a refund or credit record.
9. Email and SMS sent for a payment are listed with their delivery result and can be resent.
10. The client sees the same project folder, plus one total owed across all projects.

## Screens (admin)

```
Projects                                              [ New project ]
[ Ongoing 6 ]  [ On hold 1 ]  [ Completed 14 ]        Search...
Project            Client        Total     Paid      Pending   Next due
Shop website       Asha Studio   60,000    30,000    30,000    5 Jan
Booking app        Meher Works   90,000    90,000         0    -
```

```
+-- New project ------------------------------+
| Client   [ search or add                  v]|
| Name     [_______________________________]  |
| Amount   [__________]  Currency [INR v]     |
| [ ] Split into instalments                  |
|                        [Cancel]  [Create]   |
+---------------------------------------------+
```

```
Projects / Shop website                     Asha Studio     [ Hold ] [ ... ]
Total 60,000      Paid 30,000      Pending 30,000      Overdue 0
[==============--------------]  50%
[ Payments ]  [ Amount changes ]  [ Messages ]  [ Details ]

Payments                          [ Record payment ] [ Add instalment ]
Paid       Advance          20,000   12 Nov   UPI            Receipt
Paid       Design           10,000   28 Nov   Bank transfer  Receipt
Due 5 Jan  Development      20,000                           Edit  Remind
Not scheduled               10,000                           Schedule

Amount changes
12 Nov   Agreed             50,000   Riya
02 Dec   Added             +10,000   Riya   "Two more pages"
```

## Decided by the user (2026-12-13)

- An amount change applies at once, with no client acceptance. The client gets an email and a
  notification in their panel.
- Advance payments and part payments ("half now, half later") are supported, for every
  country.
- Tax follows the Indian standard for every customer, in every country. The rule stays a
  setting and each invoice keeps the rate it was issued with.
- Clients outside India are onboarded through the panel with no KYC.
- KYC is only for users in India. It is not asked at sign up; it is required once a project is
  created for them, as guided steps, and project work starts after it. It will use an OTP
  based verification service and is skipped for now.

- Tax is added on top of the amount.
- Currency is not fixed. A project is agreed in a chosen currency, and a client pays in the
  currency their gateway charges locally. A payment keeps the amount and currency charged,
  the exchange rate and the amount credited to the project.
- Gateways: Razorpay and Cashfree, both with international payments, more may be added. In
  settings staff tick which one comes first; the other is offered as well, and takes over when
  the first is switched off or cannot start a payment. Never retry on the other gateway after a
  payment has started, or the client can be charged twice.
- Everything billing had before (bank transfer approval, due list, reminders, history) comes
  back, rebuilt.

## Adding a gateway

A new gateway (PayPal or another) must not need changes to screens or billing rules.

- One adapter per gateway behind one interface: start payment, verify its signed webhook,
  read status, refund.
- One registry entry per gateway: key, name, logo, currencies, domestic and international
  support and its settings fields. Screens are drawn from the registry.
- The database stores the gateway key as text, and billing code never branches on it.

## Who sees money, and where transfers go

Decided 2026-12-13.

- In a client organization only the owner and admins see projects and amounts. The API must
  enforce this, not only the panel.
- Staff fill in the bank account (holder, bank, number, IFSC, UPI, SWIFT, instructions) in the
  admin settings. The client's bank transfer step shows the filled fields. Only an Owner can
  change them, and every change is logged.

## Bank details for the client (approved 2026-12-21, built)

Approved by the user on 2026-12-21. The client sees where to pay by bank transfer. Reporting a
transfer for staff to approve was built later the same day ("Reporting a bank transfer" below).

```
Pay "Design – 2nd instalment"                    [x]
Amount ...          | Payment method
                    | ( ) Razorpay  (o) Bank transfer
                    | Account holder  Arknox Tech    [copy]
                    | Account no.     1234…4321      [copy]
                    | IFSC            HDFC0001234    [copy]
                    | (i) We add the payment once it reaches us.
                                            [ Close ]
```

- Staff turn on "Show to clients" in Settings > Company > Bank account (`admin-wireframe.md`).
- `GET /api/v1/organizations/{org}/bank-account`, Owner and Admin of the organization only
  (membership and role checked on every request; others `forbidden`, strangers `not_found`). It
  answers `{on: true, holder, bankName, accountNumber, ifsc, upiId, swift, instructions}` only
  while the switch is on and an account number is filled in; otherwise `{on: false}` with no
  numbers. No row id is sent.
- Both pay dialogs (a project's Pay and Balance > Add money) offer "Bank transfer" only once that
  answer says `on: true`, never while it loads or after a failure. Choosing it shows the filled
  fields, each with a copy button, the note "We add the payment once it reaches us." and a Close
  button: no reference field and no submit. Staff record the money as today.
- The Balance page shows a small "Bank details" card while the account is shown, folded until
  "Show details" is pressed.
- Messages `pay_transfer_reaches_us`, `balance_bank_title`, `balance_bank_text`,
  `balance_bank_show`, `balance_bank_hide` in en, hi and ar.

## Paying any amount

Approved 2026-12-13. A client may pay any part of a project's balance, chosen with a slider or
typed. It is one charge and one receipt. It fills the oldest unpaid instalments first and any
rest is an advance. One payment may be open per project at a time, a gateway payment id is
recorded once, and money waiting for approval is taken off what can be paid.

### As built: paying a project through Razorpay (2026-12-21)

No new screen: the project's existing Pay dialog now opens Razorpay. The rule above holds: the
money fills the chosen instalment first, then the project's oldest unpaid instalments, due or
not, and whatever is left goes to the client's balance. Details in `payments-razorpay.md`,
"Paying a project".

### Staff recording a payment without an instalment (23 Dec 2026)

Admin Record payment with no instalment chosen ("Oldest unpaid first") follows the same rule:
the money fills the project's oldest unpaid instalments, due or not, then the part not scheduled
yet (written as a new instalment titled from the request), and whatever is left goes to the
balance with the staff member's code. It is one payment row with one allocation per
instalment. Before, it went only to the part not scheduled yet and answered `already_paid`
while scheduled instalments were open. A payment day still to come is refused with
`invalid_date`; the staff project answer gives `billingDay`, today in the billing time zone, as
the latest day to offer. Decision the owner can change: instalments a waiting
bank transfer has reserved are filled too, since staff see the waiting transfer.

## Reporting a bank transfer (built 21 Dec 2026 without approval, owner reviews later)

Old rule kept (legacy `PaymentController::submit`, admin "Approve offline payments"): a client
who paid by bank sends the reference and a screenshot, staff check the bank and approve or reject,
and approval records the payment. New flow, look and security; the legacy holes (no lock, any
amount, reused references, row ids in forms) are not carried over.

### Flow

```
Client (Owner/Admin)                           Staff (Billing: Owner, Finance)
Pay / Add money > Bank transfer
  account details + copy buttons
  Reference      [ UTR 1234...      ]
  Screenshot     [ choose file ] (optional, image or PDF, 10 MB)
  (i) We check the transfer with our bank ...
                      [ Submit for approval ] ──> Billing > Approvals > Bank transfers
Project page: "Waiting for approval" row         card: amount claimed, project / bills,
Balance page: "... waiting for approval"           client, reference, View file,
                                                   "Reference already used" flag
                                                   [ Reject... ]  [ Approve... ]
                                                 Approve: amount received (more than
                                                   claimed: Owner + authenticator code)
                                                 Reject: reason (the client sees it)
mail + bell <── approved: "Payment received" (project) or "added to your balance"
mail + bell <── rejected: the reason, the reference
```

```
Billing > Settings
┌ Bank transfer ───────────────────────────────────────────────┐
│ Account: HDFC Bank, ending 4321.  Edit in Settings › Company │
│ Clients can report bank transfers                       [●]  │
│   Works while the account is shown to clients ...            │
└──────────────────────────────────────────────────────────────┘
Turning it on or off asks for the authenticator code (Owner only).
```

### Rules as built

- The panel offers the reference form only while staff have turned client transfers on
  (`bank_account.transfers_on`, Billing > Settings, Owner with a fresh code, audited as
  `settings_updated` `bank transfers_on|off`) **and** the account is shown to clients with an
  account number. Otherwise bank transfer only shows the account, as before. The server refuses a
  report then with `transfers_off` (409).
- A project report carries the amount before tax (as the panel's slider does), the reference
  (1 to 100 characters, ASCII; spaces and dashes are ignored when references are compared) and
  optionally the instalment to pay first and one file. The server works out the tax per
  instalment at the project's rate, in the order an approval would pay: the chosen instalment,
  then the oldest unpaid ones, then the part not scheduled yet. It may not be more than what is
  open before tax (`invalid_amount`); nothing open is `already_paid`.
- A balance report carries the amount (the money itself, no tax) and a currency from the
  allow-list.
- **One waiting transfer per project, and one for the balance per organization**
  (`transfer_pending`, 409; a partial unique index backs it). The organization's money lock is
  taken first. `Idempotency-Key` is required; a repeat answers the same transfer, other content
  under the same key is `idempotency_mismatch`.
- **Money waiting is reserved.** The bills a waiting transfer would pay are skipped by auto-pay
  (`settle`) and cannot be paid online: an instalment the transfer pays wholly or partly is left
  out of the project's online pay limit (gateway orders), and so is what it claims of the part
  not scheduled yet. The panel leaves the same out and shows the waiting row. When nothing else
  is open, an online payment is refused with `transfer_pending`.
- **Approval** records the money that actually arrived. For a project, up to the claim needs
  `Billing`. Money for the balance only credits it, so its approval always needs an
  authenticator code (Finance included), as recording a payment that credits the balance does
  (billing-backend decision 1). More than claimed needs an Owner (`AdjustBalance`) and a code
  (`owner_only` 403, `invalid_code`), as the old sample did. In one transaction under the money lock: the reference
  goes into `bank_references` (refused with `reference_used` if any payment or transfer already
  used it), the money is credited to the balance as a `deposit` (`source_key`
  `bank_transfer:<transfer pid>`, unique), and for a project the same money then pays it at once
  (one `project_payments` row, method `bank_transfer`, the client's reference, the approver's
  name; the chosen instalment first, then the oldest, due or not, held or not). What no bill
  needed stays in the balance; auto-pay then runs. Approving again with the same amount changes
  nothing; anything else on a decided transfer is `already_decided`.
- The reference of approved money is **never released**, even if staff later reverse the project
  payment, because the money stays in the balance. To undo a wrong approval: reverse the payment,
  then refund or adjust the balance.
- **Rejection** needs a reason of 3 to 500 characters, which the client sees (mail, bell, balance
  page). Rejecting again changes nothing. The project can be reported again afterwards.
- Audit: `transfer_reported` (client, organization activity; amount claimed, the same target as
  its approval), `transfer_approved` (amount
  received, amount claimed, balance before and after, target `<project or balance>; reference
  <ref>`), `transfer_rejected` (reason, claimed).
- Notices and mail: an approval that paid a project writes the usual `payment_received` notice and
  mail ("Paid by: Bank transfer"). An approval that only reached the balance, and every rejection,
  sends the new mail `mail.bank_transfer` (template `transfer_decided`, en, hi, ar) to the owners
  and admins with a checked address. A project rejection also writes the new notice kind
  `transfer_rejected` (bell: amount, reference, reason). The balance page lists balance transfers
  waiting and those rejected in the last 30 days with the reason.
- The file is stored like other private files (kind `transfer`, PNG, JPEG or PDF, 10 MB, checked
  by content; image metadata such as place and time is removed). Only staff with Billing can
  download it, as an attachment.
- No row id leaves the server; transfers, projects, instalments and files go by `pid`.

### Endpoints

| Method and path | Who | Request | Errors |
| :--- | :--- | :--- | :--- |
| POST `/api/v1/organizations/{org}/projects/{pid}/transfers` | Owner, Admin | multipart `amount`, `reference`, `instalment?`, `file?`; `Idempotency-Key` | `forbidden`, `not_found`, `transfers_off`, `transfer_pending`, `project_closed`, `invalid_amount`, `already_paid`, `reference_required`, `invalid_request`, `file_type`, `file_too_large`, `idempotency_mismatch` |
| POST `/api/v1/organizations/{org}/balance/transfers` | Owner, Admin | multipart `amount`, `currency`, `reference`, `file?`; `Idempotency-Key` | as above, `invalid_currency` |
| GET `/api/v1/admin/billing` | Billing | `transfers`: every waiting project transfer, then the 50 newest decided | |
| GET `/api/v1/admin/bank-transfers/deposits` | Billing | the same for balance transfers | |
| POST `/api/v1/admin/bank-transfers/{pid}/approve` | Billing | `{received, code?}` (code for the balance and above the claim) | `owner_only`, `invalid_code`, `too_many_attempts`, `already_decided`, `reference_used`, `invalid_amount` |
| POST `/api/v1/admin/bank-transfers/{pid}/reject` | Billing | `{reason}` | `invalid_request`, `already_decided` |
| GET `/api/v1/admin/bank-transfers/{pid}/file` | Billing | download | `not_found` |
| PUT `/api/v1/admin/bank-transfers/switch` | Owner | `{on, code}` | `invalid_code`, `too_many_attempts` |

`GET .../bank-account` now also answers `transfers` (true while reports are taken). Table
`bank_transfers` (migration `m20261221_000010_bank_transfers`): a decided row never changes and
none is deleted.

### Decisions the owner can change

1. More than claimed needs an Owner and a code; less than claimed needs no code for a project
   (the old sample's rule). Approving money for the balance always needs a code. A project
   transfer approved after the project was paid by other means leaves the money in the balance
   without a code (the claim was capped by what was owed when it was reported).
2. The rejection reason is shown to the client.
3. One waiting transfer per project and one for the balance at a time.
4. A transfer may be reported for a completed project (it may still owe money), but not for the
   project of a cancelled or refunded store order (`project_closed`, 409); online payment
   stays closed there.
5. The screenshot is optional.
6. Rejected balance transfers stay on the balance page for 30 days.
7. A project transfer that pays more than its project still owes when approved (paid meanwhile)
   leaves the rest in the balance.

## Payment reminders (built 21 Dec 2026 without approval, owner reviews later)

Old rules kept: a manual reminder lists all of one client's pending payments
(`Admin_model.php:262-295`), and a cron sends reminders on a configurable number of days
(`Cron.php:204-301`). Not carried over: reminders listed future bills and amounts without tax
(`billing-legacy-audit.md`).

### Flow and screens

```
Projects / Shop website > Payments
Due 5 Jan  Development  20,000   [ ... ]  ->  Record payment
                                              Send reminder     <- new
                                              Release / Edit / Split / Remove
Send reminder -> toast "Reminder sent to the client" (or the refusal).

Projects / Shop website > Messages
Sent         Channel   About              To            Status       
21 Dec 10:02 Email     Payment reminder   a@b.com       Delivered    [ Resend ]
20 Dec 09:00 Email     Payment received   a@b.com       Failed       [ Resend ]

Billing > Settings
┌ Payment reminders ─────────────────────────────────────────────┐
│ Send reminders automatically                              [ ]  │
│   Bills a waiting bank transfer or the balance will pay are    │
│   left out.                                                    │
│ Remind every (days) [ 3 ]     Days before the due date [ 3 ]   │
│                                                     [ Save ]   │
└────────────────────────────────────────────────────────────────┘
```

### Rules as built

- **One mail lists all the client's bills still to pay**: instalments of projects that are not on
  hold, overdue or due within "days before" (setting, default 3), with tax worked out as a
  payment would, oldest due first, across projects and currencies. Bills with no due day are left
  out, and so are bills a waiting bank transfer would pay. A reminder sent by hand always lists
  the bill it was sent for, even if it is due later, undated or on hold.
- The list is worked out when the mail is written, so a bill paid in between is left out, and
  nothing is sent when nothing is left. Each mail is in the recipient's language with dates and
  amounts as in that language (template `payment_reminder`, en, hi, ar).
- Recipients: the client's owners and admins with a checked address (as for project mail).
  None: `no_recipient` (409) for a reminder by hand; the daily run skips the client.
- **By hand** (Billing: Owner, Finance): `POST /api/v1/admin/projects/{pid}/instalments/{ipid}/remind`.
  At most one reminder by hand per client in 12 hours, whoever sends it (`too_many_attempts`,
  429). `already_paid` for a paid bill; `transfer_pending` when a waiting transfer would pay it.
  Writes a `payment_due` notice on that project (the client's bell: "X for P is due on D"; the
  admin Messages tab), audit `reminder_sent` (target `<project>; <bill>; N bill(s)`).
- **Automatic**: the daily schedule starts job `billing.reminders` after auto-pay. While on, each
  client with something to list gets one reminder unless it had one (by hand or automatic) in the
  last N days ("every N days", 1 to 60, default 3; two hours of slack so a daily run a little
  earlier still counts as a day). It also leaves out bills auto-pay will pay from the balance on
  their due day: bills due today or later, not held, in a project not on hold, while the balance
  in the bill's own currency covers them oldest first and project auto-pay is on. Overdue bills
  stay listed (the balance was short, or they are held). One `payment_due` notice per project,
  on its oldest listed bill; audit `reminder_sent` with no staff name (`automatic; N bill(s)`).
- Settings `GET|PUT /api/v1/admin/billing/reminders` `{on, everyDays, daysBefore}`, Billing
  permission (Owner and Finance), audited as `settings_updated` (`reminders on, every 3 days, 3
  days before`). Columns on `billing_settings`; table `payment_reminders` (append only), notice
  columns `due_on` and `reminder_id` (migration `m20261221_000020_payment_reminders`).
- One job per reminder and person (`mail.payment_reminder`, key `payment-reminder:<reminder
  pid>:<user pid>`), carrying only public ids.

### Resending project mail (rule 9)

- The admin Messages tab now shows, for each notice, whether mail was written for it and what
  became of it, read from its mail jobs: Delivered (all sent), Failed (one failed after its last
  attempt), Sending (waiting), or Panel only (no mail written, for example nobody had a checked
  address). SMS is still not built.
- `POST /api/v1/admin/projects/{pid}/messages/{notice pid}/resend` (Billing) sends the mail of
  that notice again to the client's owners and admins as they are now: project mail is written
  again from the records, a reminder lists what is still due now, a rejected transfer repeats its
  reason. Once per message in 10 minutes (`too_many_attempts`); `no_recipient` when nobody can
  be mailed. Audit `message_resent` (target `<project>; <kind>; <notice pid>`).

### Decisions the owner can change

1. Automatic reminders start **off**; every 3 days; bills due within 3 days and all overdue ones.
2. One reminder by hand per client in 12 hours; one resend per message in 10 minutes.
3. A reminder by hand lists all the client's due bills, not only the chosen one (the old rule).
4. Bills the balance will pay on their due day are left out of automatic reminders, not of
   reminders sent by hand.
5. Bills with no due day are not reminded automatically.
6. Only the balance in the bill's own currency counts when leaving bills out (a converted
   balance may still pay a US dollar bill; the client then gets a reminder anyway).

## Receipts and the payment report (built 21 Dec 2026 without approval, owner reviews later)

Old rule kept: the client gets a receipt for each payment (legacy mailed a receipt PDF). It is a
receipt for money received, **not a tax invoice**; the tax lines are printed as a marked sample
until the CA decides (see "To confirm before invoices are built").

### Screens

```
Panel > Payments                                              [ Download CSV ]
┌ Show ──────────────────────────────────────────────────────────────────────┐
│ From [ 2026-12-01 ]   To [ 2026-12-31 ]   Project [ All projects and ... v]│
└────────────────────────────────────────────────────────────────────────────┘
┌ Payments ──────────────────────────────────────────────────────────────────┐
│ Date     For                         Receipt         Amount with tax        │
│ 20 Dec   Shop website                ⤓ RCT-00007     ₹11,800                │
│          Bank transfer · UTR 55                                             │
│ 18 Dec   Added to your balance       —               ₹500                   │
│          Razorpay                                                           │
└────────────────────────────────────────────────────────────────────────────┘

Panel > Projects > Shop website (under Payments and Amount changes)
┌ Receipts ── A PDF receipt for each payment. It is not a tax invoice. ┐
│ (the same table, for this project only)                              │
└──────────────────────────────────────────────────────────────────────┘

Admin > Project > Payments > Receipt (dialog)   ... [ Close ] [ Download PDF ]
```

- The Payments page is in the organization menu and the finder, for Owners and Admins only
  (members never see money).

### Rules as built

- **Receipt numbers**: every payment received (not a reversal) gets `RCT-00001`, `RCT-00002`, ...
  from one counter for the company, given by a database trigger when the payment is written, in
  the payment's transaction. A payment that rolls back takes no number, so numbers have no gaps
  and are never reused. Existing payments were numbered in the order they were made (migration
  `m20261221_000030_receipts`; tables `receipts`, append only, and `receipt_counter`). The
  counter row is locked until each payment commits, so payments are written one at a time; at
  our volume that is fine.
- **The PDF** is drawn from the records each time it is asked for, in the house style of the
  quotation (Settings > Company logo, or the legacy logo; company name, address and tax id; the
  client's details as on quotations): number, paid day, project, method in the document's
  language, the reference, one line per bill the payment covered (before tax and its tax), the
  totals, money that went to the balance, what was charged in another currency, "This payment was
  reversed on ..." when it was, and the note that it is not a tax invoice and the tax lines are a
  sample. Every tax label says "(sample)". English, Hindi or Arabic (right to left).
- Panel: `GET /api/v1/organizations/{org}/projects/{pid}/payments/{payment}/receipt`, Owner and
  Admin of that organization only, in the person's language, behind the rate limit (making a PDF
  is costly). Admin: `GET /api/v1/admin/projects/{pid}/payments/{payment}/receipt?lang=en|hi|ar`,
  Billing permission. Both answer the PDF as an attachment (`RCT-00042.pdf`, no-store, no
  script); a reversal or another organization's payment is `not_found`; `pdf_busy` when another
  document is being made.
- **The report**: `GET /api/v1/organizations/{org}/payments?from=YYYY-MM-DD&to=YYYY-MM-DD&project=<pid>`
  (Owner, Admin). Every payment of the organization's projects (reversals as negative rows, a
  reversed payment marked) and the money it added to its balance (gateway and bank transfer
  deposits), newest first. A deposit that paid a project at once shows as that project payment;
  only what it left in the balance shows as "Added to your balance". Staff adjustments and
  refunds are not listed. A project filter leaves money added out. Days are the payment day for
  payments and the day money was added, both in the billing time zone.
- **CSV** is made in the browser from what the page shows: date, what for, receipt, method,
  reference, currency, amount with tax and tax as plain numbers in major units, headers in the
  person's language, with a byte order mark; every field is quoted and a field starting with
  `= + - @` is prefixed with `'` so a spreadsheet does not run it.

### Decisions the owner can change

1. Receipt numbers are `RCT-` and five digits, one series for the whole company, from the first
   payment ever made.
2. Only project payments get receipts; money added to the balance does not (a receipt voucher
   for advances waits for the CA).
3. Receipts are made on demand, not stored or mailed; the payment-received mail points to the
   panel.
4. Staff download a receipt in the admin's own language; the client in their own.

## To confirm before invoices are built

- A chartered accountant should confirm GST on services to customers outside India, which is
  normally zero rated as an export.
- The KYC provider; an Aadhaar number is never stored.

## Backend security requirements (from review, 2026-12-13)

- The server accepts a part payment only if it is above zero and within the unpaid balance less
  money awaiting approval, checked under a row lock.
- Bank transfer approval records the amount actually received, is idempotent and flags a reused
  reference. Changing bank details needs an authenticator code and is logged and emailed.
- Lowering a total by refund or credit needs its own permission and audit entry.
- The payment, webhook and rich text rules in `hosting.md` apply here too.

## Project mail to the client (built 21 Dec 2026)

Lead's defaults, no new screen; the user can change any of them.

- Recipients: the client organization's owners and admins whose address is checked. Plain
  members get nothing, as they see no money. A suspended client still gets money mail.
- Mail goes for: a new project (name, total, the instalments as they stand when the mail is
  written, the part not scheduled yet, and a line that amounts are before tax when the
  project has a rate), an amount change (old total to new total), a payment received
  (recorded by staff, paid from the balance by auto-pay, or a gateway deposit that auto-pay
  spends) and a payment reversed (amount and method; the reason is not sent). Adding,
  editing, splitting or releasing an instalment sends nothing and writes no notice (if
  auto-pay then pays a bill from the balance, that payment is mailed as received).
- A new project now writes a `project_created` notice too; the panel's bell shows it in
  every language, and the admin Messages tab lists it.
- No opt-out and no PDF attached. The mail says the details are in the panel and links to
  the project there (`<panel URL>/o/<organization pid>/projects/<project pid>`); no row id
  appears anywhere.
- Each mail is in the recipient's language (`users.language`: English, Hindi or Arabic;
  Arabic right to left), with dates written as in that language and amounts with their
  currency sign or code and digit groups. The project of a store order is named "Store order
  SO-00001" in that language (`store.md`). Payment methods are named in that language;
  Razorpay, Cashfree and UPI keep their names. Every value people typed (names, project
  and instalment titles) is escaped in the HTML part.
- Sent from the Billing purpose's sender. When that sender is switched off, nothing is sent
  and the job ends as done.
- One job per notice and person (`mail.project_notice`, key
  `project-notice:<notice pid>:<user pid>`), written with the notice in the same
  transaction and sent after commit. The job carries only the two public ids. When it runs
  it checks again that the person is still an owner or admin with a checked address, so a
  person removed or demoted in between gets nothing. A repeated run sends nothing more; a
  missed hand-over is sent by the sweep.

Rule 9 was built later on 21 Dec 2026: see "Resending project mail" under "Payment reminders".
