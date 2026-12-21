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

Approved by the user on 2026-12-21. The client sees where to pay by bank transfer; reporting a
transfer (a reference or a screenshot for staff to approve) is not built.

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
  currency sign or code and digit groups. Payment methods are named in that language;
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

Still open: the admin Messages tab lists the notices, not each mail's delivery result, and
cannot resend a mail yet (rule 9 above).
