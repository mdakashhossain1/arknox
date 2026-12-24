# Staff sign in and 2FA: technical design

Status: build steps 1 to 6 (the API) are built, 2026-12-13; step 7 (`apps/admin`) and step 8
(deploy) are not covered by that. Items marked **Decision Dn** need the
user; see the last section. Screens are in `admin-wireframe.md`; the data contract is
`arknox-platform/apps/admin/src/data/types.ts`.

## Recommendation

Build staff auth inside the existing API, with its own tables and `/api/v1/admin` routes.
Reuse Loco's database session cookie, `loco_rs::hash`, `tower_governor`, the Loco mailer,
queue and tasks, and `audit_logs`. Serve the API from the admin origin (`/api/*`, proxied),
as the panel already does, so there is no CORS. Add `totp-rs`, `chacha20poly1305`, `hmac`
and `zxcvbn`.

## Core or service

All of this is platform core: staff accounts, sessions, 2FA, permissions, step-up and the
audit log. A service only:

- protects each admin route with `require(Permission::X)`,
- calls `step_up(staff, code)` for sensitive actions,
- writes `audit::record(...)` in the same transaction as its change.

It never reads the staff tables. To deploy a service alone later, core adds one internal
endpoint that answers "which staff member and role is this session" and accepts audit
entries. Do not build it now.

## Code layout (in `apps/api/src`)

| Path | Holds |
| :--- | :--- |
| `staff_access.rs` | roles, permissions, session extractor, `require`, `step_up` |
| `controllers/admin/{auth,account,staff,audit}.rs` | routes |
| `models/{staff,staff_sessions,staff_backup_codes}.rs` | queries |
| `secrets.rs` | encrypt, decrypt, keyed hash |
| `tasks/staff_owner.rs`, `mailers/staff.rs` | first Owner and recovery, links by mail |

## Tables

One migration, `..._staff_auth`. Times are `timestamptz` in UTC.

**staff**: `id`, `pid` (uuid, unique), `email` (unique, trimmed, lower case), `name`,
`role` (check: owner, support, finance), `password_hash?`, `password_changed_at?`,
`totp_secret?` (bytea, encrypted), `totp_pending_secret?`, `totp_confirmed_at?`,
`totp_last_step?` (bigint), `failed_password_count`, `password_locked_until?`,
`failed_code_count`, `code_locked_until?`, `link_token_hash?` (unique),
`link_expires_at?`, `invited_at`, `activated_at?`, `disabled_at?`, `last_sign_in_at?`.

Status is derived: `disabled` if `disabled_at`, else `invited` if no `activated_at`, else
`active`. `twoFactor` is `totp_confirmed_at is not null`.

**staff_sessions**: `id`, `pid`, `staff_id` (FK, cascade), `step` (code, setup, ready),
`created_at`, `last_seen_at`, `reauth_until?`, `revoked_at?`.

**staff_backup_codes**: `id`, `staff_id` (FK, cascade), `code_hash` (bytea), `key_id`,
`used_at?`, `created_at`. No `pid`; rows are never referred to from outside.

**audit_logs** (existing), add: `pid` (uuid, unique, default `gen_random_uuid()`, which
fills old rows), `staff_id?`, `target?`, `reason?`, `amount?`, `claimed?` (bigint minor
units), `currency?`. Index `(created_at, pid)` and `(staff_id, created_at)`. Then add a
trigger that rejects `UPDATE`, `DELETE` and `TRUNCATE`.

Also add the new tables to the test truncate hook and regenerate `models/_entities`.
`loco_sessions` belongs to Loco and is not migrated by us.

## Session, cookie, CSRF

- **Origin.** The admin Worker serves the static app and forwards `/api/*` to the API. In
  development, add the panel's Vite proxy to `apps/admin/vite.config.ts`.
- **Cookie.** Loco's: signed, `HttpOnly`, `SameSite=Lax`, `Secure`, `Path=/`, no `Domain`,
  so admin and panel cookies are separate hosts. In production `cookie_name` is
  `__Host-arknox_session`. Never call `remember()`.
  `production.yaml` sets `secure: true`.
- **Session.** The Loco session holds the staff `pid` as user id and the `staff_sessions`
  pid. The extractor loads that row and the staff row on every request. A customer session
  finds no staff row, and the reverse.
