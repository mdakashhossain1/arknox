# Account extras

Legacy account features rebuilt for the panel and admin: deleting one's own account, platform
settings (maintenance, social links, bot check), birthday mail, Google sign-in, and phone
verification by SMS.

Built 21 Dec 2026 without approval, owner reviews later. Every default below is a decision
the owner can change.

## Sign-up, sign-in and account mail (23 Dec 2026)

### Email check

`POST /api/v1/auth/verify` with `{ token, password? }`. The link in the welcome mail still opens
the panel at `/verify-email#<token>`.

- The link proves the mailbox; a session or the password proves the person who opened the
  account. Both are needed, because an account can be opened with somebody else's address.
- `200` when the request comes with that account's session or the right password, and for an
  account whose address is already checked (then nothing changes).
- `409 sign_in_needed`: the link is good, but there is neither. The panel asks for the password
  or offers "Forgot password?"; a reset proves the address too.
- `400 wrong_password`; it counts with the sign-in passwords.
- `400 invalid_verification_token`: unknown, replaced, or older than 48 hours.
- The address and the claim of a client waiting for it (`sales-backend.md`, "Claiming") are
  written in one transaction.

### Limits per person

- Sign-in: after 10 wrong passwords in 15 minutes even the right one gets the usual "invalid
  credentials" answer. A password reset or change starts the count again, so a person who is
  shut out gets in with "Forgot password". An address (for IPv6 its /64 network) the person
  signed in from in the last 90 days has a count of its own: only the wrong passwords from there
  count there, also 10 in 15 minutes. Anywhere else all of the account's count together.
- Reset and email check mails (`forgot`, `resend-verification-mail` and the signed-in
  `verification`): at most one a minute and five an hour of each. Once the last reset link has
  ended (30 minutes) another can be asked for in the same hour, up to ten. Mails that failed do
  not count for the hour. The answer is always the same
  `200`; when nothing is sent, the last link keeps working. `resend-verification-mail` takes the
  bot check like `forgot`.
- Changes to organizations and API keys are rate limited per address. A person owns at most 20
  organizations (`409 too_many_organizations`); an organization has at most 50 live keys
  (`409 too_many_keys`).

### Rules

- Client passwords have 10 to 128 characters and may not be easy to guess from common
  passwords, the person's name or address, also at a reset.
- Reset (30 minutes) and email check links: the token is made when the mail is written and only
  its hash is stored.
- A session is tied to the password it was opened with, so it ends with that password.
- Sign-in, sign-up and the mail forms answer in no less than half a second, so the time tells
  nothing about an address.
- Sign-up answers `400 invalid_email` for a malformed address; an address that already has an
  account gets the same answer as a new one.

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
   and the dialog says so; closing it in any way goes to the sign-in page. While the server
   deletes, the dialog cannot be closed.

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
    over or remove them first, on the organization's Members page
    (`organization-members.md`);
  - the person is the **only member** of an organization whose **balance holds money** in
    any currency: use it or ask for a refund first. Money is never lost by a deletion.
  - the person is the **only member** of an organization with a **bank transfer waiting for
    staff** (for the balance or a project): wait until staff approve or reject it (added
    23 Dec 2026, reason `transfer`).
- **What goes**: the user row (name, email, password hash, phone, language), the profile
  photo (row and bytes), memberships, open codes, every session.
- **Organizations the person alone belonged to**: deleted when nothing else refers to them
  (a fresh sign-up organization); otherwise (bills, payments, quotations, a client profile)
  kept without members for staff, with all API keys revoked. In organizations with other
  members, their API keys stay: keys belong to the organization.
- **What stays**: payment, balance, quotation and audit records. They name the account only by
  its random public id, which now points to nothing (also where staff sent the account a mail).
  They keep the organization's name, which can be the person's own name, and its billing
  details; the Account page and the confirmation mail say so.
  Store orders and downloads keep no name of the client who made them (staff see the account's
  name while it exists); a name kept by an older row, and the address a download came from, are
  blanked with the account. The audit log keeps the event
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
| GET | `/api/v1/auth/account/deletion` | | `{ blockers: [{ organization (pid), name, reason: members \| balance \| transfer }], email (masked) }` |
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
  sign-in, forgot-password and resending the email check need a Turnstile token in the `cf-turnstile-response` header;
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
- The daily run (`POST /internal/schedules/daily`, or `cargo run -- task jobs schedule:daily`)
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

## 4. Google sign-in for clients

> Generalised: GitHub, Claude and ChatGPT use the same flow, table and routes (`/api/v1/auth/{provider}/...`).
> The current rules, API and owner steps are in `docs/specs/oauth-providers.md`; the text below
> is the original Google design.

Legacy: `GoogleLogin.php` signed clients in with Google OAuth; client id and secret sat in
the settings row and were sent back to the page. Staff never use Google (they keep email,
password and authenticator).

### Flow

```
Sign in / Create account
┌───────────────────────────────┐
│ [G  Continue with Google    ] │   (only while Google sign-in is configured)
│ ───────────── or ──────────── │
│ Email     [               ]   │
│ Password  [               ]   │
└───────────────────────────────┘
```

1. **Continue with Google** is a page visit to `/api/v1/auth/google/start?intent=sign_in|sign_up&lang=..`.
   The API keeps a fresh `state`, PKCE `code_verifier` and `nonce` in the server-side session
   and sends the person to Google (scopes `openid email profile`, S256 challenge,
   `prompt=select_account`).
