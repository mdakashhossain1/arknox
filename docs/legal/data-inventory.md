# Personal data inventory (fact base for the lawyer)

Written 24 Dec 2026 from the code (migrations, models, config) and the specs in `docs/specs`.
This is a list of facts and open questions. It is not legal advice and it does not say that
anything is compliant.

## How to read this file

- **Built**: the table or code exists in `arknox-platform/apps/api` today.
- **Spec only**: designed in `docs/specs`, no code yet. Today this covers identity verification
  (KYC), project delivery with GitHub and the signed licence, festival and marketing campaigns
  with consent, hosting monitoring, and the SEO service.
- **Assumption**: a guess or an unverified fact. Each one needs a check before it is relied on.
- "Staff" means the admin app: Owner, Finance, Support. Support sees less than Owner and Finance.
  The exact permission per screen was not re-checked item by item for this file (Assumption).
- "Client" means a person with an account in the panel. A client can be an Owner, Admin or
  member of an organization. Members never see projects or money.
- Where this file says "none defined", the code and specs set no retention rule.
- Every public id is a random `pid`. Row numbers never leave the server.

Sources: `apps/api/migration/src/*.rs`, `apps/api/src/models/_entities/*.rs`,
`apps/api/config/production.yaml`, and the specs named in each section.

---

## 1. Who the data is about

| Group | Examples | Status |
| :--- | :--- | :--- |
| Client users | Person with a panel account | Built |
| Client organizations | A business or the person's own name used as organization name | Built |
| Prospects and tender contacts | Contact on a lead; quotation recipient before an account exists | Built |
| People named by clients | Quotation signer, invited team members (email only) | Built |
| Staff | Owner, Finance, Support users of the admin app | Built |
| Public visitors | Website visitors, store browsers, quotation-link viewers | Built |
| Publicly shown third parties | Testimonial authors, portfolio client names, blog authors | Built (CMS) |
| Identity-check subjects | Person verified with Aadhaar OTP or ID document and selfie | Spec only |
| People greeted by campaigns | Clients with marketing consent | Spec only |
| End users of a client's hosted site | Only request counts are read from the monitor (Assumption) | Spec only, paused |

---

## 2. Inventory by area

Columns: **What**, **Where stored**, **Why**, **Who sees**, **Retention today**, **User can delete**,
**Leaves our servers**. "Delete" means the client's own "Delete my account" flow (section 8).

### 2.1 Account and sign-in (Built)

| What | Where stored | Why | Who sees | Retention today | User can delete | Leaves our servers |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Name, email, language | `users` | Account, mail, language of mail and screens | The client; staff (every staff open of a client is logged) | Until account deletion | Yes, with the account | Email address goes to the SMTP provider on every mail |
| Password | `users.password` as a hash (Assumption: a slow hash such as Argon2; the algorithm was not re-read) | Sign in | Nobody can read it | Until account deletion | Yes, with the account | No |
| Sign-in provider link | `oauth_identities`: provider name (Google, GitHub, Claude, ChatGPT), the provider's stable account id, created, last used. No token, address or profile is stored | Sign in with Google, GitHub, Claude or ChatGPT | Account page lists the linked providers | Until account deletion or unlinking | Yes with the account; the person can unlink alone while another way to sign in remains | Google receives the sign-in request. We store only the `sub`, no Google email, picture or token |
| Email check token, reset token | `users` token hashes and sent-at times; `account_codes` for 6-digit codes (keyed hash, 10 minutes) | Prove the mailbox, reset password, delete account, verify phone | Nobody | Link and code expiry: 48 hours, 30 minutes, 10 minutes. A routine row clean-up for expired `account_codes` was not found (Assumption) | With the account | Mail provider sees the mail that carries the link |
| Phone number and country | `users.phone`, `phone_country` (stored as typed or normalised E.164: Assumption) | Reach the client; phone verification | The client; staff | Until account deletion | Yes. A client can also clear the number from the profile (Assumption) | The SMS provider receives the number and the code text when SMS is on. **No SMS provider is chosen**; only a log adapter exists, refused in production |
| Phone verified time | `users.phone_verified_at` | Show a verified number | Client; staff | With the account | Yes | No |
| Profile photo | `files` (private storage) and `users.avatar_file_id` | Profile | Client; staff | Until account deletion (row and bytes removed) | Yes | The bytes sit in the private Cloudflare R2 bucket |
| Birthday: month, day, optional year, mail switch | `users.birth_month`, `birth_day`, `birth_year`, `birthday_mail` | Optional birthday wish by email | Client; staff | Until removed or account deleted | Yes, "Remove birthday" | The wish goes by SMTP |
| Session | Server-side `sessions` store (database), cookie `__Host-arknox_session`, 24 hours | Keep the client signed in | Not shown | 24 hours of age. A clean-up of expired session rows was not found (Assumption) | Ends on sign-out and on deletion | No |
| Successful sign-ins, last 90 days | `client_sign_ins`: country (2 letters), device (browser and system) | Show "recent sign-ins" and warn on a new country | The client; no address kept | 90 days, deleted with the account | Yes with the account | No |
| Known device and country markers | `known_sign_ins`: person pid, kind, value (device cookie hash, country) | Tell a new device or country from a usual one | Not shown | Entries unseen for 400 days are deleted, but the newest of each kind always stays. The table has no foreign key to `users` and account deletion does not touch it, so rows stay after deletion (read from `account_deletion.rs` and `activity::cleanup`) | Not by the client | No |
| Device cookie | Browser cookie `__Host-arknox_device`, 400 days, HttpOnly; only its hash is stored | Recognise a known device | Not shown | 400 days in the browser | Client can clear cookies | No |
| Invitation token (while pending) | `organization_invitations`: invitee email, role, token hash, expiry | Invite a team member | Inviter; staff | Valid 7 days; rows deleted 30 days after that. Rows with the person's email are also removed when that person deletes their account | Indirectly, by deleting an account with that email | Invitation mail via SMTP |