- **Lifetime.** `ready`: 30 minutes idle, 8 hours maximum. `code` and `setup`: 10 minutes,
  no sliding. Loco's global 24 hour TTL is only an outer bound.
  `expiresAt = min(last_seen_at + 30 min, created_at + 8 h)`, in epoch milliseconds.
- **Rotation.** `session.renew()` and a new row after the password and again after the code.
- **Revocation.** Disable, role change, sign-in reset and password change set `revoked_at`
  and call `sign_out_everywhere`.
- **CSRF.** The existing `forgery_protection` in `header` mode. It rejects cross-site and
  same-site (sibling subdomain) writes, so no token is needed. No `GET` changes state.
- Admin responses send `Cache-Control: no-store`.
- **Proxy only.** Cloudflare Access on `admin.arknox.in` does not protect the API if it is
  also reachable another way. The Worker adds a secret header; admin routes without it
  answer 404 (`ADMIN_PROXY_SECRET`, optional in development, required in production).
  At deploy, check that the real client IP reaches the rate limiter through the proxy.

Local note: cookies ignore ports, so on `localhost` signing in to admin replaces the panel
session. Use a second browser profile.

## Passwords

- Argon2id through `loco_rs::hash` (19 MiB, 2 iterations, 1 lane), run in
  `spawn_blocking`. Unknown email still verifies a dummy hash, as in `controllers/auth.rs`.
- 12 to 128 characters (the admin UI already says 12). No composition rules, no forced
  expiry. Reject a `zxcvbn` score under 3, with name, email and "arknox" as context words.
- Changing it needs the current one and revokes the other sessions.

## TOTP

- `totp-rs` 6: SHA-1, 6 digits, 30 seconds, skew 1, 20 random bytes. The admin app already
  draws the QR code from the `otpauth` URI.
- **Replay.** 6.x `check` returns the matched time step. Accept only through
  `UPDATE staff SET totp_last_step = $step WHERE id = $id AND (totp_last_step IS NULL OR
  totp_last_step < $step)`. No row changed means `invalid_code`. This covers sign in, setup
  and step-up, so two sensitive actions need two different codes.
- **Encryption.** XChaCha20-Poly1305 with a random 24 byte nonce. Stored as
  `key_id | nonce | ciphertext`, with staff `pid` and column name as associated data, so a
  value copied to another row does not decrypt.
- **Keys.** `STAFF_SECRET_KEY` (32 bytes, base64) and `STAFF_SECRET_KEY_ID`; optional
  `STAFF_SECRET_KEY_OLD` and `..._OLD_ID` during rotation. Production refuses to start
  without a valid key. Keep it in the host's secret store, never in the database, repo or
  database backups, with one offline copy. Rotate by setting the new key and re-encrypting
  on next use; drop the old key after all secrets and backup codes are replaced. A lost key
  means every staff member enrols again from the server task.
- A new secret is `pending` until a correct code, so moving authenticators cannot lock
  anyone out.

## Backup codes

- 10 codes, `XXXX-XXXX`, Crockford base32 (40 bits). Shown once, at setup or regeneration.
- Stored as HMAC-SHA-256 under a subkey derived from `STAFF_SECRET_KEY`. A database leak
  alone cannot be brute-forced.
- Input is upper-cased, dashes and spaces removed, `O` read as 0 and `I`, `L` as 1.
- Single use (`... SET used_at WHERE used_at IS NULL`). Sign in only, never step-up.
- Regenerating deletes the old set and needs a TOTP code.

## Links, invites, reset, first Owner

A link token is 32 random bytes; only its SHA-256 is stored; 24 hours; single use; a new
one replaces the old.

- **Invite.** Creates the staff row and mails `ADMIN_URL/invite#<token>` (**D4**). Accept
  sets name and password, consumes the token and opens a `setup` session. The person stays
  `invited` until 2FA is confirmed; if they stop here, signing in resumes setup. Resend
  makes a new token and clears any password. Cancel deletes the row.
- **Lost device or password** (**D1**). "Reset sign-in" by another Owner clears password,
  TOTP and backup codes, revokes sessions and mails a new link. A stolen password alone can
  then never enrol a new device. The Owner confirms who is asking outside the app.
