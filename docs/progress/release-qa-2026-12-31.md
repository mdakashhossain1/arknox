# Release QA, live staging, 31 Dec 2026

Scope: new.arknox.in, app.arknox.in, admin.arknox.in, api.arknox.in (Cloud Run `arknox-api`, project `arknox-prod`, asia-south1). Test data only (`QA Test ...`, `qa+<tag>@example.org`). Razorpay and mail were not exercised because neither is configured (see Blocked). Screenshots: `C:\Users\ARKNOX\Documents\arknox-test-screenshots-2026-12-25\release-qa\`.

Totals: 41 checks, 31 pass, 7 fail, 3 blocked groups (staff admin, client verification and billing, cold start). Section C (staff admin) was not tested, see Blocked.

## Defects

| # | Severity | Area | Summary |
| :-- | :-- | :-- | :-- |
| D1 | Blocker | Edge cache | Authenticated API GET responses carry `Cache-Control: max-age=14400`; the browser shows another account's data after sign-out and sign-in |
| D2 | High | Scheduler | `arknox-contact-purge` hits `/internal/schedules/contact-purge`, the origin answers 404, the job retries every 2 minutes |
| D3 | High | Contact form | The per-address limit of 3 messages per hour (spec `contact-messages.md`) is not enforced: 6 valid submissions all returned 201 |
| D4 | Medium | Payments | No payment gateway configured in production (`gateways: []`, webhook answers 404 instead of 400 for a bad signature); a client cannot add money and gets no explanation |
| D5 | Medium | Edge | `http://` is served in clear (200) on api. and app. with no redirect to https |
| D6 | Medium | Backup | Re-running `arknox-db-backup` the same day fails: service account `arknox-backup` lacks `storage.objects.delete` to overwrite `daily/<date>.dump` |
| D7 | Low | Website | `/api/v1/platform` is requested on every page but not routed on new.arknox.in: a 404 in the console on each page |
| D8 | Low | All hosts | Cloudflare Web Analytics beacon is blocked by the CSP (known); disable Web Analytics or allow the host |
| D9 | Low | Website | No RSS autodiscovery link on the blog; the feed exists only at `/blog/rss.xml` (`/rss.xml`, `/feed.xml` are 404); the blog has no posts yet, so a post, its Markdown twin and feed items were not testable |
| D10 | Low | Panel | Dashboard "Hosting" card shows "Sites: 4, Sample data" to a brand-new client |
| D11 | Low | Panel | The "Delete your account" dialog shows both scrollbars inside its body (`panel-delete-dialog.png`) |
| D12 | Low | Panel | Account phone country defaults to GB +44 for an India user |
| D13 | Low | Misc | HSTS has no `includeSubDomains`; the contact form status text sits below the button and the form is cleared (reachable by scrolling); a bad phone gets the browser's generic "Please match the requested format" |
| D14 | Info | SEO | The new.arknox.in sitemap, robots and canonical point to `https://arknox.in/...` (expected until cutover); panel footer links (Privacy, Terms, Help) go to the old arknox.in site |

### D1 Blocker: stale cached API responses show the wrong account
Steps:
1. Register and sign in as client A (`QA Test Alpha`); open the dashboard.
2. Sign out in the panel; sign in as client B (`QA Test Bravo`) through the form.

Expected: the panel shows B's organization.
Actual: the panel redirects to A's organization URL and shows "QA Test Alpha" in the header. The session is B (`/auth/current` fetched with `cache: no-store` answers B) and every call for A's organization answers 404, so the screens are broken. A hard reload (ignore cache) did not help; only `cache: 'reload'` on `/api/v1/organizations` plus clearing `localStorage arknox.org` did.

