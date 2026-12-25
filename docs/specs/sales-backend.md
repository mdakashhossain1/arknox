# Leads, clients and quotations: technical design

Status: all twelve steps of the build order are built (steps 1 to 11 on 2026-12-19, the client
page of step 12 on 2026-12-20). "Built so far" and the sections after it say what each step
does. Not proven yet: the image with Tectonic ("Image" below) and the R2 bucket, which wait for
a build and an account outside this repository. Covers step 2 of the order in `sales-documents.md`. Screens and
decisions D1 to D16 are in `sales-wireframe.md`. Questions for the user are at the end.

## Recommendation

Build it inside the existing API and database. Compile PDFs with the Tectonic command line
program, shipped in the API image with its support files already cached and run offline as a
child process. Compile a quotation once, when it is issued, and keep the file in a private
Cloudflare R2 bucket through Loco storage, so the public page never compiles anything. No new
service, queue or database.

## What has to exist first

As it was when this was designed (2026-12-13). All of it is built since.

| Needed | State today | Effect |
| :--- | :--- | :--- |
| Billing commands (`billing::projects::create`) | being built | accept-to-project waits for them |
| Mail: purposes, shared layout, sending with attachments (`email.md`) | screen only | Loco's mailer cannot attach a file. Send through `lettre` (already a Loco dependency) with `mrml`. If the email API is not ready, use one sender from `MAILER_*` behind the same function |
| Bank account storage (D12) | screen only | billing adds it here, see build order |
| A client claiming an organization by email (billing decision 3) | not built | part of this slice |

## Core and service

| Part | Owner |
| :--- | :--- |
| Sessions, permissions, step-up, audit (exist) | Platform core |
| Clients (organizations plus their profile), company facts, certificates, private files, PDF renderer, mail | Platform core; invoices will use them too |
| Projects, instalments, tax rate, bank account | Billing |
| Leads, quotations, versions, view link, acceptance | Sales service |

Sales calls billing only through functions (`projects::create`, tax rate, bank details) and
never reads billing tables.

**Deploying alone later.** Sales owns its tables and keeps `project_pid` with no foreign key.
To run alone it would need from core an internal session and permission check, a client
lookup, company facts, mail and audit intake; and from billing an internal "create project"
call with the quotation `pid` as its idempotency key, so acceptance becomes a retried two-step.
The renderer can move with it, since it is the same binary and image. Build none of this now.

Leads are the company's own records and have no organization until a client exists. This is
the one exception to "every row belongs to an organization"; all access is by staff permission.

## Code layout (in `apps/api/src`)

| Path | Holds |
| :--- | :--- |
| `pdf.rs`, `pdf/latex.rs` | run Tectonic; the only way to put text into LaTeX |
| `rich_text.rs` | sanitise HTML, turn it into LaTeX |
| `files.rs` | upload checks, storage |
| `sales.rs`, `sales/quotations.rs` | totals, tax split, issue, accept |
| `controllers/admin/{clients,company,leads,quotations}.rs` | staff routes |
| `controllers/quotation_link.rs` | public routes |
| `dtos/sales.rs` | request and response types, `ts-rs` |
| `workers/sales_mail.rs` | quotation, code and confirmation mail |
| `templates/pdf/` | preamble, warm-up document |

## Clients

A client is an `organizations` row, the same record that projects and balances already use.

| | With account | Without account |
| :--- | :--- | :--- |
| Has members | yes | no |
| Email | the Owner's login email, not editable here | `organizations.billing_email` |
| Created by | registering | staff, through `create_for_client` |

- Sales details (legal name, contact, address, tax id) go in `client_profiles`, one row per
  organization, created on first save. The legal name never renames the client's workspace.
- A lead needs no client. A quotation does: the builder adds or picks one.
- Matching an email: `billing_email` first, then a **verified** user's owned organization (the
  oldest if several). An email held only by an unverified sign-up answers `email_unverified`
  rather than linking a stranger's organization to the client.
- **Claiming.** When a user verifies an email (verify link with a session or the password, or a
  password reset; `account-extras.md`, "Email check"), make them Owner of the organization that
  has it as `billing_email` and has no members.
- A quotation, invoice or acceptance keeps a copy of the client's details, so later edits
  change nothing already issued.

## Tables

Raw SQL migrations, like billing. Times are `timestamptz` UTC, days are `date`, actors are
copied as `by_pid` and `by_name`. Money is `bigint` minor units. "Today" is billing's day.
Every table referred to from outside has a `pid`.

### Core

| Table | Columns that matter |
| :--- | :--- |
| `files` | `pid`, `kind`, `storage_key` unique, `name`, `content_type`, `size`, `sha256`, actor, `created_at` |
| `company_profile` | one row (`id = 1`): legal and trade name, business type, address, city, region, PIN, country, website, email, phone, `logo_file_id?`, `signature_file_id?`, signer name and role, `signature_on`, `default_terms` (HTML) |
| `certificates` | `pid`, `name`, `number`, `valid_from?`, `valid_until?`, `next_audit_on?`, `file_id?`, `on_documents` |
| `client_profiles` | `organization_id` primary key, `legal_name`, `contact_name`, `phone`, `country` (ISO code), `region`, `tax_id`, `address` |

### Billing

`bank_account`, one row: holder, bank, number, IFSC, UPI, SWIFT, instructions, `on_documents`.

### Sales

**leads**: `pid`, `title`, `contact_name`, `email?`, `phone?`, `country?`, `source` (check
`website`, `referral`, `tender`, `gem`, `other`), `tender_ref?`, `value?`, `currency?`,
`status` (check `new`, `talking`, `quoted`, `won`, `lost`), `lost_reason?`,
`requirements_html`, `organization_id?`, `created_at`, `updated_at`.

**lead_files**: `lead_id`, `file_id`.

**quotations**: `pid`, `number?` unique, `organization_id`, `lead_id?`, `current_version?`
(latest issued), `sent_to?`, `token_hash?` unique, `token_sealed?`, `link_expires_on?`,
`viewed_at?`, `last_viewed_at?`, `view_count`, `withdrawn_at?`, `accepted_at?`,
`accepted_on?`, `accepted_version?`, `accepted_via?` (`link`, `staff`), `accepted_name?`,
`accepted_designation?`, `accepted_method?`, `accepted_reference?`, `accepted_note?`,
`accepted_ip?`, `proof_file_id?`, `project_pid?` unique, `created_at`.

**quotation_versions**: `quotation_id`, `n`, `revision`, `title`, `currency`, `valid_until`,
`language`, `content` (jsonb: items, stages, scope sections, terms, discount, tax mode, what
to show on the PDF), `tax_rate_bp`, `tax_kind` (`cgst_sgst`, `igst`), `subtotal`, `discount`,
`tax`, `total`, `snapshot?` (jsonb: company, client, bank, certificates), `pdf_file_id?`,
`issued_at?`, actor. Unique `(quotation_id, n)`; at most one unissued version per quotation.