### 2.2 Organization, profile and members (Built)

| What | Where stored | Why | Who sees | Retention today | User can delete | Leaves our servers |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Organization name and billing email | `organizations` | Bills, receipts, quotations | Members by role; staff | Kept after the person deletes the account if bills, payments or quotations refer to it. The name can be the person's own name | Only if nothing refers to it (fresh sign-up organization). Otherwise it stays without members | Mail provider |
| Billing profile: legal name, contact name, phone, country, region, tax id (GSTIN or other), address | `client_profiles` | Invoices, receipts, tax split | Owner and Admin of the organization; staff | Kept with the organization (see above) | Same as above | Printed on PDFs stored in R2 |
| Membership and role | `memberships` | Access control | Members; staff | Removed when the person is removed or deletes the account | Yes | No |
| API keys | `api_keys`: name, prefix, key hash, last used, revoked | Developer access | Organization Owner and Admin | Revoked keys deleted after 90 days. Live keys stay | Revoke yes. Keys of an organization with other members stay after a member deletes their account | No |
| Tour progress and dismissals | `tour_progress`, `tour_steps_seen`, `attention_dismissals` (by user) | Show or hide guided tour and attention items | Client | None defined; rows are deleted with the user or the organization (foreign keys `ON DELETE CASCADE`) | With the account | No |

### 2.3 Money, bills and payments (Built; gateway in test mode only)

