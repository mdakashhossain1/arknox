# Account extras

Legacy account features rebuilt for the panel and admin: deleting one's own account, platform
settings (maintenance, social links, bot check), birthday mail, Google sign-in, and phone
verification by SMS.

Built 21 Dec 2026 without approval, owner reviews later. Every default below is a decision
the owner can change.

## 1. Delete my own account (panel, Account)

Legacy: staff deleted users from the admin (`Admin:31-228`); clients could not delete
themselves. The new API had only a server task, `user:delete`.

### Flow

1. Account page, last section **Delete account**: what goes, what stays, and a
   **Delete my account** button.
2. The dialog reads `GET /api/v1/auth/account/deletion`. If an organization keeps the account,
   it names each one and why, and offers nothing else.
3. Otherwise it says where the code will go and offers **Email me a code**
   (`POST /api/v1/auth/account/deletion/code`).
4. The person enters the 6-digit code and their current password and presses **Delete
   account for good** (`POST /api/v1/auth/account/deletion/confirm`).
5. The account is deleted, every session ends, a confirmation mail goes to the old address,
   and the dialog says so; **Close** goes to the sign-in page.

```
┌ Delete your account? ─────────────────────────────┐
│ This cannot be undone. You will be signed out     │
│ everywhere.                                       │
│                                                   │
│ ✉ We sent a code to a***@example.com. It works    │
│   for 10 minutes.                                 │
│ Code from the email                               │
│ [ ][ ][ ] — [ ][ ][ ]                             │
│ Send another code                                 │
│ Current password  [••••••••••          ] (eye)    │
│                                                   │
│                [Cancel]  [Delete account for good]│
└───────────────────────────────────────────────────┘
```

### Rules (decisions)

- **Two proofs**: the current password and a one-time code mailed to the account address.
  Wrong passwords count toward the existing limit for password checks (5 in 15 minutes).
- **Codes** (`account_codes`): 6 digits, made only when the mail is written, kept as a keyed
  hash (the staff keyring, as quotation codes are). Valid 10 minutes, 5 guesses, 3 codes an
  hour per person and purpose; a new code ends the older one. The routes also sit behind the
  per-address rate limit (`too_many_attempts`).
- **Blockers** (answer `409 account_blocked`):
  - the person is the **only owner** of an organization that **has other members**: hand it
    over or remove them first (there is no member screen yet, so the panel asks them to
    contact support);
  - the person is the **only member** of an organization whose **balance holds money** in
    any currency: use it or ask for a refund first. Money is never lost by a deletion.
- **What goes**: the user row (name, email, password hash, phone, language), the profile
  photo (row and bytes), memberships, open codes, every session.
- **Organizations the person alone belonged to**: deleted when nothing else refers to them
  (a fresh sign-up organization); otherwise (bills, payments, quotations, a client profile)
  kept without members for staff, with all API keys revoked. In organizations with other
  members, their API keys stay: keys belong to the organization.
- **What stays**: payment, balance, quotation and audit records. They name the account only by
  its random public id, which now points to nothing; the audit log keeps the event
  `account.deleted` (shown to staff as "Deleted their own account") and the address it came
  from.
- **Same email again**: the address is free at once. A staff-added client with that billing
  email and no members is claimed again by a verified sign-up, as before.
- **Confirmation mail**: sent straight after the deletion (no job can name an account that is
  gone); a failure is logged and does not undo the deletion.
- **Server task** `user:delete` now uses the same deletion (without the mail) and refuses
  while a blocker stands.

### API

| Method | Path | Body | Answer |
| :--- | :--- | :--- | :--- |
| GET | `/api/v1/auth/account/deletion` | | `{ blockers: [{ organization (pid), name, reason: members \| balance }], email (masked) }` |
| POST | `/api/v1/auth/account/deletion/code` | | `{ email }`, or `account_blocked`, `too_many_attempts` |
| POST | `/api/v1/auth/account/deletion/confirm` | `{ password, code }` | `{}` and a cleared session, or `account_blocked`, `invalid_current_password`, `invalid_code`, `too_many_attempts` |