Cause seen: `GET /api/v1/auth/current`, `/organizations`, `/organizations/<pid>/*`, `/auth/current/tour`, `/platform` and the admin `/api/v1/admin/auth/session` all return `Cache-Control: max-age=14400` with `cf-cache-status: EXPIRED/MISS/REVALIDATED` (a 4-hour browser TTL; it looks like a Cloudflare Browser Cache TTL or cache rule overriding the origin). `POST /auth/login` correctly returns `cache-control: private`. `localStorage arknox.org` is also not cleared on sign-out. On a shared computer the next person sees the previous person's organization name, balance and members for up to 4 hours. For staff it can make the sign-in step (`auth/session`) stale.
Edge-side check: an anonymous `curl` to `app.arknox.in/api/v1/auth/current` still gets 401, so no cross-user edge hit was seen; the leak is in the browser cache.
Needed: `Cache-Control: no-store` on all `/api/*` responses plus a Cloudflare rule that bypasses cache and does not override browser TTL for `/api/*` on app., admin. and api.; clear the remembered organization on sign-out.
Screenshot: `security-stale-cache-wrong-account-shown.png`.

### D2 contact-purge 404
`gcloud scheduler jobs describe arknox-contact-purge` shows `status.code 5` (NOT_FOUND). Cloud Run logs show `POST /internal/schedules/contact-purge` answering 404 repeatedly (06:05, 06:06, 06:08, 06:12, 06:20 UTC). The deployed image does not have the route (the 12-month purge commit is probably newer than the image). Messages are not purged until a redeploy.

### D3 contact rate limit
Steps: POST `/api/v1/public/contact` six times with valid, different QA bodies from one address within about a minute.
Expected: the 4th answers 429 `too_many_attempts` with `Retry-After` (spec: three per hour per stored address).
Actual: all six answered 201. Possibly the Worker does not pass the real client address, so the stored `ip` is empty or shared; to be checked in the admin inbox. An invalid body gave 400 `invalid_name`; a filled honeypot returned 201 `{ok:true}` (silently accepted; whether it appears in the inbox was not verified).

### D4 Payments not configured
`GET /api/v1/organizations/<pid>/balance` returns `gateways: []`; the balance page has no add-money action and no message saying why. Unsigned and wrong-signature POSTs to `/api/v1/webhooks/razorpay` answer 404 (no Razorpay settings), GET answers 405. Receipt PDF, top-up with a Razorpay test card and the bank-transfer visibility rule were not testable.

### D5 http not redirected
`http://api.arknox.in/_health` and `http://app.arknox.in/` return 200. Enable "Always Use HTTPS" (HSTS only protects after a first https visit).