2. Google calls back `/api/v1/auth/google/callback`. The attempt is used up at once. The
   state must match (10 minutes at most). The code is traded at Google's token endpoint with
   the verifier and the client secret, and the **ID token is checked here**: RS256 signature
   against Google's published keys (cached 1 hour, refetched for an unknown key at most every
   5 minutes), issuer Google, audience (and `azp`) our client id, expiry and issue time with
   60 seconds' leeway, the attempt's nonce, a well-formed `sub`.
3. Then:
   - a Google account already linked (by `sub`) signs in to its account;
   - otherwise Google must say the address is verified (else `unverified_email`);
   - an Arknox account with that address and a **checked** address goes to
     **Connect Google to your account** (`/login/google`): the person enters that account's
     password once (counted with the other password checks), and the Google account is linked;
   - an Arknox account with that address that was **never checked** is not linked
     (`account_unverified`): someone else may have signed up with it; its owner checks it or
     resets the password first;
   - no account: from **Create account** a new account opens, already checked, named from
     Google (or the address), in the panel's language, with its own organization, and a
     staff-added client with that billing address is claimed as at sign-up; from **Sign in**
     the person is sent to **Create account** with a note (so the terms line is seen).
4. Problems land back on the page they came from with `google_error=` `unavailable`,
   `cancelled`, `failed`, `unverified_email` or `account_unverified`, said in words.

### Rules (decisions)

- Off unless an Owner turns it on in **Settings > Sign-in methods** with a client id and
  secret (and a fresh authenticator code). The secret is stored encrypted with the staff
  keys, never returned; the card says **Configured / Not configured** and shows the
  redirect URI to register in Google: `<PANEL_URL>/api/v1/auth/google/callback`. (Decision:
  the admin screen is the only place to set it; there is no environment variable for it.)
- Only Google's `sub` is stored (now `oauth_identities` with `provider = 'google'`: account, `sub`, created, last used); no
  Google address, picture or token is kept.
- An account opened with Google has a random password nobody knows. Actions that ask for the
  password (changing it, deleting the account) need one set with **Forgot password** first.
- Linking and signing in are in the audit log (now `oauth_linked`, `oauth_signed_in`, `oauth_registered`; older rows read `google_linked`).
- The button uses the Hugeicons Google mark, per our icon rule; Google's own branding rules
  for the button may need a look before launch.
- Removing a link is built on the Account page, allowed while another way to sign in remains (see `oauth-providers.md`).

### API

| Method | Path | Notes |
| :--- | :--- | :--- |
| GET | `/api/v1/auth/google/start?intent=&lang=` | redirect to Google, or back with `google_error=unavailable` |
| GET | `/api/v1/auth/google/callback` | redirect to `/`, `/login/google`, `/register?google=no_account` or back with `google_error` |
| GET | `/api/v1/auth/google/link` | `{ email }` (masked) of the waiting link, or `404` |
| POST | `/api/v1/auth/google/link` | `{ password }` → the signed-in user, or `invalid_current_password`, `too_many_attempts`, `link_unavailable` |
| PUT | `/api/v1/admin/settings/google` | `{ on, clientId, clientSecret?, code }` |

`GET /api/v1/platform` answers `google: true` while it is configured.

### For the owner

Create an OAuth client (type *Web application*) in Google Cloud Console, add the redirect URI
above, and enter the client id and secret in Settings > Sign-in methods. Until then the
button does not show.

## 5. SMS and phone verification

Legacy: `libraries/Sms_lib.php` sent SMS through one provider, and `SmsTest` / `SmsExample`
let anyone send SMS without signing in (security hole 1). Neither is carried over.

### SMS interface

- `crate::sms`: one `Provider` trait (send one message to an E.164 number), one adapter per
  provider, and a `REGISTRY` entry per adapter (key, name, settings fields, whether it may run
  in production). Callers never branch on the provider.
- **No real provider is chosen** (the owner decides later; it must work worldwide, not only in
  India). The only adapter now is `log`, which writes the message to the log and keeps it for
  tests instead of sending it. It is refused in production, because it would log codes.
- Turned on with `settings.sms.driver` (for example `log` in development). Empty: SMS is off,
  and everything that needs it is hidden (`GET /api/v1/platform` answers
  `phone_verification: false`, the routes answer `404`).
- Phone sign-in is not built (not asked for).

### Phone verification

```
Phone  [IN +91 ▾] [98765 43210        ]
Used only to reach you.
[📱 Verify number]            or       [✓ Verified]
```

- Shown under the saved profile number while SMS is on. The dialog texts a code
  (**Text me a code**), then takes the 6 digits (**Verify**), with **Send another code**.
- Codes are the same `account_codes` as for deleting the account (keyed hash, 10 minutes,
  5 guesses, 3 an hour, a new code ends the old one), with the number they went to kept as
  `target`. A code proves only that number: if the number changed after it was sent, it is
  refused, and a code waiting to be texted to an old number is not sent.
- The text is in the account's language (en, hi, ar) and says not to share the code.
- `users.phone_verified_at` is set when the code is right (audit `phone_verified`). Saving a
  different number clears it and ends open phone codes; saving the same number keeps it.
- The routes sit behind their own per-address rate limit.

### API

| Method | Path | Body | Answer |
| :--- | :--- | :--- | :--- |
| POST | `/api/v1/auth/current/phone/code` | | `{ phone }` (masked), or `404`, `phone_missing`, `phone_verified`, `too_many_attempts` |
| POST | `/api/v1/auth/current/phone/verify` | `{ code }` | the current user (`phone_verified: true`), or `404`, `invalid_code`, `too_many_attempts` |

`GET /api/v1/auth/current` now also answers `phone_verified`.
