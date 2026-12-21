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

## 2. Platform settings (admin Settings > General and Sign-in methods)

Legacy: one `settings` row edited in `Admin:1808-2157` and `2617-2648` (maintenance with
admins bypassing it, social links, Turnstile on the login form only when "required"). Its
stored secrets were sent back to the settings page (security hole 14); here they never are.

All changes are Owner only (`manage_settings`) and written to the audit log as
`settings_updated` with what changed (`maintenance: on`, `social links: added x`,
`bot check`, ...). The bot check's keys also need a fresh authenticator code, as the other
key settings do.

### Maintenance mode

```
┌ Maintenance mode ─────────────────────────────────┐
│ (●) Show the maintenance page                     │
│ English | हिन्दी | العربية                          │
│ Heading visitors see  [We will be back shortly  ] │
│ Message               [Arknox is being updated… ] │
│                                          [Save]   │
└───────────────────────────────────────────────────┘
```

- Text per language: heading (120 characters) and message (500), plain text, no `<` or `>`.
  English is required; a language left empty shows the English text. (Decision: plain text,
  not rich text, so nothing from staff is ever rendered as HTML in the panel.)
- Turning it on asks for confirmation first (as before).
- While on, the API answers `503 maintenance` on client routes: organizations, billing,
  quotation links and the API-key routes. Sign-in and the account routes (`/api/v1/auth/*`),
  the status itself, staff routes (`/api/v1/admin/*`), internal job calls and payment
  webhooks stay open, so money that is already moving is still recorded.
- Each server instance remembers the switch for 5 seconds; the instance that saved it
  forgets at once.
- The panel reads the status before anything else and, while on, shows a full-page notice
  in the panel's language with **Try again**; a `maintenance` answer from any call switches
  to it. Staff and the admin are unaffected.

### Social links

- Platforms: Facebook, Instagram, X, LinkedIn, YouTube, GitHub, WhatsApp. The address must be
  `https://` with a host, at most 300 characters, with no spaces, quotes or angle brackets.
- Each link can be shown or hidden. Only shown links are public, oldest first.
- The website footer (and the organization's `sameAs` in the page data) reads them when the
  site is built from `ARKNOX_API_URL`; with no address, an error or a timeout (5 s) it uses
  the links kept in `apps/web/src/data/site.ts`, so a build never fails. A malformed link from
  the API is dropped. A change shows on the website after its next build. English URLs are
  unchanged.

### Bot check (Cloudflare Turnstile)

- The admin keeps a "required" switch, the site key (public) and the secret key. The secret
  is stored encrypted with the staff keys (context `platform_settings:bot_check_secret`) and
  is shown only as "set, changed on …". The card says **Configured** or **Not configured**.
- It is active only when required **and** both keys are set and readable. Then sign-up,
  sign-in and forgot-password need a Turnstile token in the `cf-turnstile-response` header;
  the API checks it with Cloudflare (`settings.turnstile_verify_url`, with the client's
  address) and answers `400 bot_check_failed` for a missing, refused or uncheckable token
  (Cloudflare unreachable fails closed). When not active, nothing changes.
- The panel draws the Turnstile widget on those three forms only while active, loading
  Cloudflare's script only then, in the panel's language; each sending gets a fresh widget.
- The website's contact form opens WhatsApp and does not post to the API, so it has no check.
- Tests use a local stand-in for Cloudflare; no real key is in the repository.

### API

| Method | Path | Notes |
| :--- | :--- | :--- |
| GET | `/api/v1/platform?lang=hi` | Public. `{ maintenance: { on, title?, message? }, links: [{ platform, url }], bot_check: { site_key } \| null }`, cached 30 s |
| GET | `/api/v1/admin/settings/platform` | `{ maintenance: { on, texts }, links: [{ pid, platform, url, active }], botCheck: { required, siteKey, secretKey: { set, updatedAt }, configured } }` |
| PUT | `/api/v1/admin/settings/maintenance` | `{ on, texts: { en: { title, message }, hi?, ar? } }` |
| POST | `/api/v1/admin/settings/social-links` | `{ platform, url, active }` → `{ pid }` |
| PUT / DELETE | `/api/v1/admin/settings/social-links/{pid}` | |
| PUT | `/api/v1/admin/settings/bot-check` | `{ required, siteKey, secretKey?, code }`; required needs both keys |

## 3. Birthday mail

Legacy: `master_cron` sent birthday wishes daily (`controllers/Cron.php:204-301`) from a
required date of birth in the client profile.

### Flow

Account > Profile, below the details, a separate small form:

```
🎂 Birthday (optional)
[ Month ▾        ] [ Day ▾ ] [ Year (optional) ]
Only used to send you a short wish on the day. The year is never needed.
(●) Email me a birthday wish
[Save]  Remove birthday
```

### Rules (decisions)

- Never required. Month and day together; the year is optional (1900 to this year, and the
  date must exist, so 29 February needs a leap year when a year is given). No future dates.
- Stored on the user row only: `birth_month`, `birth_day`, `birth_year`, and
  `birthday_mail` (on by default, the opt-out switch). Nothing is kept about which wishes
  were sent beyond the job rows, which go after 90 days with the usual clean-up.
- The daily run (`POST /internal/schedules/daily`, or `cargo loco task jobs schedule:daily`)
  starts `birthdays`, which queues one `mail.birthday` job per person whose birthday is
  today in the company's time zone (the billing day), with a checked address and wishes on.
  29 February birthdays are wished on 28 February in other years.
- Once a year: each job's key is `mail.birthday:<user pid>:<year>`, so a repeated run or job
  sends nothing more. The job checks again that the day, the address and the switch still
  allow it.
- The wish is in the account's language (en, hi, ar), names the person, and links to the
  profile to turn wishes off. It goes as **general** mail, so it is sent only while a sender
  for general mail is on (or no senders are set up, in development).
- Deleting the account removes the birthday with it.

### API

| Method | Path | Body | Answer |
| :--- | :--- | :--- | :--- |
| PUT | `/api/v1/auth/current/birthday` | `{ birthday: { month, day, year? } \| null, birthday_mail }` | the current user, or `invalid_birthday` |

`GET /api/v1/auth/current` now also answers `birthday` and `birthday_mail`.