**quotation_counter**: one row, `last integer`.

**quotation_codes**: `quotation_id`, `pid`, `email`, `code_hash?`, `attempts`, `expires_at?`,
`used_at?`, `created_at`.

**quotation_activity**: `pid`, `quotation_id`, `kind` (`issued`, `email`, `opened`, `link`,
`accepted`, `withdrawn`), `email?`, `mail_state?` (`queued`, `sent`, `failed`), `by_name`,
`created_at`.

Triggers: an issued version cannot be updated or deleted; a numbered quotation cannot be
deleted; an accepted one cannot change its acceptance columns.

## Totals and tax

All integer, using `money.rs`.

1. Line amount is `half_up(quantity x rate / 100)`, quantity stored in hundredths (1.5 hours is
   150). A monthly line uses the months as quantity (D5).
2. `taxable = sum of lines - discount`; it must pass `is_amount`. One discount, stored as an
   amount (D15).
3. `tax = money::tax(taxable, rate)`, rate from billing's tax setting (1800). `total = taxable + tax`.
4. Kind: client in India with the company's region gives CGST and SGST; anything else gives
   IGST, including abroad (D4, until the CA answers). CGST is `tax / 2` rounded down and SGST
   is the rest.
5. Stages are before tax and their sum is at most `taxable`; a stage below zero, which rounded
   percentages of a tiny amount could leave, is `over_total` too. The PDF shows tax per stage as
   billing will charge it, `money::tax(stage, rate)`. Stage taxes can differ from the
   quotation's tax by at most 1 minor unit per stage; the PDF says so when they do.

The browser may compute the same for display; the saved figures are the server's.

## Lifecycle

Status is derived, never stored: `accepted`; else `withdrawn`; else `draft` (nothing issued);
else `expired` (today after `valid_until` or `link_expires_on`); else `viewed` or `sent`.

**Save.** Only the unissued version is editable. The request carries `revision`; a mismatch is
`stale`.

**Issue** (send, download or copy link, D6), in one transaction:

1. Lock the quotation. Check everything required: client name, address, country, region for
   India, email; company facts; at least one item; schedule within the total; `valid_until` not
   past. Missing things answer `incomplete` with their keys.
2. If it has no number, `UPDATE quotation_counter SET last = last + 1 RETURNING`.
3. Take the snapshot, compile, store the PDF, mark the version issued, set `current_version`,
   clear the views (`viewed_at`, `last_viewed_at`, `view_count`), set the lead to `quoted`.

The counter lock is held while compiling. That serialises issuing for a few seconds, and in
return a failed compile rolls the number back, so numbers are gapless. Shown as `Q-0012`, from
`number`, never the row id. A file left by a rolled back issue is overwritten next time.

An expired certificate, or one switched off, is not in the snapshot.

**New version** copies the latest into an unissued one. The client keeps seeing the issued one.
**Duplicate** makes a new unnumbered quotation. **Withdraw** ends it. **Delete** works only
while unnumbered. A link's expiry starts as `valid_until` and can be changed in the send popup.

## Accept and create the project

