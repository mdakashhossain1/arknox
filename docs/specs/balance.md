# Balance

Approved by the user, 2026-12-13. A client may deposit money in advance; bills are then paid
from it automatically.

## Rules

- A client organization adds any amount through a gateway or a bank transfer (staff approval).
- One balance per organization and currency. It is kept in the currency the client paid in. A
  US dollar bill is converted at the live rate on the day it is deducted.
- It pays only Arknox bills and cannot be withdrawn. Only staff can refund it.
- Auto-pay is one switch for hosting and one for project instalments, both on by default.
- A hosting month is deducted when its invoice is final (the 1st), an instalment on its due
  date. The client gets an email and a panel notification.
- Money arriving in the balance pays overdue bills at once, oldest first, when auto-pay is on.
- Turning auto-pay on pays overdue bills at once, after a confirmation that shows the amount.
- Project auto-pay skips only projects on hold. A completed project's unpaid instalments are
  still deducted.
- If the balance is short, all of it is used and the rest stays owed. Grace and lock rules do
  not change.
- Extra money on any bill payment goes to the balance. This replaces the "advance" in
  `hosting.md`.
- A reminder goes out before a due date the balance will not cover.
- Owner and Admin of the organization see and use it. Staff see each client's balance and history.

## Layout

```
Balance                                           [ Add money ]
Available balance          | Auto-pay: Hosting [on]  Projects [on]
                           | Next bill: date, estimate
History: date | description | amount | balance after
```

## Bank details card (approved 2026-12-21, built)

While staff show the bank account to clients, the Balance page has a small "Bank details" card,
folded until "Show details". Add money by bank transfer only shows the account; staff add the
money once it arrives. See `projects-billing.md`, "Bank details for the client".

## Backend requirements

- A ledger of immutable entries; the balance is their sum, never edited in place.
- A deduction and its bill payment happen in one transaction, at most once per bill, and the
  balance never goes below zero.
- Staff refunds and adjustments need a reason and an authenticator code, and are audited.

From the security review, 2026-12-13:

- Deposits are credited only by a signature-verified webhook or a staff approval, once per
  gateway payment. A bank reference is unique across deposits, hosting and project transfers.
- The client never sends the amount to deduct, currency, rate, tax or resulting balance.
  Amounts have an integer minimum and maximum, and currencies come from an allow-list.
- Lock per organization and currency. One successful payment per bill across balance, gateway
  and transfer; excess goes to the balance. A bill with a pending transfer is not auto-deducted.
- Rates come from the server with a maximum age and fail closed. Credited amounts round down.
- Gateway refunds, chargebacks and wrong approvals are reversed by new entries that reopen the
  bills they paid. The bill is owed again and the balance does not go below zero (decided by
  the user). A later payment that brought its own money, through a gateway or an approved bank
  transfer, spent none of it and is left alone.
- Every endpoint checks the role. Clients never see staff names or internal reasons, and money
  events in activity logs are filtered by role.
- Authenticator codes are single-use and rate-limited. Audit entries carry amount, currency and
  balance before and after, including auto-pay changes.

## To confirm before launch

- CA: GST on advances (receipt voucher) and the treatment of foreign deposits.
- CA: that a balance usable only for our own bills stays outside RBI prepaid instrument rules.