- **First Owner and last resort.** `cargo run -- task staff_owner email:you@example.com`
  on the server (the release binary takes the same `task` arguments). With no active Owner
  it creates or resets that person as Owner and prints the link. With an active Owner it
  only resets an existing Owner, and asks for `force:true`. No password on the command
  line, no web sign-up. Written to the audit log. Keep two Owners.
- **Last Owner.** Demoting or disabling locks the active Owner rows (`FOR UPDATE`) first.

## Rate limiting and lockout

- **Per IP:** `rate_limit::apply` on the admin auth routes (current production values: burst
  10, then one per 6 s). Add a `tower_governor` error handler so a 429 returns
  `too_many_attempts` instead of plain text. Counts are in memory, per instance.
- **Per account:** 5 failures lock, counted separately for passwords and for codes (sign-in
  codes, backup codes and step-up share one). Count the attempt with an atomic
  `UPDATE ... RETURNING` before checking it, and reset on success, so parallel requests
  cannot exceed the limit.
- **Password lock:** always 15 minutes.
- **Code lock** (approved 2026-12-13, replaces the flat 15 minutes for codes): 15 minutes,
  then 1 hour, then 24 hours for this and every further lock. `staff.code_lock_level` holds
  the step; only a successful code resets it. The staff member is mailed each time a code
  lock starts, with the time it ends.
- A password sign-in is never answered in less than 500 ms, and attempts on a locked
  account add no audit rows.
- A 429 from the per-IP limit carries `Retry-After`; an account lock does not.
- A locked password step answers `invalid_credentials`, so it does not show which emails
  exist. A locked code step answers `too_many_attempts`.
- Anyone who knows a staff email can lock it. Cloudflare Access reduces this.

## Permissions

`staff_access.rs` holds one `Permission` enum and one `allows(role, permission)` table that
mirrors `apps/admin/src/permissions.ts`; a test keeps them equal. Routes declare it where
they are registered, for example `get(list).layer(require(Permission::ManageStaff))`. The
layer checks proxy header, session, step, expiry, disabled and role, then puts
`CurrentStaff` into the request. `CurrentStaff` comes only from this layer, so a handler
registered without it answers 404. The same layer takes the required step for the 2FA
routes and `ready` with no permission for account routes. Audit scope (`all` or `own`)
comes from the same file.

Signed out, expired, wrong step or missing permission all answer 404 `not_found`.
`view_activity` and `manage_logs` (24 Dec 2026, `activity-log.md`) belong to Owners only.
`owner_only` (403) is only for a rule inside an allowed route, such as Finance approving
more than was claimed.

## Step-up

The code travels in the request body, as the contract already does. The body is read before
access is decided, and every write locks the actor's row and decides access again. There is no "recently
verified" window, except 10 minutes to move an authenticator (`reauth_until`).

Required for: invite, every staff change, replace backup codes, move authenticator, save
bank transfer details, refund or balance adjustment, approving more than claimed, and
(**D2**) saving gateway, mail, Google and bot-check settings. A wrong code is
`invalid_code` and counts toward the code lock.

## Audit log

Append only, written in the same transaction as the action, with client IP (today `record`
never writes it). Never store passwords, codes, tokens or secrets. Customer rows record the
client IP too. A server task is the actor with the nil pid, an empty name, kind `staff` and
no reason; the app words it.

- One function maps stored names to contract names (for example `auth.login` to `sign_in`,
  `api_key.revoked` to `key_revoked`).
- Contract actions used here: `sign_in`, `sign_in_failed`, `password_changed`,
  `profile_updated`, `authenticator_changed`, `backup_codes_replaced`, `staff_invited`,
  `staff_role_changed`, `staff_two_factor_reset`, `staff_disabled`, `staff_enabled`,
  `invite_resent`, `invite_cancelled`.
- New: `invite_accepted`, `two_factor_enrolled`, `backup_code_used`, `account_locked`,
  `code_failed`.
- The page cursor encodes `(created_at, pid)`, never a row `id`.

## Endpoints

All under `/api/v1/admin`. JSON, camelCase, DTOs exported with the existing `ts-rs`.
Errors are `{"error": "<code>", "description": "..."}`; the app reads only the code.
`Session`, `Staff`, `Account` and `AuditPage` are exactly the types in `types.ts`.