One function for both routes, in one transaction: lock the quotation row, then
`billing::projects::create` (which takes the organization's money lock).

| `NewProject` | From the quotation |
| :--- | :--- |
| `client` | the existing organization |
| `name` | the title (staff may change it); titles are limited to the project name rule, 2 to 150 characters without `<` or `>` |
| `currency`, `amount` | the version's currency and `taxable` |
| `instalments` | one per stage; due is the acceptance day, empty (milestone) or the date |
| `advance` | none; no money is marked received |
| key | the quotation `pid`, so a retry or a double click makes one project |

Two changes to billing are needed:

- `NewProject` accepts a tax rate, taken from the version instead of the current setting.
- `create` requires a staff actor today. For a client's acceptance it must accept none and
  write the nil `by_pid` with an empty name, as server tasks already do.

Then set the acceptance columns and `project_pid`, delete any unissued version, set the lead to
`won`, write activity and audit, and queue both confirmations. If anything fails, neither the
acceptance nor the project is written.

Staff acceptance needs a reference or a proof file (D9) and a date not after today; it may be
recorded after expiry. A client's acceptance needs an unexpired, unrevoked link, the current
version number and a valid code.

## Private files

| | |
| :--- | :--- |
| Where | a private R2 bucket (no public URL), Loco `storage` with the S3 driver and `aws::with_endpoint`; local folder in development, memory in tests |
| Why not the server disk | Cloud Run's disk is memory and is lost when the instance stops |
| Upload | multipart through the API. PDF, PNG, JPEG; lead files also DOCX and XLSX; checked by content, not extension; 10 MB; 20 files per lead |
| Images | logo and signature PNG or JPEG, at most 4000 px a side (XeTeX takes no SVG or WebP), whole to their end: a picture cut short answers `file_type`; the bytes are kept as uploaded |
| Download | only through an API route that checks access; `Content-Disposition: attachment`, `nosniff`. No signed URLs |
| Keys | random; never built from a file name |

Two limits in the code today block uploads and large forms: `limit_payload` is 1 MB, and
`staff_access::gate` reads at most 64 KB. Give upload routes 11 MB and quotation and lead saves
256 KB, per route; keep the defaults elsewhere.

No virus scanner in this slice: only staff upload, and files are only ever downloaded.

## PDF

### Engine

Tectonic 0.17.0 (27 July 2026, MIT; XeTeX based). Run the official static **musl** binary,
pinned by checksum; the glibc build is reported to need a newer glibc than Debian bookworm has.

The command line rather than the Rust crate: a hung or crashed compile can be killed, XeTeX
keeps global C state that a failed run can leave dirty, and the API does not gain a large C
build.

- **Image.** A build stage runs a checked-in warm-up document that loads every package, font and
  script the templates use, then copies the cache into the final image
  (`TECTONIC_CACHE_DIR`). Also copy the fonts and add `fontconfig-config`.
- **Run.** `tectonic -X compile --untrusted --only-cached` in a fresh temporary folder that is
  removed afterwards. `--only-cached` means no network. Child environment cleared except the
  cache path and `HOME`. On Linux under `prlimit` (util-linux; 60 s of processor time, 2 GiB of
  address space, 64 MiB files), 30 second timeout, kill on drop. One compile per instance at a time; wait 30 seconds, then `pdf_busy`.
- **Tools production needs**: the Tectonic program and the eight Noto font files of `FONTS`
  (`fonts_dir`). The API Dockerfile already installs both (Tectonic 0.17.0 with a warmed cache,
  `fonts-noto-core` copied to `/usr/share/fonts/truetype/noto`), so no Dockerfile change was
  needed. A machine without them (such as a Windows dev machine) answers `503 pdf_unavailable`
  with a reference, and the server log names the missing program or font folder. Documents
  cannot be made there; set `settings.pdf.tectonic` and `fonts_dir` to use a local install.
- **Failures** answer `pdf_failed` with a reference; the TeX log goes to the server log only,
  and never to the browser.
- **Development on Windows** uses a locally installed Tectonic, path from settings.

### Safety of text

`--untrusted` switches off shell escape. **It does not stop TeX from reading files**, so escaping
is the real control and the rest is a second wall.

- Templates are part of the program. No template editor in this slice.
- The document is built by a small builder whose only way to add a string is escaping it.
  Values are never pasted into a template.
- Escape ``\ { } $ & # ^ _ % ~``, write `[`, `]` and `*` in braces so they cannot become
  arguments, drop control and bidi override characters, turn newlines into spaces or breaks.
- Images are passed as server-named copies in the compile folder, never as user names or paths.
- On Linux the API marks itself not dumpable at start (`rustix`), so the child cannot read the
  parent's secrets from `/proc`. Test this on Cloud Run.

**Rich text.** Sanitise with `ammonia` on save (required by `admin.md`), allowing only what the
editor produces: `p`, `br`, `h2`, `h3`, `strong`, `em`, `u`, `ul`, `ol`, `li`, `blockquote`,
`a[href]` (`http`, `https`, `mailto`). Sanitise again before rendering, then walk the parsed
tree (`scraper`): each element maps to one fixed LaTeX form, each text node goes through the
escaper, anything else contributes its text only. Links are percent-encoded before `\href`.
Lists deeper than 3 levels are flattened.

### Template and fonts

From the packages file: A4, `geometry`, ruled grid tables, centred page number, logo and title
box; `longtable` with a repeated header; `enumitem`, `hyperref`; `fontspec` for fonts. Drafts
carry a DRAFT stamp. Empty blocks are left out and numbering closes up.

- Noto Sans, Noto Sans Devanagari and Noto Naskh Arabic (SIL OFL), loaded by file name.
- The rupee sign is in Noto Sans. Money columns are written with the ISO code anyway
  (`INR 2,40,000.00`: Indian grouping for INR, thousands otherwise, digits from `money.rs`).
- XeTeX has no font fallback and drops missing characters silently. The builder splits text by
  script and selects the font; a character no font covers is `unsupported_characters`, not a
  blank.
- **Hindi** shaping goes through HarfBuzz and is expected to work. **Arabic** also needs the
  `bidi` package, and right-to-left tables are the risk. Neither is proven with Tectonic. Ship
  English documents first; Hindi and Arabic text typed into fields must render correctly;
  offer them as document languages only after approved samples.

### Size, time and memory

Not measured. Step 1 of the build measures them; these are planning figures.

| | Estimate | Basis |
| :--- | :--- | :--- |
| Added to the image | 80 to 150 MB | binary under 20 MB as packaged elsewhere, one project's warm cache about 57 MB, plus fonts |
| Compile time | 2 to 6 s warm | the same project reports about 2 s for its document |
| Instance | 1 vCPU, 1 GiB | temporary files also use memory |

Licences: Tectonic MIT, parts from XeTeX and TeX under their own permissive licences, TeX Live
support files mostly LPPL, fonts OFL. The image is private and only PDFs leave it.

## Public view and accept

Page `/q#<token>` in the panel app (D10), outside sign in, with `noindex`,
`Referrer-Policy: no-referrer`, no third-party scripts.

- Token: 32 random bytes. Look up by `token_hash` (`identity::token_hash`). Also keep it sealed
  with the existing `Keyring` so staff can copy it again (D7). After a key is dropped, old links
  still open; copying or sending makes a new one, which ends the old link and its codes.
- One link per quotation, showing the latest issued version. Revoke clears it.
- The API takes the token in the body, never in a URL, so it stays out of API logs.
- Unknown, revoked and withdrawn all answer the same `link_unavailable`.
- The response holds only what the page shows: no ids, staff names, lead data or full email.

**Code** (D11): 6 digits, sent to `sent_to`, else the client's email; shown masked. Keyed hash
only, 10 minutes, 5 tries, one use. The worker makes the code, so none sits in the queue.
A new code kills the old one. At most 1 a minute and 5 a day per quotation.

| Abuse | Control |
| :--- | :--- |
| Guessing a link | 256-bit token; per IP limit |
| Guessing a code | 5 tries a code, 5 codes a day; atomic attempt count before checking |
| Mail bombing | the recipient is fixed; the per quotation limits above |
| Forcing compiles | public routes serve the stored file and never compile |
| Flooding | `rate_limit::apply_coded` with its own counters (burst 10, then 1 per 6 s, per instance); set a Cloud Run maximum instance count |
| Forwarded link | the code goes to the client's address, not to whoever has the link |
| Cross-site posts | existing `forgery_protection` in header mode |

A view sets `viewed_at` and counts; one `opened` activity row an hour at most.

## Permissions and audit

| Action | Permission | Code |
| :--- | :--- | :--- |
| Leads, clients, quotations, acceptance | `Billing` (Owner, Finance) (D14) | no |
| Company facts, signature | `ManageSettings` (Owner) | yes (D13) |
| Logo, certificates, default terms | `ManageSettings` | no |
| Bank account | `ManageSettings` | yes |

Support gets 404, as elsewhere. Staff routes use `gate` behind the admin proxy and lock the
staff row before writing.

Audit, in the same transaction, with IP and the quotation number or lead title as target:
`lead_created`, `lead_updated`, `lead_file_changed`, `client_saved`, `quotation_issued`,
`quotation_sent`, `quotation_link_changed`, `quotation_withdrawn`, `quotation_accepted` (with
amount; a client acceptance has no staff actor and names the signer in `reason`), and
`settings_updated` with target `company`, `signature`, `certificate` or `bank`. Each new name
goes into `audit_logs.rs`, the admin `auditActions` and en, hi, ar messages. Draft saves and
views are not audited. Never log tokens, codes or bank numbers.

## Endpoints

JSON in camelCase, errors `{"error": "<code>", "description": "..."}`. Every route can answer
`not_found` and `invalid_request`. Writes answer `{}` unless shown. Lists take `page`,
`pageSize` (max 100) and `q`.

### Staff, under `/api/v1/admin`

| Method and path | Screen and body | Response | Errors |
| :--- | :--- | :--- | :--- |
| GET `/clients` | 3; `account=all,yes,no` | page with country, account, projects, owed | |
| GET `/clients/match?email=` | 1, 3 | client or null | `email_unverified` |
| POST `/clients` | 3 | `{pid}` | `client_exists`, `email_unverified`, `invalid_name`, `invalid_tax_id` |
| GET, PUT `/clients/{pid}` | 3 | `Client` | `invalid_tax_id` |
| GET `/leads` | 1; `tab`, `source` | page with tab counts | |
| POST `/leads` | 1 | `{pid}` | `invalid_name`, `invalid_amount`, `invalid_currency` |
| GET, PATCH `/leads/{pid}` | 2; fields, status, requirements | `Lead` | `lost_reason_required` |
| POST `/leads/{pid}/files` | 2; multipart | `File` | `file_too_large`, `file_type`, `file_limit` |
| GET, DELETE `/leads/{pid}/files/{fpid}` | 2 | file, `{}` | |
| GET `/quotations` | 4; `tab`, `client`, `lead` | page with tab counts | |
| POST `/quotations` | 5; client, lead, content | `Quotation` | the save errors below |
| GET `/quotations/{pid}` | 8; with versions, activity, link state, missing list | `Quotation` | |
| PUT `/quotations/{pid}/draft` | 5; content, `revision` | `Quotation` | `stale`, `locked`, `invalid_amount`, `invalid_currency`, `over_total` |
| DELETE `/quotations/{pid}` | 4; unnumbered only | | `locked` |
| POST `/quotations/{pid}/preview` | 6 | PDF | `pdf_failed`, `pdf_busy`, `unsupported_characters` |
| POST `/quotations/{pid}/issue` | 8 | `Quotation` | `incomplete`, preview errors |
| GET `/quotations/{pid}/versions/{n}/pdf` | 6, 8 | PDF | |
| POST `/quotations/{pid}/send` | 9; `to`, `cc`, `subject`, `message`, `attach`, `linkExpiresOn`; issues first | `Quotation` | `invalid_email`, `no_sender`, issue errors |
| POST, DELETE `/quotations/{pid}/link` | 8; create or copy, revoke | `{url}`, `{}` | issue errors |
| POST `/quotations/{pid}/versions` | 8 | `Quotation` | `locked` |
| POST `/quotations/{pid}/duplicate` | 4, 8 | `{pid}` | |
| POST `/quotations/{pid}/withdraw` | 8 | | `locked` |
| POST `/quotations/{pid}/acceptance` | 10; multipart: version, date, method, reference, proof, note, project name | `{projectPid}` | `proof_required`, `already_accepted`, `locked`, `version_changed`, `invalid_name`, file errors |
| GET, PUT `/settings/company` | 12; facts, default terms, `code` | `Company` | `invalid_code`, `too_many_attempts`, `invalid_tax_id` |
| PUT, DELETE `/settings/company/logo`, `.../signature` | 12; multipart, `code` for signature | | file and code errors |
| GET, POST `/settings/certificates`; PUT, DELETE `.../{pid}`; GET `.../{pid}/file` | 12 | `Certificate` | file errors |
| GET, PUT `/settings/bank-transfer` | Payments; `code` | `Bank` | code errors |

`send` with a repeated `Idempotency-Key` sends nothing new. Creating a quotation requires that
header too; accepting one does not, since the quotation's own `pid` is the key ("Staff
acceptance, step 9").

### Public, under `/api/v1/sales/quotation-link`, all `POST`

| Path | Request | Response | Errors |
| :--- | :--- | :--- | :--- |
| `/view` | `token` | summary, `state` (`open`, `expired`, `accepted`) with date and signer | `link_unavailable` |
| `/pdf` | `token` | PDF | `link_unavailable`, `expired` |
| `/code` | `token` | masked email | `link_unavailable`, `expired`, `already_accepted`, `too_many_attempts` |
| `/accept` | `token, version, code, name, designation, agreed` | `{}` | above, `version_changed`, `invalid_code`, `invalid_name` |

### Error codes

| HTTP | Codes |
| :--- | :--- |
| 400 | `invalid_request`, `invalid_name`, `invalid_amount`, `invalid_currency`, `invalid_email`, `invalid_tax_id`, `invalid_code`, `file_type`, `proof_required`, `lost_reason_required`, `unsupported_characters` |
| 404 | `not_found`, `link_unavailable` |
| 409 | `client_exists`, `email_unverified`, `stale`, `locked`, `over_total`, `incomplete` (with `missing`), `already_accepted`, `version_changed`, `expired`, `file_limit`, `no_sender`, `idempotency_mismatch` |
| 413 | `file_too_large` |
| 429 | `too_many_attempts` |
| 500, 503 | `pdf_failed` (with `reference`), `pdf_busy`, `pdf_unavailable` (with `reference`) |

## Background jobs

| Job | Carries | Does |
| :--- | :--- | :--- |
| Quotation mail | activity `pid` | layout mail with the View button and the stored PDF; marks `sent` or `failed` |
| Acceptance code | code `pid` | makes, stores and mails the code |
| Acceptance confirmation | quotation `pid` | mails the client and staff |

Loco's queue now, Cloud Tasks later through the one interface of `jobs.md`. Each does nothing if
already done. No schedule: expiry and certificate warnings are worked out when read. SMTP only
tells that the server took the mail, so the activity says Sent, not Delivered (the wireframe
says Delivered).

## Third parties and cost

At a few hundred quotations a month the expected bill is zero apart from anything over the free
image storage. Prices from web search on 2026-12-13; confirm before deploy.

| Service | Free | Beyond it | Notes |
| :--- | :--- | :--- | :--- |
| Cloudflare R2 | 10 GB-month, 1 M writes, 10 M reads, no egress fee (Standard) | $0.015 a GB-month | files; Google may charge Cloud Run's egress on uploads to it |
| Cloud Run | 180,000 vCPU-s, 360,000 GiB-s, 2 M requests a month | about $0.000024 a vCPU-s, $0.0000025 a GiB-s (third-party figures) | 1,000 compiles of 5 s use about 5,000 of each. A 1 GiB instance also raises the memory cost of ordinary requests |
| Artifact Registry | 0.5 GB | about $0.10 a GiB-month | the larger image; keep a cleanup policy of few versions |
| SMTP | provider not chosen | unknown | |
| Tectonic, fonts | free | | |

Secrets added: R2 access key and secret, limited to the one bucket.

Sources: [Tectonic compile options](https://tectonic-typesetting.github.io/book/latest/v2cli/compile.html),
[releases](https://github.com/tectonic-typesetting/tectonic/releases),
[R2 pricing](https://developers.cloudflare.com/r2/pricing/),
[Cloud Run pricing](https://cloud.google.com/run/pricing),
[Artifact Registry pricing](https://cloud.google.com/artifact-registry/pricing).

## Crates and features

`ammonia`, `scraper`, `mrml`, `lettre`, `rustix`; Loco `storage_aws_s3`; axum `multipart`;
tokio `process`. Run `cargo add` and `cargo audit` to confirm versions and feature names.

## Tests to write first

Totals:

1. Line and total rounding; quantity 1.5; discount equal to or above the subtotal is refused;
   overflow and currency outside the list are refused; JPY.
2. Tax split: same region, other state, abroad; odd tax gives CGST one less than SGST; the two
   always sum to `tax`.
3. Stages above `taxable` refused; stage taxes equal what billing then charges.

Numbering and versions:

4. Twenty parallel issues give consecutive numbers; a failed compile uses none; deleting drafts
   leaves no gap; a new version keeps the number.
5. An issued version cannot be updated or deleted, also by SQL; changing company, client or
   certificates later changes neither its PDF nor its summary.
6. Stale revision is refused; expired and switched-off certificates are left out.

Acceptance:

7. Creates one project with the taxable amount, the version's tax rate and the stages; lead
   `won`; no payment.
8. Twice, in parallel, and staff against client: one project.
9. A billing failure leaves the quotation unaccepted.
10. Expired, revoked, withdrawn, old version, wrong, used, expired or sixth-try code: refused,
    nothing written. Twenty parallel guesses stay within 5.
11. Staff without reference or proof refused.

PDF (run in the real image):

12. Every LaTeX special and hostile strings (`\input`, `\write18`, `^^5c`, unbalanced braces)
    print as text, in every field and in rich text and link targets.
13. A test-only raw document cannot run a shell or read the parent's environment; timeout and
    output size limits hold.
14. Warm-up and fixtures compile with no network; rupee, Devanagari and Arabic glyphs appear;
    an unsupported character is reported.

Access and files:

15. Support, customer session, no proxy header: 404 on every staff route. Company and bank
    changes without a fresh code change nothing.
16. Wrong content type, renamed file, oversized file and image refused; no file is reachable
    without access.
17. Public responses carry no row id, full email, staff name or lead data; `public_ids.rs`
    covers the new routes; the token appears in no log.
18. Claim: verified email only, only an organization without members.

## Build order

Each step ends with tests, review and, where marked, a security check. Start after the billing
project commands are committed; do not edit `billing.rs` while another agent works on it.

| # | Who | Step | Security |
| :--- | :--- | :--- | :--- |
| 1 | backend-builder | Renderer spike: image, warm-up, escaper, packages style sample with rupee, Hindi and Arabic; measure size, time and memory on Cloud Run; tests 12 to 14. **The user approves the sample.** | yes |
| 2 | database-engineer | Core tables, `bank_account`, entities; schema tests | |
| 3 | backend-builder | Files and storage, company, certificates, bank, clients, claiming; body limits; tests 15, 16, 18 | yes |
| 4 | frontend-builder | Settings > Company, bank save, Clients | |
| 5 | database-engineer | Sales tables and triggers; test 5 | |
| 6 | backend-builder | Leads | |
| 7 | backend-builder | Totals, tax, drafts, preview, issue, numbering; rich text; tests 1 to 6 | |
| 8 | frontend-builder | Leads, lead, builder, list, preview, quotation; rename Customers to Clients | |
| 9 | backend-builder | Billing changes above, staff acceptance; tests 7 to 9, 11 | |
| 10 | backend-builder | Mail: layout, send, delivery state (with the email work) | yes |
| 11 | backend-builder | Public link, code, accept; tests 10, 17 | yes |
| 12 | frontend-builder | Send popup, record acceptance, `/q` page with the coss parts listed in the wireframe, en, hi, ar | |

## Questions for the user

| # | Question | Recommendation |
| :-- | :--- | :--- |
| 1 | If staff email the quotation to someone other than the client's address, who gets the acceptance code? | The address the latest version was emailed to; if never emailed, the client's address. Copy addresses never get it |
| 2 | Until the CA answers, may staff override the tax on a quotation? | No: "Automatic" only. The wireframe's menu gains zero rated after the CA answers |
| 3 | For the CA: is splitting an odd total into CGST and SGST that differ by one paisa acceptable, or must they be equal? | Keep the split, so quotation and project charge the same |
| 4 | Do quotation numbers run on for ever, or restart each financial year? Should the first one follow numbers you have already used? | Run on (`Q-0001`); tell us a starting number if you have one |
| 5 | The approved address is `/q/<token>`, which web host logs record. Change to `/q#<token>`? | Yes, as staff invite links already do |
| 6 | Cloud Run and database region (affects speed; not chosen yet) | Mumbai, with the database beside it; files stay in R2 |

## Decisions

Approved by the user on 2026-12-13; these settle the open business questions and win over any
text above.

- The acceptance code goes to the address the quotation was last emailed to, otherwise the
  client's address; never to copy addresses.
- Staff cannot override tax until the CA has answered.
- CGST and SGST may differ by one paisa; ask the CA.
- Quotation numbers run on from Q-0001 and do not restart each year.
- The public page is `/q#<token>`.
- Cloud Run and the database are in Mumbai.

Approved on 2026-12-19:

- Install Tectonic and make one sample quotation PDF with the rupee sign, Hindi and Arabic
  (build step 1). Quotations from step 7 on wait for the user's approval of that sample.
- Tax rules are not settled: the user is asking the CA about GST and tax outside India. Until
  then every tax line on a document is marked as a sample.
- The sample is approved (2026-12-19), with one change: the company logo at the top. The PDF
  shows the logo uploaded in Settings > Company, or else the ArKnox invoice logo of the legacy
  app (`assets/images/invoice-logo.png` on the `arknox-legacy` branch). Quotation work from
  step 7 on may start.
- Hindi and Arabic are offered as document languages in the builder (user, 2026-12-19), with
  the labels as written; no native speaker has checked them yet.


## Built so far (2026-12-19)

Steps 2 to 6: core tables, `bank_account`, entities; files and storage, company, certificates,
bank, clients, claiming, body limits; the admin Company, bank and Clients screens on the API;
sales tables and triggers; leads. The admin Leads screens use the API too. Where the build
differs from the text above, this is what the API does:

- `GET /clients` stays billing's client picker (`Client[]`). The paged list of clients is
  `GET /clients/list` (`account`, `status`, `attention`, `q`, `sort` `name` or `createdAt`,
  `dir`, `page`, `pageSize`), answering `{items, total, totalUnfiltered}` like the other admin
  lists. `status=suspended` lists the clients an Owner suspended
  (`admin-client-account.md`).
- `GET /settings/company` answers the whole Settings > Company screen: details, logo,
  certificates, the bank's name, ending and IFSC, signature and default terms.
- Default terms are saved with `PUT /settings/company/terms` and need no code, as the
  permissions table says.
- The signature is one multipart `PUT /settings/company/signature` with `name`, `role`,
  `show`, `remove`, `code` and an optional `file`; there is no `DELETE`.
- Showing the bank on documents is `PATCH /settings/bank-transfer` with `show` and `code`.
  The billing overview carries the bank account; staff without `ManageSettings` see only the
  last four characters of its number.
- Saving the bank account (`PUT /settings/bank-transfer`) ignores its `on` field (23 Dec 2026):
  client transfer reports are turned on or off only by `PUT /admin/bank-transfers/switch`,
  which has its own audit entry.
- `PATCH /leads/{pid}` takes exactly one of `details`, `status` (with `lostReason`) or
  `requirements`. Staff choose `new`, `talking` or `lost`; a won lead answers `locked`. A lead
  without a value answers no `currency`. Requirements are not audited, like drafts. Saving the
  details of a lead that has quotations keeps their client when `clientPid` is left out, and
  answers `locked` for another client.
- When an upload to the admin API is above its limit, the rest of it is read and thrown away first (at most 64 MB
  and 30 seconds), so that the client hears the answer. Closing early on a client that is still
  sending resets the connection, and Windows then drops the 413 it had already received
  (24 Dec 2026). The panel's own uploads (profile photo, transfer proof) still answer early.
- An image above 4,000 pixels a side answers `file_too_large`. A download keeps its name but
  always ends with the extension of the type found in its content.
- A route with a larger body (uploads 11 MB, lead saves 256 KB, terms 512 KB) checks the
  session before reading the body; a larger body then answers 413 with `file_too_large` on
  uploads and `invalid_request` on text.
- Every field is checked before an authenticator code is spent.
- Storage: memory in tests, the `storage/` folder in development, and a private R2 bucket in
  production (24 Dec 2026). `config/production.yaml` reads `R2_BUCKET`, `R2_ENDPOINT`,
  `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY`, and the app does not start without them. The
  cargo feature `r2` brings the S3 driver; only the image is built with it. Creating the bucket
  and a token limited to it is a release step for the user.

## Renderer sample (2026-12-19)

Step 1, up to the sample. Built in `src/pdf.rs`, `src/pdf/latex.rs`, `src/pdf/labels.rs`,
`src/pdf/quotation.rs` and `templates/pdf/`; the sample is
`cargo run --example quotation_sample -- out.pdf`. The user approved it, with a logo, on 2026-12-19.

- **Run.** Private (0700) folder under the temporary directory, removed on drop;
  server-named copies of the six Noto files; child environment cleared except `HOME` (the
  folder) and `TECTONIC_CACHE_DIR`; `--untrusted`; 30 second limit, after which the child is
  killed and waited for; one compile at a time, 30 seconds' wait, then `pdf_busy`; PDFs above
  20 MB refused. A failure logs only TeX's `!` lines, never the context lines that echo client
  and bank details. Settings are `settings.pdf` (`tectonic`, `bundle`, `fonts_dir`,
  `only_cached` on by default, `cache_dir`); fonts default to `/usr/share/fonts/truetype/noto`,
  which Debian's `fonts-noto-core` fills.
- **Text.** Every value goes through the builder: escaped, control and bidi characters dropped,
  split by script into Noto Sans, Noto Sans Devanagari and Noto Naskh Arabic. Arabic in
  left-to-right text is set with `bidi`'s `\RL`, with the digits and punctuation between and right
  after its words; Latin and Devanagari in right-to-left text with `\LR`, with a sign before them
  and brackets that close inside. Brackets outside are mirrored. Accepted characters are those the
  regular and bold fonts cover (an ignored test checks against `fc-query`); anything else answers
  `unsupported_characters`. TeX ligatures are off, so `--` and quotes print as typed. A run of
  more than 24 Latin characters without a space may break anywhere when it does not fit its line,
  so it stays in its table column. Blank lines at the start and end of a value are dropped. This
  follows the Unicode bidi algorithm for ordinary text, not for every case.
- **Long content.** Parties and items are `longtable`s and terms are not boxed, so they break
  across pages. The header (company name and registrations) does not; the API must cap the
  length of those fields when they are built.
- **Labels.** Document words are in `templates/pdf/labels/{en,hi,ar}.json`; a missing key fails
  a test. The Hindi and Arabic labels need a native speaker's check before they are offered.
- **Measured here** (not on Cloud Run): about 1.8 s a compile with a warm cache, about 180 MB
  peak memory, binary 26 MB.

Guessed, since the packages file is not in the repo: the layout (company name and
registrations left, a shaded title box right with number, dates and total; ruled grid tables;
terms in a framed box; signature line), the navy colour `#1F3A5F`, ISO dates, and "1 / 3"
page numbers. There is no logo file in the repo, so the name stands in for it. The client,
items and bank in the sample are made up.

Still open in step 1:

- **Image** (written 24 Dec 2026, not built yet). Tectonic's own bundle server
  (`relay.fullyjustified.net`) is blocked in the cloud computer, so the sample there was compiled
  by Tectonic 0.17.0 with a folder of TeX Live 2023 files from Ubuntu (`--bundle`). The API's
  `Dockerfile` pins Tectonic by checksum, warms the cache from the official bundle with the sample
  quotation in English, Hindi and Arabic, and compiles all three again in the finished image as
  the server's user, under `prlimit` and with no network; the build fails if one does not
  compile. Tectonic checks its server for a new bundle every seven days even with
  `--only-cached`, so the build dates the last check to 2100; a new bundle comes with a new image. The warm-up is the sample itself, so it always loads what the preamble loads. The first
  build must run where that server and Docker can be reached; measure the image size then.
- Marking the API not dumpable, test 13, and timing on Cloud Run.

## Quotations, step 7 (2026-12-19)

Built in `src/sales/content.rs` (checks and totals), `src/sales/quotations.rs` (drafts,
versions, numbering, issue, list), `src/sales/render.rs` (snapshot and PDF) and
`controllers/admin/quotations.rs`, with tests 1 to 6. Where the build differs from the text
above, or settles what it left open:

- The draft is the builder's `QuoteDocument` (`apps/admin/src/data/sales.ts`). Quantities are
  stored in hundredths and stage percentages in hundredths of a percent; a value with more
  than two decimals answers `invalid_amount`. Only `tax: "auto"` is accepted (staff cannot
  choose the tax until the CA answers).
- `POST /quotations` takes `{leadPid?, document}` and answers the whole `Quotation`, as do
  `PUT /quotations/{pid}/draft` (`{revision, document}`), issue and new version. A lead
  without a client gets the quotation's client; one with another client is refused.
- A draft saves even when incomplete; its totals must still add up (`invalid_amount`,
  `over_total`). Issue answers 409 `incomplete` with `errors.missing`: `title`, `items`,
  `valid_until`, `client_name`, `client_address`, `client_country`, `client_region`,
  `client_email`, `company`.
- Renderer errors carry their details in `errors`: `reference` for `pdf_failed`, `characters`
  (as `U+0000`) for `unsupported_characters`.
- Lists: `GET /quotations?view=draft|sent|accepted|closed&q=&client=&page=&pageSize=`. Each
  row shows the latest issued version, else the draft. `closed` holds withdrawn and expired.
  A lead's page lists its quotations.
- Preview compiles the draft with the draft stamp; without a draft it answers the stored PDF
  of the current version. Nothing is stored and no number is taken.
  `GET /quotations/{pid}/versions/{n}/pdf` downloads an issued version.
- An issue waits at most 10 seconds for another issue's compile, then answers `pdf_busy`, so
  issues queued behind a slow compile do not hold every database connection.
- Links in rich text keep their query (`&`) and percent-encoding; bold and italic are
  declarations, block tags close an open link and the underline is put on each text, so any
  HTML the cleaner keeps compiles and underlined text wraps. Only Latin text in a
  left-to-right document is underlined; other text keeps its words without the line. Spaces
  between two formatted words stay. A schedule that covers the whole amount gets a note when its rounded stage taxes
  differ from the quotation's tax.
- Audit: `quotation_issued` and `quotation_withdrawn`. Drafts, duplicates and deletes are not
  audited, like other drafts.
- `POST /quotations` needs an `Idempotency-Key` (24 Dec 2026; `quotations.request_key`, unique,
  migration `m20261224_000201`). The same key with the same document answers the quotation it
  made; with another client, lead or document it is `idempotency_mismatch`. Once the first draft
  was saved again only the client and the lead are compared. The builder keeps one key until the
  document changes, so a double click or a retry makes one draft. A duplicate needs no key.
- For step 8 (the builder on the API): the client cannot change after create (`locked`; the
  table's trigger forbids it), so the builder fixes the client once a draft exists. A draft
  whose discount is at or above the subtotal, or whose stages ask for more than the amount,
  is refused (`invalid_amount`, `over_total`), so autosave waits until those add up. The list
  takes `q`, `client` and `pageSize`; `stale` carries no "changed by"; the builder sends
  `tax: "auto"`; an issued version previews through its `pdfUrl`.
- A line's `details` are rich text from the builder (23 Dec 2026), cleaned like sections and
  printed small under the item's name. Text without the editor's tags is kept as paragraphs.
  Their limit is 2,000 characters of text without the markup (8,000 with it) and 40 paragraphs,
  list items and line breaks, since a table row cannot break across pages; more is
  `invalid_description`. Rows saved before that
  day may hold plain text, which prints as it is.
- Addresses print names in the document's language, such as `Tripura (16), India` (23 Dec 2026):
  states by GST code and countries by ISO code, from `templates/pdf/places/{en,hi,ar}.json`
  (Unicode CLDR country names, as in the admin app). A code without a name prints as it is. The
  snapshot keeps the codes beside the printed lines, and issued documents do not change. Payment
  receipts use the same names.
- Tests use `fake-tectonic`, a small program built with the tests on every system, which copies
  the LaTeX source into the "PDF".

## Quotation screens, step 8 (2026-12-19)

The admin quotation list, quotation page, builder, lead page and PDF preview read and write
the API (`apps/admin/src/data/salesApi.ts`); the sample data no longer serves them.

- `GET /quotations/defaults` gives the builder billing's tax rate, the company's country and
  state, its default terms and its name.
- The preview shows the PDF in the dialog; download and open use it. An issued version
  downloads from its `pdfUrl`.
- The tax menu offers only "Automatic" until the CA answers.
- Sending, resending and view links use the API since step 10; "Issue and copy link" issues,
  makes the link and copies it.
- The API's `pdf_failed` and `pdf_busy` show as `build_failed` (with the reference), and
  `over_total` as `over_schedule`; `incomplete` has its own message.
- The builder's language menu offers English, Hindi and Arabic (decided 2026-12-19); the Hindi
  and Arabic labels have not had a native speaker's check.

## Staff acceptance, step 9 (2026-12-19)

- `POST /quotations/{pid}/acceptance` (multipart: `version`, `date`, `method`, `reference`, `note`,
  `projectName`, optional proof `file`) answers `{projectPid}`. `GET .../acceptance/proof`
  downloads the proof. Both need the Billing permission.
- `version` is the version on the staff member's screen; when another one is current the answer
  is 409 `version_changed` and nothing is written (23 Dec 2026).
- Methods are `purchase_order`, `signed_copy`, `email` and `other`. A reference (up to 120
  characters) or a proof file (PDF, PNG or JPEG) is required (`proof_required`); the date lies
  between the day the version was issued and billing's today, in billing's time zone; a note
  is up to 1,000 characters.
- `sales::acceptance` locks the quotation row, then calls `billing::projects::create` with a
  key derived from the quotation `pid` (UUID v5 of `arknox:quotation:<pid>`), so it can never
  equal an `Idempotency-Key` sent to `POST /projects`, the version's currency, taxable amount and tax rate, and one
  instalment per stage with an amount above zero (due on the acceptance day, on the stage's
  date, or none for a milestone). No payment is recorded.
- `NewProject` gained `tax_rate_bp` (`None` keeps billing's setting), and `create` takes an
  actor with no staff member, writing the nil `by_pid` and an empty name.
- Then the acceptance columns and `project_pid` are written, an unissued version is deleted,
  the lead becomes `won`, activity `accepted` is added and `quotation_accepted` is audited with
  the version's total. For a staff acceptance `accepted_name` is the staff member's name.
- Errors: `already_accepted` (also for a second click or a parallel request, which waits for
  the row lock), `locked` for an unnumbered or withdrawn quotation, and billing's errors such
  as `invalid_name`, in which case nothing is written. No `Idempotency-Key` is needed: the
  key comes from the quotation.
- Stage titles hold 120 characters (billing's instalment title limit, `invalid_name`), and an
  issue with an empty stage title answers `incomplete` with `stages` missing, so every issued
  quotation can be accepted.
- The quotation response carries `acceptance` (`at` as `YYYY-MM-DD`, `version`, `by`, `how`,
  `reference`, `proof`, `proofUrl`, `note`) and `project` (`pid`, `name`). The admin
  acceptance dialog posts the form; the quotation page links the proof file.
- A staff acceptance mails nothing; the confirmation is for the client's own acceptance (step
  11).
- Tests 7 to 9 and 11 are in `tests/requests/sales/quotations.rs`.

## Sending by mail, step 10 (2026-12-19)

Mail goes only where the configured sender or mailer sends it. Tests use a stubbed mailer that
keeps mail in memory (`email::test_outbox`); no test or task sent real mail.

- `POST /quotations/{pid}/send` takes `to`, `cc` (up to 5, commas or semicolons), `subject`
  (up to 200), `message` (rich text, cleaned like terms), `attach` and `linkExpiresOn` (today to
  366 days ahead), with an `Idempotency-Key` header; a repeated key sends nothing new, a key
  used on another quotation answers `idempotency_mismatch`. It answers the quotation.
- It issues the draft first when there is one, makes the view link when there is none (or sets
  its expiry), sets `sent_to`, writes an `email` activity row (`queued`) and audits
  `quotation_sent`. `no_sender` when no sender is on for sales mail; `locked` when accepted or
  withdrawn.
- The job `mail.quotation` names only the activity row. When it runs it reads the address,
  copies, subject and message from the row (`mail` column), writes the mail in the version's
  language (button "View the quotation" from the document labels), attaches the stored PDF if
  asked and marks the row `sent` (the mail server took it) or `failed`. A row that is not
  `queued` is left alone, so a repeated job sends no copy; a withdrawn or accepted quotation
  marks it `failed`.
- `POST /quotations/{pid}/activity/{activityPid}/resend` queues a `failed` mail again as it was
  written. A mail that carries an older version answers `locked`: send the current one instead.
  The mail's address becomes `sent_to` again, and codes mailed to another address end.
- `POST /quotations/{pid}/link` makes the link (expiring with the latest version, not before
  today) or keeps the existing one, unless no key can open its token any more: then a new one
  replaces it; `DELETE` revokes it. Both write activity and audit
  `quotation_link_changed`. The token is 32 random bytes: its hash is kept for lookups and it
  is sealed with the staff keyring so it can be copied again. The page is `<panel>/q#<token>`.
- Mail written in code (with an attachment) goes through `email::send_outgoing`, which uses the
  same routing as template mail: the purpose's sender and connection, or the app's mailer. The
  app's mailer has only a placeholder From address, so outside development and tests it counts
  as no sender (`no_sender`); a stubbed mailer keeps the mail in memory and a switched-off one
  sends nothing.
- A database or storage error while writing the mail makes the job run again; a refused mail, no
  sender, or a quotation withdrawn or accepted meanwhile marks the row `failed`.
- `GET /quotations/defaults` now names the sales sender (`sender`), absent when none is on.
- `opened` in the quotation response is about the current version: `count`, and `at`, the last
  view, whenever the count is not 0. The first issue is the activity `numbered`, every later one
  `issued`; both carry `version`. An acceptance is the client's own when `acceptance.how` is
  `link`; otherwise `acceptance.by` and the `accepted` row's `by` name the staff member who
  recorded it.
- The quotation response carries `link` (`url`, `expiresAt`) and activity rows `sent` (with
  `to`, `version` and `delivery`: `queued`, `sent` or `failed`), `link_created` and
  `link_revoked`. The admin shows Sending, Sent or Failed; the wireframe's Delivered is not
  known over SMTP.
- Migration `m20261219_000050_quotation_mail` adds `request_key`, `mail` and `version` to
  `quotation_activity` and the `link_revoked` kind.

## Client view and acceptance, step 11 (2026-12-19)

Public routes under `/api/v1/sales/quotation-link`, all `POST` with the token in the body,
wrapped in the coded rate limit; answers carry `Referrer-Policy: no-referrer`, `no-store` and
`X-Robots-Tag: noindex`. The page is `/q` in the panel app (`apps/panel/src/quote`), built on
2026-12-20 from section 11 of `sales-wireframe.md`: the quotation, its PDF, and accepting with the
code, in English, Hindi and Arabic.

- `/view` answers the page: `state` (`open`, `expired`, `accepted`), number, version, title,
  language, currency, valid-until and link expiry, the company as printed (name, lines, tax id,
  email), the client's name, lines with amounts, stages with amounts, sections, terms, totals,
  and `accepted` (`on`, `name`; empty name when staff recorded it). No ids, client email, staff
  names or lead data. Each view counts (`viewed_at`, `last_viewed_at`, `view_count`) and adds
  one `opened` activity row an hour at most.
- `/pdf` serves the stored PDF of the current version and never compiles; `expired` for an open
  quotation past its link's last day.
- `/code` answers the masked address (`h***@domain`) and a `ticket` for the asking browser only.
  The code goes to the address last mailed (`sent_to`), else the client's; never to copies. Tries
  count only against the code whose ticket `/accept` sends, so whoever else holds the link can
  neither try nor use up the client's code. A new code ends only the codes the same address asked
  for; other askers' codes stay live (decided by the user, 2026-12-20). At most one a minute and
  five a day per quotation, and three an hour per address (IPv4 address or IPv6 /64) across all
  quotations (`too_many_attempts`). The address is kept on the code row for a day. The row is written in the request; the job
  `mail.quotation_code` makes the 6 digits, keeps only `key_id:keyed hash`, sets 10 minutes and
  mails it, so no code waits in the queue.
- `/accept` takes `token`, `version`, `code`, `ticket`, `name` (2 to 100), `designation` (up to
  100) and `agreed`. The newest live code's try is counted in its own statement before the code is
  compared (5 tries, then `too_many_attempts`); then, under the quotation row lock, the code is
  used once and `sales::acceptance::by_client` creates the project with no staff actor (audit
  reason names the signer, IP recorded). The project takes the quotation's title, or its number
  when the title is shorter than two characters. Errors: `link_unavailable` (unknown, revoked
  or withdrawn, all alike), `expired`, `already_accepted`, `version_changed`, `invalid_code`,
  `invalid_name`, `invalid_request` without the agreement.
- After a client's acceptance two `mail.quotation_accepted` jobs mail the confirmation, in the
  document language, one to the client's address and one to the company email, so a retry
  repeats only its own mail.
- Unused codes end when the link is revoked, the quotation is sent again (a new address or
  version), a new version is issued or it is withdrawn. The code job checks the quotation again
  and makes nothing for one that closed; if the mail fails it unmakes the code so the retry
  mails a new one.
- Signer name and designation refuse control characters and direction overrides.
- A suspended client's link still opens and shows the quotation, but accepting answers
  `link_unavailable` and no project is made (confirmed by the user, 2026-12-20). The page then
  stays open and says that the quotation can't be accepted right now, with a mail link to the
  company.
- Expiry: while a quotation has a link, the link's last day decides (staff may set it past the
  valid-until date in the send popup); without a link, the version's valid-until date. Issuing
  a new version restarts an existing link's last day from that version's valid-until date, so
  the link shows the new version until then. The admin status and list use the same rule. An expired page still shows the quotation, without
  Accept, and its PDF is refused.
- Tests 10 and 17 are in `tests/requests/sales/quotations.rs`.