### D6 Backup rerun
`arknox-db-backup` run manually at 06:12 UTC started execution `arknox-db-dump-ntfxp` and failed with exit 1 after the dump was written: `arknox-backup@... does not have storage.objects.delete` (the object `daily/2026-12-31.dump` already existed from the owner's run at 06:08). The first run of a day works: `gs://arknox-db-backups/daily/2026-12-31.dump`, 689,763 bytes, exists. Grant the service account `storage.objectUser` or use a timestamped name.

## Results by area

### A. Website
| Check | Result |
| :-- | :-- |
| 51 crawled internal pages (en, hi, ar: home, about, services, portfolio, certificate, faq, ceo, contact, blog, policies) all 200, one h1, correct `lang`, `dir=rtl` on ar | Pass |
| /ar home, RTL layout, mirrored nav and cards | Pass (`website-home-ar-light-1280.png`) |
| Home mobile 390 dark, no horizontal overflow, seasonal New Year hat logo in header and in the footer brand bar | Pass |
| Four certificate PDFs: GST number and address boxes redacted with no text layer under them; Udyam address, mobile, email redacted; ISO address redacted (the bottom text is the certifier's own contact); trademark proprietor address redacted. No Arknox gmail, phone or GST number in any text layer | Pass |
| Blog list renders "No posts yet"; post page, Markdown twin and post in RSS | Blocked (no posts); `/blog/rss.xml` is 200 |
| `/index.md`, `/about.md`, `llms.txt`, `llms-full.txt`, `robots.txt`, `sitemap.xml`, `sitemap-store.xml` | Pass |
| 404 page, mobile menu, theme toggle | Pass (`website-404-mobilemenu-dark-390.png`) |
| Redirects: `/services/` 307 to `/services`, `/hi/` 301 to `/hi` | Pass |
| Headers: CSP, HSTS, nosniff, DENY, referrer, permissions, `X-Robots-Tag: noindex` | Pass (D13) |
| Console: only the known beacon CSP error, plus the D7 404 | Fail (D7) |
| Lighthouse (home desktop and mobile, services desktop, contact mobile): accessibility 100, best practices 92, SEO 69, agentic 100. The only failures are the beacon error and "blocked from indexing" (noindex, expected). Performance is not scored by this tool | Pass |
| Contact form: a bad phone is stopped by native validation (no WhatsApp redirect); a valid submit answers 201 and shows "Thank you. Your message has reached us" plus a separate "Continue on WhatsApp" button; the form is cleared | Pass |
| Honeypot input is 1x1 px, `aria-hidden`, tabindex -1 | Pass |
| Rate limit | Fail (D3) |
| Message lands in the admin Messages inbox, mark handled | Blocked |
| Keyboard focus | Partly: skip link and focusable controls are in the accessibility tree and Lighthouse accessibility is 100; not walked key by key |

Contact messages created: 6 valid (`QA Test Invalid` once, `QA Test Rate 2` to `6`), 1 honeypot (`QA Test Honeypot`), all with `qa+...@example.org`. Cloud Run logs say "no support address in the company profile; contact mail not sent": the staff notice mail for new messages is not configured.

### B. Client panel
| Check | Result |
| :-- | :-- |
| Sign-in page, wrong password message, double submit blocked (button disabled) | Pass |
| Login rate limit: the 12th rapid wrong attempt answers 429 `{"error":"too_many_attempts"}` JSON with `Retry-After: 2` | Pass |
| Register: short password rejected, valid register shows "Check your email", one POST on double click; duplicate email returns 200 with no body (no enumeration) | Pass |
| Verification mail: the UI says it was sent and "Send verification email again" shows "Sent", but no mail log line appears and the mailbox is example.org, so delivery could not be confirmed | Blocked, owner to confirm |
| An unverified account signs in (200) and sees the dashboard; creating an API key answers 403 `email_not_verified` | Pass |
| Bad verify token page, forgot-password page (neutral message) | Pass |
| Dashboard desktop and mobile dark, onboarding tour dialog, organization switcher | Pass (D10) |
| Languages ar (RTL, dark, 390) and hi: no untranslated Latin strings found on dashboard and account | Pass |
| Account page: profile, change password, sign out everywhere, recent sign-ins, delete account | Pass (D11, D12) |
| Delete account needs an emailed code, so QA accounts cannot be removed by the tester | Blocked |
| API keys create and revoke, KYC screens, projects, payments, receipts, bank transfer hide and show | Blocked (needs a verified email and staff-created data; the panel router has no KYC route) |
| IDOR: client B reading A's organization `balance`, `members`, `projects` by pid answers 404; zero-uuid, numeric and text ids answer 404; no numeric `id` fields in 17 JSON endpoints | Pass |
| Cookies: `__Host-arknox_session` (HttpOnly, Secure, SameSite=Lax, Path=/) and `__Host-arknox_device` (HttpOnly, Secure, 400 days) | Pass |
| A cross-site Origin on login answers 403 | Pass |
| Back button and session after sign-out | Fail via D1 (cached pages and API) |

### C. Staff admin
| Check | Result |
| :-- | :-- |
| Sign-in page renders (dark, 390), "Customer accounts do not work here" | Pass |
| Unauthenticated `/api/v1/admin/*` data routes answer 404; `/auth/session` answers `anonymous`; wrong staff sign-in 401 `invalid_credentials`; 429 after 12 attempts | Pass |
| 2FA, role gating, dashboard, clients, balance adjust, messages, content, settings, mail settings, audit log, lockout | Blocked |

### D. Edge and infrastructure
| Check | Result |
| :-- | :-- |
| Direct Cloud Run URLs (both forms) without the origin secret: 403 for every route except the public `/_health`; a wrong secret is 403 | Pass |
| `/internal` through the Worker: plain, trailing slash, `/INTERNAL`, `%69nternal`, `%2e`, `internal%2f`, `//internal`, `..`, `%2e%2e` and `%2F` variants answer 403, 400 or 404, never 200 | Pass |
| `app.arknox.in/api/internal` and `/api/_health` answer 404 | Pass |
| CORS: no `Access-Control-*` header for any Origin, preflight 405; cookies are `__Host-` so they are not shared across hosts | Pass |
| TLS certificate valid (verify result 0) | Pass (D5) |
| `/_health` about 0.57 to 0.62 s three times in a row; cold start after idle | Warm only; cold start not measured (the instance stayed warm, keepalive is hourly) |
| Razorpay webhook rejects unsigned and wrong signature | Pass, but with 404 (D4) |
| Scheduler: six jobs ENABLED (`daily`, `monthly`, `sweep`, `contact-purge`, `db-backup`, `keepalive`) | Pass, `contact-purge` is failing (D2) |
| Manual run of `arknox-keepalive` | Pass |
| Manual run of `arknox-db-backup`: failed on rerun (D6); a dump object exists from the owner's 06:08 run | Fail |
| Cloud Run logs, last hour: warnings are 403/404 from probes and the failing purge route; readiness failures at 06:00 came from an earlier revision (startup probe path mangled to `C:/Program Files/Git/_health`), the later probe succeeded. No contact body, email, password or token found in 400 sampled log lines | Pass |
| Cost-relevant resources: Cloud Run service `arknox-api` (max 3 instances), Cloud Run jobs `arknox-db-dump` and `arknox-migrate`, bucket `arknox-db-backups` (asia-south1, one 0.7 MB object), bucket `arknox-prod_cloudbuild` (US, build artifacts), 6 Cloud Scheduler jobs (3 are free). Database 16 MB (backup log). The Supabase dashboard was not opened | Info |

## Blocked, not tested, and owner actions

1. Staff admin: `OWNER-SETUP-PRIVATE.txt` appeared and holds a one-time, 24-hour invite link for the real Owner and the staff secret key, not a password or authenticator secret. Redeeming it would choose the real Owner's password and enrol their authenticator, which could lock the owner out, so I did not open it. Owner action: redeem the invite yourself and give QA a separate QA Test staff account (or a TOTP-enabled test Owner), then rerun section C, the messages inbox check (7 QA messages are waiting), client verification, balance adjust and bank-transfer visibility.
2. Mail: sending is unverified, and the staff notice for contact messages is explicitly not sent ("no support address in the company profile"). Owner action: set the company support address and confirm the mail provider (verification, reset, receipts).
3. Razorpay is not configured in production (no keys or webhook secret): top-up, receipt PDF, transactions and a correctly signed webhook were not tested. Owner action: add TEST keys in admin settings and the webhook URL `https://api.arknox.in/api/v1/webhooks/razorpay`.
4. Bank-transfer option (hidden by default), API key create and revoke, KYC, and project and payment IDOR with real rows need a verified client and staff-created data.
5. Cold start after idle, Lighthouse performance scores, Supabase usage and row counts, a full keyboard walk. The old arknox.in and www were not touched on purpose.

## Test data left in production (delete in admin)
Clients and organizations: `QA Test Alpha` (`qa+alpha@example.org`) and `QA Test Bravo` (`qa+bravo@example.org`), each with a same-name organization. Clients cannot delete themselves without an emailed code on example.org. Contact messages: `QA Test Invalid`, `QA Test Rate 2` to `QA Test Rate 6`, and possibly `QA Test Honeypot`. The rejected registrations (long name, script tag) created nothing. Dump files in the bucket come from the deploy agent and owner, not QA.