| Method and path | Needs | Request | Response | Errors |
| :--- | :--- | :--- | :--- | :--- |
| GET `/auth/session` | none | | `Session` (`anonymous` if signed out) | |
| POST `/auth/sign-in` | none | `email, password` | `Session` (`code` or `setup`) | `invalid_credentials`, `too_many_attempts` |
| POST `/auth/verify` | code | `code` (TOTP or backup) | `session, backupCodesLeft?` | `invalid_code`, `too_many_attempts` |
| POST `/auth/two-factor/secret` | setup, or ready with reauth | | `secret, uri` | |
| POST `/auth/two-factor/confirm` | same | `code` | `backupCodes` | `invalid_code`, `too_many_attempts` |
| POST `/auth/two-factor/finish` | setup, confirmed | | `Session` (`ready`) | |
| POST `/auth/extend` | ready | | `Session` | |
| POST `/auth/sign-out` | any | | `{}` | |
| POST `/auth/invite` | none | `token` | `email` | `invite_expired` |
| POST `/auth/invite/accept` | none | `token, name, password` | `Session` (`setup`) | `invite_expired`, `invalid_name`, `weak_password` |
| GET `/account` | ready | | `Account` | |
| PATCH `/account` | ready | `name` | `Session` | `invalid_name` |
| POST `/account/password` | ready | `current, next` | `{}` | `wrong_password`, `same_password`, `weak_password`, `too_many_attempts` |
| POST `/account/check-code` | ready | `code` | `{}`, sets `reauth_until` | `invalid_code`, `too_many_attempts` |
| POST `/account/backup-codes` | ready | `code` | `backupCodes` | `invalid_code`, `too_many_attempts` |
| GET `/staff` | manage_staff | | `Staff[]` | |
| POST `/staff/invites` | manage_staff | `email, role, code` | `{}` | `already_invited`, `invalid_code`, `too_many_attempts`, `email_failed` |
| POST `/staff/{pid}/changes` | manage_staff | `kind, role?, reason, code` | `{}` | `invalid_code`, `too_many_attempts`, `last_owner`, `not_yourself`, `email_failed` |
| GET `/audit` | audit | `actor?, action?, organization?, from?, to?, cursor?` | `AuditPage`, 20 per page | |

`kind` is `role`, `reset_two_factor`, `disable`, `enable`, `resend_invite` or
`cancel_invite`, checked against the person's status. `reason` is 3 to 500 characters.
Any route can also answer `not_found` (404) or `invalid_request` (400).

Status codes: 400 invalid input or code, 401 `invalid_credentials`, 403 `owner_only`,
404 `not_found`, 409 `already_invited`, `last_owner`, `not_yourself`, 429
`too_many_attempts`, 502 `email_failed`.

## Changes needed in `apps/admin`

1. `ErrorCode`: add `weak_password`, `invalid_name`, `invalid_request`, `last_owner`,
   `not_yourself`, with messages in en, hi and ar.
2. `auditActions`: add the five new actions, with messages.
3. Send the password: `SignIn.tsx` and `Invite.tsx` pass `''` today.
4. Invite route `/invite#<token>` instead of `/invite/<token>` (D4).
5. "Reset 2FA" becomes "Reset sign-in" for another person only; hide it for yourself (D1).
   The invite page also serves the reset link, so its wording must fit both.
6. Add `code` to the settings saves in D2.
7. On `not_found` from any call, reload `session()`; an expired session or step then lands
   on sign in.
8. `replaceBackupCodes`, `checkOwnCode` and `changeStaff` keep their signatures.

## Background jobs

Staff mail (invite and reset links, code lock notices) goes through the jobs outbox of
`jobs.md` (kinds `mail.staff_link` and `mail.staff_code_locked`). No scheduler: old sessions
are deleted when the same person next signs in. `email_failed` means the mail job could not
be handed over; the job stays queued and the sweep sends it later, and Resend sends a new
link now. A later SMTP failure shows only in Operations.

A staff mail job names the person only (`{"staff": <pid>}`). The handler issues the link
token, or reads the lock's end, when it writes the mail, so no token waits in the outbox or
the queue. Because of that there is no purge of queued jobs: clearing them would have
removed other jobs' records and protects nothing here.