| What | Where stored | Why | Who sees | Retention today | User can delete | Leaves our servers |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Projects, instalments, payments, receipts, balance ledger | `projects`, `instalments`, `project_payments`, `receipts`, `balance_entries`, `payment_allocations` | Billing records and proof of payment | Owner and Admin of the organization; staff with billing permission | **None defined. Records stay after account deletion**, naming the person only by public id. Receipt numbers are gapless by design | No. The deletion page says they stay | Receipt and quotation PDFs sit in R2 |
| Payer name on a payment, staff names | `by_name`, `by_pid` columns on payments, ledger, transfers | Who did what | Staff | Kept; by_pid points to nothing after deletion | No | No |
| Gateway orders | `gateway_orders`: order id, amount, currency, user pid, paid-at, gateway payment id | Credit money from Razorpay once | Staff; client sees their own | Kept. Triggers freeze rows | No | Razorpay receives order amount, currency and our receipt reference. **Nothing about the client is pre-filled** (`panel/src/balance/razorpay.ts`). The client types card or UPI details only in Razorpay's window. We keep ids, not card data |
| Refund and dispute records | `gateway_reversals`, `gateway_uncredited` | Take back money; explain money not credited | Owner; Finance read | Kept | No | Razorpay |
| Bank transfer reports with slip | `bank_transfers` and a file in R2: reference, amount, who reported, staff decision | Match a transfer to a bill | Organization; staff | Kept. Pending transfer blocks account deletion | No | R2 |
| Company bank details | `bank_account` (company's own, not personal) | Show to clients who pay by transfer | Clients (each view is logged) | n/a | n/a | No |
| Exchange rates | `exchange_rates`, `exchange_rate_holds` | Convert currencies | Staff | n/a | n/a | Our server calls `open.er-api.com`, which sees our server address only |
| Recurring service bills | `recurring_services`, `service_bills` | Monthly hosting and similar bills | Org; staff | Kept as billing records | No | No |
| Payment reminders | `payment_reminders`, `project_notices` | Reminders to pay | Org; staff | Job rows 90 days; notices None defined | No | SMTP |

### 2.4 Sales: leads, quotations and acceptance (Built)

| What | Where stored | Why | Who sees | Retention today | User can delete | Leaves our servers |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Lead: title, contact name, email, phone, country, source, tender reference, value, requirements text, files | `leads`, `lead_files`, `files` | Run the sales flow, GeM and tender bids | Staff | None defined | **No self-service.** A person who is only a lead has no account to delete (gap) | R2 for files |
| Website contact message: name, email, phone, service, message text (up to 1,000 characters), full IP address, country from the edge, status, who handled it and when | `contact_messages` | Answer a visitor who wrote through the contact form | Owner and Support staff (opening one is logged); the support mailbox gets a copy by mail | **None defined.** The 12-month deletion in `specs/contact-messages.md` is an open item: no job exists yet | **No self-service.** The sender has no account; deletion is by request to staff (gap) | The support mail goes through the SMTP provider; the message body is not written to logs |
| Quotation content and versions, PDF | `quotations`, `quotation_versions`, `files` | Offer and contract record | Staff; client; anyone with the secret link | None defined. Versions never change once sent | No | PDF in R2; link and PDF are sent by SMTP |
| Quotation link token | `quotations.token_hash` and a sealed copy (`token_sealed`) | Open quotation without sign-in | Holder of the link | Until link end or revoke | No | Mail provider sees the link in the mail (Assumption: the link is in the body) |
| Acceptance code | `quotation_codes`: email, keyed code hash, attempts, `requested_from` network or address (kept one day: spec), ticket hash | Prove the person has the mailbox | Not shown | 10 minutes for the code; address kept 1 day | No | SMTP sends the 6-digit code |
| **Click-accept record** | `quotations`: `accepted_at`, `accepted_on`, `accepted_version`, `accepted_via`, `accepted_name` (2 to 100 characters, typed by signer), `accepted_designation`, `accepted_method`, `accepted_reference`, `accepted_note`, **`accepted_ip` (full address)**, `proof_file_id` | Evidence that a named person accepted a given version | Staff; the accepted name shown on the client page | **Kept for ever** (Assumption: no deletion rule; it is the contract record) | No | No |
| Viewing activity | `quotations.view_count`, `viewed_at`; `quotation_activity` (kind, email, mail state, by_name) | Staff see whether the client opened it | Staff | None defined | No | No |
| Staff-recorded acceptance | Same columns plus reference or proof file | Offline acceptance | Staff | Kept | No | R2 |

### 2.5 Store, files and downloads (Built)

| What | Where stored | Why | Who sees | Retention today | User can delete | Leaves our servers |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Orders and items | `store_orders`, `store_order_items` (by_user_pid, by_name) | Digital product purchases | Org; staff | Kept as billing records. Name is not kept on new orders; older name fields are blanked on deletion | No | Payment goes through Razorpay (test mode) |
| Download log | `store_downloads`: user pid, staff pid, name, **full IP** | Prove delivery; limit downloads | Staff | None defined; IP and old name blanked when the account is deleted | IP blanked on account deletion | No |
| Download links | `store_download_links`: token hash, user id, expiry | One-use 5-minute links | Not shown | Deleted a day after expiry | n/a | No |
| Uploaded files (slips, lead files, certificates, photos) | `files` row and bytes in private R2 bucket; random keys; checked routes only | Evidence and documents | Per route permission | None defined. Photo removed on deletion | Photo yes. Others no | Cloudflare R2 |

### 2.6 Content shown publicly (Built, CMS)

| What | Where stored | Why | Who sees | Retention | Delete | Leaves |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Testimonials: name, photo, text, rating | `content_testimonials` | Marketing | The public | None defined | By staff on request | Published on the website |
| Portfolio: client name, link, images | `content_portfolio` | Marketing | The public | None defined | By staff | Published |
| Blog author name | `content_posts.author_name` | Blog | The public | None defined | By staff | Published |
| Social links | `social_links` | Footer | The public | n/a | n/a | n/a |

No consent record exists for a testimonial, a client name or a client logo (gap; see the brief).

### 2.7 Staff (Built)

| What | Where stored | Why | Who sees | Retention today | Delete | Leaves |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Staff name, email, role, password hash, failed-count and lock times, last sign-in | `staff` | Admin access | Owner | None defined | A staff record can be disabled (`disabled_at`); no erase flow found | Mail provider |
| Authenticator secret (encrypted with staff keys), backup codes (hashed), pending secret | `staff`, `staff_backup_codes` | Two-factor sign-in | Nobody | None defined | n/a | No |
| Staff sessions | `staff_sessions` | Admin session | Owner (Assumption) | Revoked rows stay (Assumption) | n/a | No |
| Staff actions | `audit_logs` (staff pid, name, action, target, **full IP**) | Accountability | Owner; others see their own | **Never deleted** (database triggers refuse updates and deletes) | No | No |

### 2.8 Logs and security records (Built)

| What | Where | Why | Who sees | Retention today | Delete | Leaves |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Audit log (layer 1) | `audit_logs`: user or staff pid, action, target, reason, amount, balances, **IP (full address)** | Who changed what, money trail | Owner; staff see their own | **For ever.** `auditKeepYears` is only a reminder, nothing deletes it | No. After account deletion the rows stay with a pid that points to nothing, and keep the event `account.deleted` and the address it came from | No |
| Activity events (layer 2) | `activity_events`: event, actor pid, organization pid, subject pid, **network part only (IPv4 /24, IPv6 /48)**, country (2 letters, from `cf-ipcountry`), device (2 words), count | Who looked at or took what; abuse signals | Owner only | 90 days by default (30 to 365) in the database | No | No |
| Activity archives (layer 3) | One ZIP of CSV per UTC month in private storage, with a manifest | Long-term copy of layer 2 | Owner, with a fresh code | **For ever** unless the Owner sets 3 to 120 months | Owner can delete a month (not the last 30 days) | R2 |
| Rate-limit counters | In server memory per instance (Assumption) | Stop abuse | Not shown | Lost on restart | n/a | No |
| Job rows | `jobs`: kind, args (public ids), status, errors | Mail and background work | Staff (Operations screen) | Done jobs deleted after 90 days; failed jobs stay | No | No |
| Request logs of the platform | JSON logs to standard output | Operations | Operators | **None defined** (Assumption: Cloud Run keeps them in Google Cloud Logging, which includes caller addresses) | No | Google (Assumption) |
| Edge logs | Cloudflare | Security | Operators | Provider default (Assumption) | No | Cloudflare |

How IP addresses are handled today:

| Place | Full or partial | Note |
| :--- | :--- | :--- |
| `audit_logs.ip` | **Full** | Append-only, never deleted |
| `quotations.accepted_ip` | **Full** | Contract evidence |
| `store_downloads.ip` | **Full** | Blanked on account deletion |
| `activity_events.network` | Partial (/24, /48) | By design |
| KYC consent record (spec) | Partial (/24, /48) | Spec: never a full IP |
| Marketing consent (spec) | None | Spec: no IP unless the lawyer says it is needed |
| Rate limits | Full, in memory (Assumption) | IPv6 counted as /64 |
| Platform and edge logs | Full (Assumption) | Provider logs |

### 2.9 Mail (Built)

| What | Where stored | Why | Who sees | Retention | Leaves |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SMTP connection: host, port, username, **password (encrypted with staff keys)** | `mail_connections` | Send mail | Owner (password never shown) | Until changed | n/a |
| Senders and purposes | `mail_senders`, `mail_purposes` | Choose from-address per kind of mail | Owner | n/a | n/a |
| Mail content | Built in a job, sent over SMTP. Message bodies are **not stored** by us (Assumption) | Account, billing, quotation, birthday mail | Recipient and the SMTP provider | Provider's rule | **SMTP provider (not chosen).** `email.md` suggests `smtp.hostinger.com:465`; the old site used Hostinger. Assumption: provider and region are open |
| Marketing mail | Spec only: separate subdomain, sender and connection; opt-in only | Greetings, news | | | |

Mail types today: email check, password reset, account deletion code and confirmation, staff
invite, new-country sign-in warning, quotation and acceptance code and confirmation, receipts,
payment reminders, birthday wish, organization invitation.

### 2.10 Spec only: identity verification (KYC) (`kyc-verification.md`)

Not built. Nothing here is collected yet. If built as the spec says:

| What | Where stored | Why | Who sees | Retention | User can delete | Leaves our servers |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Aadhaar number (12 digits) | **Not stored by default.** Passes through server memory to the provider. A switch (Option B, "vault") is designed, **OFF until a lawyer approves in writing** | Ask UIDAI via provider | Option B: Owner only, fresh code, logged | Option B: `aadhaarNumberKeepYears` unset; no purge while unset | Owner action only | ID-verification provider and UIDAI |
| OTP | Never stored | Verify | n/a | n/a | n/a | Provider |
| Verified name, date of birth, masked number (last 4), keyed hash reference, provider transaction id, signature state, SHA-256 of signed payload, city, state, postcode | KYC case and evidence tables, encrypted with a key from the secret store | Dispute evidence | Owner and Finance; each open logged. Support sees status only | **Unset** (placeholder 7 years provider cases, 3 years manual). No purge while unset | Not by the client (evidence follows retention and the lawyer's answer) | Provider holds its own copy |
| Gender, photo, full address | Dropped in the recommended Option A. Option B would keep the signed payload with photo and address | Court proof | Owner and Finance | Unset | No | Provider |
| ID document images and selfie (manual route and every country with no provider) | Private storage, purpose `KycDocument`, 10 MB, random key | Staff compare face to ID by eye | Owner and Finance. Download Owner only with a fresh code | Placeholder 3 years, unset | No | R2 |
| Consent record: text version, language, time (UTC), network part of IP, person pid | KYC consent table | Prove consent | Owner, Finance | Unset | No | No |
| Staff decision, reason code, name-match band | KYC case | Review | Owner, Finance | Unset | No | No |
| Company representative statement "I am authorised to bind this company"; optional GST number | KYC case | Authority | Owner, Finance | Unset | No | No |
| Provider cost per attempt | Credit ledger | Cost control | Owner, Finance | Financial record | No | No |

Facts the lawyer needs about this feature:

- Required once per person, reused for later projects. Asked before activation or first payment, not at sign-up.
- India first (Aadhaar OTP through a paid provider). Other countries: document plus selfie checked by staff.
- Under-18 is rejected.
- Selfie is compared by eye. No automatic face match in Phase 1. Whether a selfie counts as biometric data is a legal question.
- Old KYC files are not imported. **12 old files and an old database dump still sit in the old repository** (`kyc-legacy-rules.md`, section 4 items 1, 2, 16). The old site served those files on public URLs.
- Provider named by the owner: `apitxt.com/aadhaar-api` (page not opened for the spec). Every claim about it (UIDAI KUA licence, signed JSON, data in India, masked logs) is **unverified**.

### 2.11 Spec only: project delivery, GitHub and licence (`project-delivery.md`)

| What | Where | Why | Who sees | Retention | Leaves |
| :--- | :--- | :--- | :--- | :--- | :--- |
| GitHub App installation, repository names, release files copied to private storage | New tables, R2 | Deliver project versions after payment | Staff; client downloads | Copies kept while a licence exists or a payment is disputed, otherwise "a retention set with the owner" (undecided) | GitHub receives App installation and our read of releases |
| Download log per project | Project record plus layer 1 `delivery_first_download` | Proof of delivery | Staff | **For ever** in layer 1 | No |
| Delivery acceptance: who, version, time, note | Project record, layer 1 `delivery_accepted` | Client sign-off | Staff | For ever | No |
| Licence: public code, holder name, signed record (Ed25519), status | Licence table; private key in a managed key service (Google Cloud KMS suggested) | Proof of delivery and ownership | **Public verify page shows status, project display name, issue date, version and issuer name. Never the client name unless the Owner turns it on for that licence** | Kept | Google KMS |
| Uploaded files for the public "check files" tool | Not stored (live check) | Compare a client's copy | n/a | Removed after the check | n/a |
| Support policy | Setting `support_free_months` (3) | 3 months free after delivery | Client strip | n/a | No |

### 2.12 Spec only: festival and marketing campaigns (`festival-campaigns.md`)

| What | Where | Why | Retention proposed | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Consent record per person and channel: status, time (UTC), how given, wording version, country, no IP | New table | Opt-in proof | "As long as the relationship plus the lawyer's period" | Opt-in only, unticked box at sign-up, separate from terms |
| Suppression list (hash of address after deletion) | New table | Never mail someone who withdrew | Never erased | Kept even after account deletion if consent was withdrawn |
| Delivery rows, bounces, complaints | New tables | Operations | 13 months | Provider webhook (signed) |
| Unsubscribe tokens (hash) | New table | One-click unsubscribe | With consent record | RFC 8058 header |
| SMS and WhatsApp | Later phase | Messages | n/a | Needs DLT registration in India and WhatsApp templates |

Existing clients have **no** marketing consent today. The birthday switch is not marketing consent.

### 2.13 Spec only: hosting monitor and SEO service

- Hosting (paused): a client's site URL and a monitor token (encrypted), request counts and
  invoices of the hosted site (`hosting.md`). The monitor server is the client's site itself.
  After the 5th of the month an unpaid site stops working automatically (suspension term).
- SEO service: billing only (`seo-service.md`). No extra personal data found beyond billing.

---

## 3. Cookies and local storage

### 3.1 Website (`apps/web`, Astro)

| Item | Finding |
| :--- | :--- |
| Cookies | None set by our code (language comes from the URL: Paraglide strategy `url`) |
| Local storage | None |
| Analytics, ads, pixels, tag managers, chat widgets | **None found** (no Google Analytics, Plausible, Meta pixel or similar) |
| Third-party requests on load | None found. Fonts are self-hosted (`@fontsource`); icons are built in |
| Contact form | The form posts name, email, phone, service and message to our API (`contact_messages`; client address and country are stored too). Kept 12 months, then deleted by the daily `contact-purge` job; the client address is cleared after 7 days. Only a network error or server fault, or the visitor's own choice, opens a `wa.me` link, and then WhatsApp (Meta) receives what the visitor sends. While the platform bot check is on, Cloudflare Turnstile loads on this page |
| Other outbound | Footer links to Facebook, X, Instagram, YouTube, Play Store |
| Build-time calls | The site reads store and content from our API when built (no visitor data) |
| Android app | `andoid_app` is a WebView wrapper for arknox.in, published as `com.arknox.in` on Google Play (link in `site.ts`). Permissions: internet, network state, Wi-Fi state, write storage. A Play data-safety form and privacy link are needed (Assumption) |

### 3.2 Panel (`apps/panel`, client app)

| Name | Where | Purpose | Life |
| :--- | :--- | :--- | :--- |
| `__Host-arknox_session` | Cookie, HttpOnly, Secure, from the API | Sign-in | 24 hours |
| `__Host-arknox_device` | Cookie, HttpOnly | Known device | 400 days |
| `PARAGLIDE_LOCALE` (Assumption on exact key name) | Local storage, Paraglide strategy `localStorage`, `preferredLanguage`, `baseLocale` | Language choice | Until cleared |
| `arknox.theme` | Local storage | Light, dark or system | Until cleared |
| `arknox.org` | Local storage | Last organization pid | Until cleared |
| `arknox.cart.<organization pid>` | Local storage | Store cart (up to 20 product pids) | Until cleared |
| `arknox.invitation` | Session storage | Invitation token while the person signs in | Tab session |
| reload marker | Session storage | Avoid a reload loop | Tab session |
| Cloudflare Turnstile | Script from `challenges.cloudflare.com` loaded only on sign-up, sign-in, forgot password, resend and phone code forms **while the Owner switches the bot check on** | Bot check | Cloudflare's own cookies or storage are an Assumption to confirm |
| Quotation page `/q` | No third-party scripts, `noindex`, `no-referrer`, `no-store` | Client views and accepts | n/a |

### 3.3 Admin (`apps/admin`)

`__Host-arknox_session` equivalent for staff (separate session store, Assumption), local storage
`arknox.theme`, a sidebar open or closed key, and the Paraglide locale. Session storage reload marker.
No third-party scripts found.

### 3.4 What the old pages say about cookies

The published privacy page (Termly text, 1 Nov 2024) says cookies, web beacons and pixels may be
used, and that third parties use tracking for analytics and advertising. No such tracking is
present in the new web app. There is no separate cookie policy and no consent banner. Whether
one is needed is a question for the lawyer.

---

## 4. Processors and where data goes

Region facts are marked. Nothing here was confirmed against a live account.

| Service | What it receives | Status | Region or location | Contract needed |
| :--- | :--- | :--- | :--- | :--- |
| Neon (PostgreSQL) | Entire database | Chosen (old product used it) | **Decided "Mumbai" in `sales-backend.md`** ("Cloud Run and the database are in Mumbai"). Not verified deployed. The creativlab product used Neon `aws-ap-southeast-1` (Singapore) | DPA |
| Google Cloud Run | Every request and response; container logs | Chosen | Decided Mumbai (Assumption: `asia-south1`). The creativlab product used `asia-southeast1` (Singapore) | Google terms and DPA |
| Google Cloud Tasks and Scheduler | Job ids (public ids) and schedule calls | Chosen | Set by `CLOUD_TASKS_LOCATION` (unset in repo) | Google terms |
| Google Secret Manager, Artifact Registry | Secrets; images (no personal data) | Chosen | Unset | Google terms |
| Google Cloud KMS | Signing requests for licences (no personal data except the holder name inside the signed record) | Spec only | Unset | Google terms |
| Google, GitHub, Claude and ChatGPT sign-in (OAuth) | The sign-in request; we get the provider's account id, a verified email and a name (GitHub: primary verified email, name). Tokens are used once and never stored | Built, each off until the Owner sets a client id (ChatGPT: selected partners only) | Provider's own regions | Each provider's developer terms |
| Cloudflare R2 | All private files: PDFs, slips, photos, archives, release copies, KYC documents (spec) | Chosen | R2 region `auto`; no jurisdiction set in config (Assumption) | Cloudflare DPA |
| Cloudflare (edge, DNS, CDN, Turnstile) | All web and API traffic and addresses; Turnstile gets the token and client address | Chosen (headers `cf-ipcountry`, `cf-connecting-ip`) | Global network | Cloudflare DPA |
| Razorpay | Order amount, currency, our receipt reference; the payer enters card, UPI or bank details in Razorpay's window | Built, **test keys only**; off by default | India | Merchant terms; Razorpay privacy notice |
| SMTP provider | Every mail: recipient address, name, content, links | **Not chosen** (suggested `smtp.hostinger.com`) | Unknown | DPA |
| SMS provider | Phone number and code text | **Not chosen** | Unknown | DPA; DLT registration for India |
| ID-verification provider | Aadhaar number, OTP, verified name, date of birth, photo, address, signed payload | **Not chosen**; owner named `apitxt.com` | Provider says India (unverified) | DPA, UIDAI authorisation evidence |
| GitHub | Our read of selected repositories and release files | Spec only | GitHub (US, Assumption) | GitHub terms |
| WhatsApp (Meta) | Text typed in the contact form, by the visitor's own browser | Built (link only) | Meta | None from us; visitor's own relation |
| WhatsApp Business Platform, email marketing provider | Campaign recipients and text | Spec only, later | Unknown | DPA |
| `open.er-api.com` | Our server's address only | Built | Unknown | Terms |
| Termly | Data subject requests made through the link in the old privacy page | Legacy page | Unknown | Not an agreement we hold (Assumption) |

---

## 5. Retention summary (what exists today)

| Data | Retention today |
| :--- | :--- |
| Account data | Until account deletion |
| Billing, payment, quotation and acceptance records | None defined; they stay after account deletion |
| Audit log with full IP | For ever, tamper-proof |
| Activity events | 90 days (30 to 365); then a monthly archive for ever unless a limit is set |
| Client sign-in list | 90 days |
| Known device and country markers | 400 days unseen (newest of each kind stays); not removed with the account |
| Invitations | 7 days valid plus 30 days |
| Jobs | 90 days after done |
| Download links | 1 day after expiry |
| Revoked API keys | 90 days |
| Quotation code address | 1 day |
| Sessions | 24 hours |
| KYC evidence (spec) | Unset; no purge until the lawyer answers |
| Marketing consent (spec) | Relationship plus a period to be set |
| Marketing delivery rows (spec) | 13 months |
| Backups | **None defined** |
| Legal basis for retention, tax law periods | **None recorded** |

---

## 6. Backups

- The repository defines no backup, restore test or backup retention.
- Neon and R2 have their own history and recovery features. Their exact settings, regions and
  retention were not checked (Assumption).
- Activity archives are a log copy, not a backup.
- The KYC spec asks that the evidence key be kept apart from the database backups' key.
- The old privacy page says data in backup archives is isolated until it can be deleted.
  The platform has no process that does this.
- Open fact: how a deleted account's data is removed from provider-side history.

---

## 7. Children's data

- No age is asked at sign-up. Date of birth is optional and the year is optional.
- No parental consent flow exists.
- KYC (spec) rejects a date of birth under 18.
- The published privacy page says the services are not for under 18, and "by using the Services,
  you represent that you are at least 18 or that you are the parent or guardian".
- Assumption: a child could still open an account unnoticed. The product sells software projects
  to businesses and adults.

---

## 8. User rights flows

| Right or duty | What exists today | What is missing |
| :--- | :--- | :--- |
| Access | The panel shows profile, organizations, bills, receipts, own recent sign-ins | No full personal-data copy. No request flow. No answer about staff views of the client |
| Correction | Client edits name, phone, language, billing details, birthday. Staff can change billing data | After KYC (spec) the legal name and date of birth are frozen; staff-assisted change only |
| Export | Payment report export (`GET /organizations/{pid}/payments/export`, logged as `data_exported`). The panel's own button still builds its file in the browser | No export of all personal data. No machine-readable bundle |
| Deletion | **Built**: password plus mailed 6-digit code. Removes user row, photo, memberships, open codes, sessions. Blocked while the person is the only owner of an organization with other members, or the only member with money in the balance or a bank transfer waiting. Confirmation mail afterwards | Payment, balance, quotation, audit records stay (organization name may be the person's own name). Full IP stays in the audit row. No way for a lead or a visitor to ask. No way to ask for deletion of KYC evidence (spec). Backups not handled. No "what is kept and for how long" schedule |
| Consent withdrawal | Birthday-mail switch. Social login only unlinks by deleting the account. Phone: change or remove the number | No consent record table yet. Marketing consent and unsubscribe are spec only. No withdrawal of KYC consent. No consent for terms at sign-up beyond the text "By continuing you agree to the Terms and Privacy" |
| Grievance contact | Old privacy page: the private company Gmail address and a postal address in Tripura. Footer: `support@arknox.in` | **No named grievance officer** anywhere in the platform. No timeline. No complaint log. No mention of the Data Protection Board of India or any regulator |
| Notice at collection | A one-line terms and privacy link under sign-up (`auth_agree`) | No notice per purpose. No notice screens in Hindi or Arabic that are lawyer-approved |
| Terms acceptance record | Not stored for sign-up | No version, time or address kept |
| Complaint about content | Terms page (Termly) has a copyright notice section | n/a |

---

## 9. Breach handling

What exists:

- Security signals: `sign_in_new_device`, `sign_in_new_country`, `sign_in_failed_repeated`,
  `code_failed_repeated`, `access_denied_repeated` (Owner reads them).
- A mail to the client on a sign-in from a new country.
- Append-only audit log of staff actions and views of client data.
- Security review notes: `company-docs/security-findings-2026-12-24.md` (git-ignored). Several
  findings are fixed in code and in `docs/specs/deploy-hardening.md`. Some deploy items are still open
  (Cloud Run ingress, Cloudflare rules, headers, budgets).

What is missing:

- No incident response plan, owner, contact tree, or severity scale.
- No breach register.
- No notice templates for clients, the regulator or the Data Protection Board of India (named only as a question).
- No process for the CERT-In reporting window (Assumption: CERT-In directions exist and have a short window; the lawyer must confirm).
- No contact path for security researchers (no `security.txt` found).
- No test of restoring a backup.
- The old site served KYC files on public URLs, and the old dump and 12 files are in the old
  repository. Whether that is a past incident the lawyer should assess is an open question.

---

## 10. Data localisation facts

- Planned location of the API and the database: Mumbai (decision in `sales-backend.md`). Not verified as deployed.
- Private files: Cloudflare R2, region `auto`. No fixed country.
- Cloudflare edge handles traffic worldwide.
- Mail, SMS and ID-verification providers are not chosen. Their countries are unknown.
- The published Terms say the services are "hosted in India, United States, Japan, Indonesia and
  Singapore" and ask users to consent to transfer to those countries. This is the Termly default
  text and does not match the plan.
- The ID provider says data is kept in India (unverified).
- Payments by Razorpay: India. Foreign currency handling is not decided (international gateway is a later decision).
- Staff may open client data from anywhere. Cross-border access by staff is not controlled by region.
- Backups: location unknown.

---

## 11. Gaps in one list (facts only)

1. Retention rules for billing, quotations, acceptance, audit, KYC, store logs and leads are not set.
2. Full IP is kept in three places and the audit copy is never deleted.
3. A lead has no way to ask for deletion.
4. No personal-data export and no access request flow.
5. No grievance officer, no regulator mention, no breach plan.
6. No consent record for terms, privacy, marketing, KYC (spec) or testimonials.
7. No backup rule. Deletion does not reach provider-side history.
8. SMTP, SMS and ID-verification providers are not chosen, so no processor agreements exist.
9. Published pages claim facts the platform does not match (see the brief, section on existing pages).
10. The Aadhaar number is not stored by default, but the owner asked to keep it. The vault design exists and stays OFF.
11. Known-sign-in markers (device hash, country, person pid) are not removed when an account is deleted.
12. Testimonials, portfolio client names and photos have no recorded permission.
