# Monthly services (SEO service)

Status: built 21 Dec 2026 without approval; the owner reviews later. Every default below is
a decision the owner can change.

Legacy rules: `admin-legacy.md` ("Monthly SEO service", "Emails, cron and third parties"),
`controllers/SeoServices.php`, `models/Seo_model.php`, `controllers/Cron.php`.

## Rules kept from the old system

- A service bills a client a fixed monthly amount, stored without tax.
- The billing day is the start day, capped at 28. A bill is due 7 days after it is made.
- One bill per service per month, whatever happens.
- Status: active, paused (old `hold`), ended (old `success`, "stopped").
- A new amount applies to coming months; it may also re-price the open bill while nothing of
  it is paid.
- A service with a paid bill is never deleted, only ended.
- Each new bill is mailed with a pay link.

## What is new

- A service is not a second money system. Each month's bill is an instalment of one project
  the service owns (made with its first bill). So a bill is paid exactly like any other:
  auto-pay from the balance, Razorpay (test mode only for now), a reported bank transfer, or
  a payment staff record. Receipts, reminders, reversals and notices all come with it.
- The daily job (`billing.services`, before `billing.autopay`) bills every month that is due,
  including months a missed run skipped (the old cron lost them). `service_bills` has a unique
  (service, month) key, so a repeat never bills twice.
- A paused service's billing days are skipped, not billed later.
- The bill mail goes to the client organization's owners and admins with a checked address,
  in each person's language (en, hi, ar), with the amount with tax, the month, the due date and
  a link to the project page in the panel (public ids only).
- Every change is in the audit log: `service_created`, `service_updated`,
  `service_status_changed`, `service_deleted`, `service_billed`.

## Flow

Staff (Billing permission): Projects > Monthly services > New service: client, name,
currency, monthly amount, start date, billing day (default: the start day, capped at 28).
A start up to 31 days back is allowed (it bills that month now); up to a year ahead.
The service page shows its bills; a bill opens its project, where payments are recorded.
Actions: Edit (name, amount, billing day, "also change the open bill"), Pause/Resume, End,
Delete (only before the first bill).

Client (Owner/Admin): Services page in the panel lists each service, its monthly amount
with tax, the next bill date and the bills. "Pay" opens the bill's project, which already
has online payment, bank transfer and receipts.

## Text wireframes

Admin, list (a tab on Projects):

```
Projects   [ Projects ] [ Monthly services ]                      [ New service ]
Status [ All v ]
Service        Client        Monthly      Day  Next bill   Owed       Status
Monthly SEO    Asha Studio   ₹10,000.00   5    5 Jan 2027  ₹11,800    Active
```

Admin, service page:

```
Monthly services / Monthly SEO          Asha Studio     [Edit] [Pause] [End] [...Delete]
Monthly ₹10,000.00 (+ tax sample 18%)   Billing day 5   Next bill 5 Jan 2027   Owed ₹11,800
Bills
Month          Billed on    Due          Amount (with tax)   Paid       Status
December 2026  5 Dec 2026   12 Dec 2026  ₹11,800.00          ₹0.00      Open    [Open project]
```

Panel, Services:

```
Services
+-- Monthly SEO ------------------------------------------- Active --+
| ₹11,800.00 a month with tax · billed on day 5 · next 5 Jan 2027     |
| December 2026   due 12 Dec 2026   ₹11,800.00   Open   [ Pay ]       |
| November 2026   due 12 Nov 2026   ₹11,800.00   Paid                 |
+---------------------------------------------------------------------+
```

## Decisions (defaults the owner can change)

1. Bills live in a project named after the service, so they appear among Ongoing projects too.
2. Due days: 7 (legacy). Not editable in the UI yet.
3. Start date window: 31 days back to 366 days ahead.
4. A service created with a start in the current month on or before today bills at once.
5. Tax: the project's tax rate comes from the billing settings (a sample until the CA
   decides). Amounts are stored before tax.
6. Delete is allowed only before the first bill (stricter than legacy, which allowed it
   while no month was paid), since a bill is a real instalment with notices.
7. Amount limit: the platform's general money limit, not the old 10,00,000 INR cap.
8. Ending a service does not close its project; open bills stay owed. Its project can be marked
   completed only once the service has ended (`service_project`), since a completed project takes
   no online payment.

## Bill names (23 Dec 2026)

A month's bill is stored as an instalment titled with the service's name and the month in a
language-neutral form (`Monthly SEO 2026-12`). People never read that form: the API gives
`period` (`2026-12`) next to the title of every service bill (panel and admin instalments,
Billing > Due, transfer parts and Approvals as `instalmentPeriod`), and the panel, the admin,
the mails (new project, payment reminder) and the receipt PDF write the month out in the
reader's language (`Monthly SEO December 2026`, Hindi and Arabic month names). A bill staff
renamed is shown as they typed it. Balance history lines keep the text written when the money
moved, and give `billPeriod` (`2026-12`) next to it when the line pays or reverses one month's
bill, so the apps write that month out too. The amount change that made room for a month's bill
gives `billPeriod` as well, and the apps say "Bill for December 2026" in the reader's language
instead of its stored reason.

## API

Staff, `/api/v1/admin/services` (Billing permission):

- `GET /?client=<pid>&status=<active|paused|ended>`; `POST /` (Idempotency-Key)
- `GET /{pid}`, `PATCH /{pid}`, `DELETE /{pid}`; `POST /{pid}/status`

Client: `GET /api/v1/organizations/{pid}/services` (Owner/Admin).

Error codes: `invalid_name`, `invalid_amount`, `invalid_currency`, `invalid_date`,
`invalid_request`, `not_found`, `idempotency_mismatch`, `already_paid`, `service_ended`,
`service_billed`, and `service_project` when staff complete the project of a running service.