## Third parties and cost

| What | Cost and limits |
| :--- | :--- |
| SMTP (existing `MAILER_*`) | Provider not chosen; cost and limits unknown. Volume is tiny. |
| Workers, admin app and proxy | Free plan: 100,000 requests a day, then errors. |
| Cloudflare Access (optional, ask first) | Free plan listed for up to 50 users; confirm when creating it. |

No new paid service. Passwords and TOTP secrets are never sent to a third party.

## Crates

| Crate | Why | Note (checked 2026-12-13 by web search) |
| :--- | :--- | :--- |
| `loco-rs` hash, session (have) | Argon2id and server-side sessions already in use | 1.4.0 in lock |
| `tower_governor` (have) | per-IP limit already in use | 0.8.0 in lock |
| `totp-rs` 6 | RFC 6238 and `otpauth` URI; returns the matched step | 6.0 is a breaking rewrite; MSRV 1.88; docs.rs still showed 5.7.2 |
| `chacha20poly1305` 0.11 | RustCrypto AEAD; 24 byte nonce is safe to pick at random | 0.11.0, June 2026 |
| `hmac` 0.13 with `sha2` 0.11 | keyed hash for backup codes | both already in the lock indirectly; moves our direct `sha2` from 0.10 |
| `zxcvbn` 3 | offline weak-password check | 3.1.x |

Run `cargo add` and `cargo audit` to confirm versions and feature names before coding.
`base64` and `rand` are already dependencies.

## Tests to write first

1. Every `/api/v1/admin` route except `session`, `sign-in`, `sign-out`, `invite` and
   `invite/accept` answers 404 to: no cookie, a customer session, the wrong step, a
   disabled person. With no proxy header, every route answers 404.
2. The full role and permission table; it matches `permissions.ts`.
3. Sign in: same answer for wrong password, unknown, disabled and locked. Lock after 5.
   Twenty parallel guesses do not exceed the limit.
4. TOTP: accepted once; the same or an earlier step is refused; skew of one step only.
5. Backup code works once, in any letter case, and not for step-up.
6. Idle and 8 hour expiry; the session id changes at each step; revocation is immediate.
7. Invite: expired, reused, cancelled and replaced tokens fail; 2FA cannot be skipped.
8. Secrets: round trip, wrong row or key fails, old key still reads.
9. Each sensitive action fails without a fresh code and changes nothing.
10. Two Owners cannot remove each other at once; self reset and disable are refused.
11. Audit: one row per action, IP set, update and delete rejected, `own` scope holds.
12. No response or cursor contains an `id`, a hash or a secret; cross-site `POST` is 403.

## Build order

Each step ends with tests, review and, from step 2, a security check.

1. Migration, entities, `secrets.rs`, config checks.
2. Sessions, sign in, sign out, permission layer, route guard test.
3. TOTP setup and verify, backup codes, lockout.
4. `staff_owner` task, invite and accept, mail.
5. Audit columns, writer and `GET /audit`.
6. Staff list and changes, step-up, account routes.
7. Connect `apps/admin`: real `AdminApi` for these calls; the rest stays sample data.
8. Before deploy: proxy header, client IP, `__Host-` cookie, keys, README settings.

## Decisions for the user

Approved by the user on 2026-12-13: every recommendation below.

| # | Decision | Recommendation |
| :-- | :--- | :--- |
| D1 | Lost 2FA: set up again at next sign in (current screen text), or a new emailed link | Emailed link that clears password and 2FA; it also covers a forgotten password, which has no action today |
| D2 | Ask for a code before saving gateway, mail, Google and bot-check secrets | Yes |
| D3 | Weak-password check: offline `zxcvbn`, or also the free Have I Been Pwned range API | `zxcvbn` only for now |
| D4 | Token in the URL path, or after `#` | After `#`, so it stays out of server logs |
| D5 | Limits: 30 min idle, 8 h maximum, 24 h links, 5 tries then 15 min | Keep (matches the wireframe) |
| D6 | Staff emails in English only, like current customer emails | English now; translate with all API emails |
| D7 | How long to keep audit rows and IP addresses | Keep everything until there is a legal requirement; revisit before launch |

Passkeys would resist phishing better than TOTP. Consider them after this ships.
