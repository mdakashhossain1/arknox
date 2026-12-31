# Project delivery, licence and verification

Flow spec, 24 Dec 2026. Written by the design agent from the owner's decisions of the same
day. Status: draft. No code, no wireframe yet. Items marked **Suggestion** wait for the owner
to accept or refuse; the answer is written in "Decisions to record". Anything the owner did
not decide is a default and is listed in "Open decisions".

Inputs read: `docs/product.md`, `projects-billing.md`, `project-delivery-legacy-rules.md`
(legacy rules and bugs; section numbers such as 5.2 refer to it), `store.md` (download rules
reused), `activity-log.md` (layers 1 and 2), `client-tour-and-attention-wireframe.md`
(`support_ending`), `jobs.md`, `staff-auth.md`, `sales-backend.md` (PDF pipeline).

## 1. Why, and what the old system never had

Legacy has no project delivery at all (legacy rules, section 1). Delivery happened in chat or
email, completion was a hand-set status, and the only written rule, "give the full access
after payment", was never enforced by code. Nothing proved what was handed over, and nobody
could tell later whether the code in a client's hands was still what Arknox delivered.

This feature gives each custom project one controlled path:

1. staff link a private GitHub repository,
2. every published release becomes a version the client can see,
3. the client downloads only after paying in full (or after a recorded exception),
4. staff mark final delivery, which starts the free support period,
5. Phase 2: the client receives a signed licence and certificate, and anyone can check that
   delivered files were not altered.

Out of scope here: licences for Store products (the same engine can serve them later, see
Q21), the support ticket system (not built; see Q17), a repository transfer to the client.

## 2. Who uses it

| Person | Job they come to do | What they can do |
| :--- | :--- | :--- |
| Client Owner or Admin | Get the finished work, see what version they have, prove they own it, know how long free support lasts | See Delivery of their own projects, download when open, accept delivery, request optional services, see the licence and certificate, check files |
| Client member | Nothing here. Members never see projects or money | Nothing; routes answer `not_found` |
| Staff, delivery (Owner, Support) | Link the repo, check versions, hand over, mark delivered | Everything under the Delivery tab except the money exceptions |
| Staff, money (Owner, Finance) | Let a client download before full payment when there is a reason | Grant and revoke early download |
| Owner | Keep trust: sign, revoke, rotate keys, decide what the public sees | All of it, with a fresh authenticator code where marked |
| Anyone with a licence code, QR or a delivered zip | Check that a licence is real and the files are unchanged | Public verify page, file check, command-line tool. No account |
| The server | Receive GitHub events, copy files, scan, notify, sign | Jobs in section 10 |

### Roles and permissions

Added to the one permission table shared by the API and `permissions.ts` (a test keeps them
equal). A role without the permission gets `not_found`, as the other staff routes do.
`owner_only` (403) is used only inside an allowed route.

| Permission | Allows | Owner | Finance | Support |
| :--- | :--- | :--- | :--- | :--- |
| `view_delivery` | See the Delivery tab, versions, download log | yes | yes | yes |
| `manage_delivery` | Link or unlink a repo, sync, review or withdraw a version, upload documentation, edit the changelog shown, credentials checklist, mark delivered, answer optional-service requests | yes | no | yes (Suggestion) |
| `grant_delivery_access` | Grant or end early download | yes | yes | no |
| `manage_licences` | Issue a licence, preview the certificate | yes | no | yes (Suggestion) |
| Owner only, inside routes | Connect or disconnect the GitHub App, revoke, suspend or reinstate a licence, switch the client name on or off, correct `deliveredAt`, change the free support months for one project, rotate or retire a signing key, change certificate facts | yes | no | no |

Fresh authenticator code (step-up, as for refunds): granting early download, revoking,
suspending or reinstating a licence, rotating a key, connecting GitHub, correcting
`deliveredAt`. (Suggestion for grants; see Q2.)

Client rules, checked on every request: signed in, member of the project's organization with
the Owner or Admin role, the project belongs to that organization. A stranger gets
`not_found`. A pid in a URL is never trusted; an unguessable id is not access control.

## 3. Where it sits in the navigation

### Admin (staff)

- **Project page** gets a fifth tab, **Delivery**, next to Payments, Amount changes, Messages
  and Details. One place per project: repository, versions, access, handover, optional
  services, licence (Phase 2), download log.
- **Projects list** gets a Delivery column and a filter ("Awaiting payment", "Ready to
  deliver", "Delivered", "Support ending"). No new rail item.
  **Suggestion S1:** this is shorter than a separate Delivery rail item because staff already
  live in Projects, and the filter answers "what is waiting for me" in one click.
- **Settings > Delivery** (new, Owner): GitHub connection, free support months, file rules,
  certificate facts and credentials, signing key status.
- **Home needs-attention** for staff gains items (section 11).
- **Operations** shows GitHub connection health and delivery jobs, like other jobs.
- **Audit** shows the new layer 1 actions (section 12).

### Panel (client)

- **Project page** (Organization > Projects > a project) gets a **Delivery** tab or section.
  It is also the target of the notification and the mail.
- **Home attention strip** gets two items: `delivery_ready` (new) and `support_ending`
  (already specified).
- **Projects list** shows a small chip on a project: "Files ready" or "New version".
  **Suggestion S2:** the client reaches the download in two taps from Home: strip item or chip,
  then Download.
- A locked project shows what is still owed and a **Pay** button inside Delivery.
  **Suggestion S3:** the shortest path from "I want my files" to "downloading" is pay then
  download on the same page, with no email round trip. After a payment the page reloads the
  access state at once and again two seconds later (as the attention strip does).

### Public

- **Verify page** for a licence code, reached by QR, short code or link. No sign-in.
- **Check files** page and the command-line tool (Phase 2).
- Where the verify page lives is Q11: the public website is on hold, so the page may be a
  public route of the panel app first.

## 4. What changes from the old flow

| Old | Now | Reason |
| :--- | :--- | :--- |
| Completed set by hand, free text status, no history (2.1, 2.2) | Status stays Ongoing, On hold, Completed (an enumerated value). Delivery is a separate recorded fact, `deliveredAt`, with who and when | Completed (work closed) and Delivered (handed over, support starts) are different events |
| Project completed with money owed, no check (2.3) | Mark delivered shows a warning when not paid in full; downloads stay locked | Visible, not blocked: staff may deliver on a staging site |
| Free-text "after payment we give full access" (3.7) | A computed rule: download opens at 100 percent paid, or by a recorded grant | The one real legacy rule, now enforced |
| Delivery by chat, link, email, no record | Versions, files, documentation, handover record in the project | One place; a trail |
| Hard delete of a project, instalments with it (2.9) | Project cannot be deleted once it has a payment, a version or a licence | Money and proof must stay |
| No mail on completion (2.4) | Mail and bell when access opens and when a new version is ready | Client knows at once |
| No support rule (7.5) | Free support 3 months from `deliveredAt`, end date in the strip | Owner decision |
| Store download rules (5.K1 to 5.K8) | Reused for project files (section 7), with the project limits in section 7.4 | Proven, with defects 5.2 to 5.7 not carried over |
| Google Drive, Dropbox, OneDrive link rewriting (5.K7) | Dropped | Permanent leakable links; files live in our private storage |
| Invoice and view pages by row number (5.1) | Pid only, ownership checked, owner of the bill only | IDOR removed |
| File counted as "downloaded" at purchase (5.4) | Counted when the file is actually read | True numbers |
| One-year or lifetime, contradictory (5.5) | Project files have no expiry while the project exists and is paid (Q6) | One clear rule |
| `Certificate` page of company credentials (section 4) | Not related. Credentials are held back until the owner confirms them (Q15) | Memory: unconfirmed claims stay off |

Moved: payments tab content stays; `Receipts` already exist and are linked from Delivery, not
copied. Dropped: the generic agreement template as a delivery document (legacy rules, 8);
legal text stays the owner's own and is never machine-translated.

## 5. Terms used

- **Project paid in full** ("100 percent"): computed from the records at the moment of
  asking, never stored as a flag. The project's amount including tax is covered by recorded
  payments; nothing pending, no part not yet scheduled, and no waiting bank transfer counted.
  Money sitting in the client's balance does not count until auto-pay or the client applies
  it. Add-on services (section 8.5) have their own bills and never count.
- **Version**: one published release of the linked repository, visible to the client.
- **Access**: the state of the download gate for one project: `open_paid`, `open_grant`,
  `locked`, `closed`.
- **Delivered**: staff set `deliveredAt`. It is the start of free support.
- **Support end**: `deliveredAt` plus the free-support months (default 3), by calendar month
  (31 Nov-style days clamp to the month end), counted as a date in the billing time zone.
  Sent to the panel as the date `supportEndsOn`, never as a computed sentence.

## 6. Phase 1 flows: repository, versions, copy

### 6.1 Connect GitHub once (Owner)

1. Owner opens Settings > Delivery > GitHub and presses Connect. A fresh code is asked.
2. The panel sends them to GitHub to install the Arknox GitHub App on the company's GitHub
   account, choosing "only selected repositories" or all. The return carries a signed state
   value that the server checks (stops a forged return).
3. The App's rights are the smallest that work: **Contents: read** (which also lets it read
   releases and their files) and the always-granted metadata read. It subscribes to the
   **Release** event. No write right, no token of a person, no personal access token
   anywhere. The installation's short-lived access tokens are made on demand from the App's
   private key. The App's private key and the webhook secret live in the managed secret
   store, not in the repository, not in `.env`.
4. Result: Settings shows "Connected to <account>", the date, the repositories it can see
   (refreshed on demand) and a Disconnect button (asks a code; links turn "access lost",
   versions already copied stay).

Failure: user cancels at GitHub, wrong account installs it, the App is suspended or removed
later. The status becomes "Not connected" or "Access lost", the Home needs-attention item
appears for the Owner, and linking is disabled. Nothing already copied is touched.

### 6.2 Link a repository to a project (staff with `manage_delivery`)

1. Project > Delivery > Repository > **Link repository**.
2. A list of repositories the App can see, searchable. Public repositories are not offered
   and are refused (`repo_public`): their releases are public anyway. A repository already
   linked to another project is shown as taken (`repo_in_use`): one repository, one project
   (Q18), so code never reaches the wrong client.
3. Staff pick one and confirm: "Releases published here will appear to the client of
   <project>. Link only a repository that holds this client's work."
4. The server asks GitHub again with a fresh installation token that the repository is still
   visible, then stores GitHub's numeric repository id (a rename or transfer does not break
   the link), the display name and the time. Audit `repo_linked`.
5. Older releases that already exist are listed ("4 earlier releases found"). Staff import
   none, some or all. Default: none (old releases may predate the client's work).
6. The project shows the link as Active, the time of the last event and **Sync now**.

Unlink: staff press Unlink with a reason. The link stops receiving releases; copied versions
stay. Relinking a different repository is allowed; both histories are kept in the versions
list. **Auto-create** a repository is later work, needs more App rights (a separate
installation approval by the Owner), and is not in either phase here.

Failure: repository not visible (`repo_not_accessible`), GitHub down (retry offered, nothing
saved), a staff member without the permission (`not_found`).

### 6.3 A release becomes a version (system)

1. In GitHub a developer publishes a release. GitHub sends the Release event to our public
   webhook address.
2. **Receive.** The endpoint reads the body as received, checks the HMAC signature with the
   webhook secret in constant time, and refuses anything else with a bare 404. It records
   GitHub's delivery id; an id already seen is acknowledged and ignored (duplicate). It
   writes a job through the outbox and answers 2xx at once; no GitHub call happens inside
   the request.
3. **Ingest job** (idempotent, key from repository link, GitHub release id and the release's
   update stamp):
   - ignores drafts; ignores pre-releases (they are shown to staff as "pre-release, not
     published to client"; staff can publish one by hand, Q7);
   - maps the repository id to a project link; an unknown or unlinked repository ends the job
     with nothing stored;
   - reads the release (tag, name, notes, time) and its uploaded files;
   - streams each file to private object storage under a random name made from a new pid,
     computing its **SHA-256** and size while writing; compares the size with GitHub's, and
     the digest too where GitHub provides one; a mismatch fails the job and retries;
   - when a release has no uploaded file, the job offers staff the choice "use the source
     archive of this tag"; if chosen, the archive is fetched once and kept, and its hash is
     ours (a source archive can differ byte for byte between fetches, so only our copy counts);
   - unpacks archives inside strict limits (file count, total size, depth, no path outside
     the folder, nothing executed) and **scans for secrets** (section 6.5);
   - creates the version: number from the tag (a leading `v` removed, text kept if not a
     semantic number), the notes as the changelog, publish time, files with name, size and
     hash. The version is `available`, or `needs_review` when the scan warns.
4. The version appears in staff Delivery > Versions at once, and in the client's Delivery tab
   if available. If access is already open, the client gets the new-version notice
   (section 7.6).

Changelog: GitHub release notes are plain text with Markdown. They are shown as text with
safe formatting only (the same sanitising as other rich text), never as a script. Staff can
edit the text shown to the client; a later GitHub edit does not overwrite staff text.
Changelog is not translated; it shows as written, with a note in the panel.

### 6.4 Versions screen (staff)

Columns: version, published, source (GitHub release), files, status, downloads by client.
Statuses: `copying`, `available`, `needs_review`, `withdrawn`. Flags: `source_removed`,
`github_changed`. Actions: Review findings, Publish to client, Withdraw (with reason),
Download (staff; logged, not counted), Edit changelog.

### 6.5 No secrets in release files

- Scan after copying, before the client can see the version. Look for private key blocks,
  well-known access-key formats, `.env` style files, hard-coded passwords and tokens, using a
  maintained open rule set (gitleaks style rules; licence to be checked, MIT expected).
- A finding shows file, line number and rule name. **The secret value is never stored or
  shown**, not even masked.
- Any finding sets the version to `needs_review`: hidden from the client until a staff member
  with `manage_delivery` either fixes the repository (publish a new release) or presses
  "Accept and publish" with a reason. Audit `version_review_accepted`. Warn, not block.
- Staff are also told to turn on GitHub's own push protection for linked repositories.
- A scan that cannot run (unpackable archive, too large) is `scan_failed`: version stays in
  review; staff can accept it by hand.

### 6.6 Failure cases (repository and versions)

| Case | What happens | Who sees it | Data safety |
| :--- | :--- | :--- | :--- |
| Webhook never arrives (our service down, GitHub drops it) | Daily reconcile job lists every active link's published releases and ingests the missing ones. Staff can press Sync now at any time. (GitHub can redeliver recent failed deliveries but we do not depend on it.) | Last event time and last sync time on the link | Nothing lost; late, not missing |
| Webhook delivered twice, or in parallel | Delivery id and the (link, release id) unique rule make the second a no-op | Nobody | One version only |
| Bad signature, unknown repository, garbage body | 404, no record beyond a counter | Operations shows a count | Nothing stored |
| Release edited on GitHub after import | Notes: staff see "GitHub text changed", staff text wins. Files: we keep our copy and flag `github_changed` if the asset hash now differs | Staff | Client keeps the version we copied |
| Release or tag deleted on GitHub | Version stays, flagged `source_removed` (staff only). Client unaffected | Staff | Our copy and SHA-256 remain |
| Repository deleted, renamed, or transferred | Numeric id may still resolve (rename) or fail (delete). Link turns `access_lost`; versions stay | Home needs-attention for staff | Unaffected |
| GitHub down during ingest | Job retries with backoff (5 attempts, `jobs.md`); then failed and listed in Operations with a Retry | Staff | Nothing half-written is shown: a version appears only after all files are stored and hashed |
| Storage down | Same retry; `storage_unavailable` | Staff banner | Same |
| File larger than the limit, type not allowed | Version created with that file marked skipped and a reason; staff can fix or upload by hand | Staff | |
| Two releases for one tag, or a version number reused | Unique per link; the later one is a new revision shown as `1.2.0 (rebuilt)` and flagged to staff | Staff | Old copy kept |
| Orphan stored file after a crash | Daily clean-up deletes storage objects with no version after 7 days | Nobody | |
| Staff upload by hand when GitHub is impossible | Same storage and record, source "uploaded"; limits as for the Store files but with the bigger project limit | Staff | |

## 7. Phase 1 flows: payment gate, early access, download

### 7.1 The gate

Evaluated on every list and download request, from the billing records, and never cached for
longer than the request.

| State | When | Client sees |
| :--- | :--- | :--- |
| `locked` | Not paid in full and no active grant | Versions and changelogs, files locked, what is still owed, Pay |
| `open_paid` | Paid in full | Download buttons |
| `open_grant` | Not paid in full but an active grant covers the version | Download buttons, a note "Early access given by Arknox" (the reason is staff-only) |
| `closed` | Project cancelled or closed, or a reversed payment left it unpaid and no grant covers it | Versions listed, no download, a plain notice and a contact route |

Because it is computed live, a payment reversal closes access at once, and a payment
completing it opens access at once, even if a job is late.

Hold (project on hold) does not change the gate: the client paid; payment is the only
condition. Visible-but-locked versions before payment is Suggestion Q3.

### 7.2 Early download exception (Owner or Finance)

1. Project > Delivery > Access > **Allow early download**.
2. Dialog: scope "All versions" or one chosen version; a **mandatory reason** (3 to 500
   characters, staff-only); optional end date (default none; Suggestion: 30 days); a fresh
   authenticator code (Suggestion, Q2).
3. The server checks the permission, that the project is not closed, writes the grant and the
   layer 1 row `delivery_grant_created` (project, scope, reason, who) in one transaction.
4. The client is told (7.5). Staff see the grant on the project with **End access**
   (reason again, `delivery_grant_revoked`). A grant for "all versions" also covers versions
   published later while it is active.
5. A grant never changes billing, never creates a licence, and never sets `deliveredAt`.
   Ending a grant closes downloads again unless the project is paid in full.

### 7.3 Client downloads

Reuse of `store.md` rules, with the differences in 7.4.

1. The client opens Delivery. The server answers the state, the versions and, per file, name,
   size, short hash.
2. Download on a file asks the server for a link. The server checks: signed in, Owner or
   Admin of the project's organization, the file belongs to a version of this project, the
   version is `available`, the gate is open for it. Otherwise `not_found` or `access_locked`.
3. The link is single use, valid for 5 minutes, for the person who asked, signed in, while
   they still manage the organization. A link used by another person is `not_found` and stays
   unused. Not used within 5 minutes it ends.
4. Using the link reads the file from private storage and sends it as an attachment, never
   inline, no cache. The download is counted only when the file could be read.
5. **Every download is recorded**: activity event `file_downloaded` (layer 2; subject the file
   pid; the 10-minute merge keeps a count). Because layer 2 ages out, the project also keeps
   its own small download list, shown in staff Delivery > Download log, and layer 1 gets one
   row `delivery_first_download` the first time each version's file is taken (Suggestion S4:
   proof of delivery in a dispute stays forever and costs one row per file).
6. Staff downloads are logged the same way but marked as staff and not counted.
7. Files come from our storage, never a redirect to GitHub. If GitHub is down or the
   repository is gone, nothing changes for the client.

### 7.4 Differences from the Store

| Store | Project delivery | Reason |
| :--- | :--- | :--- |
| 5 downloads, 30 days | No count limit, no expiry while the project exists and the gate is open (Q6). Rate limit on link requests (20 an hour per person per project) | A lost laptop is not a reason to buy again; abuse is rate-limited |
| 25 MB file limit | Setting, default 500 MB, checked against storage and hosting limits by the architect | Releases are bigger |
| Order-based payment | Project-based gate | Different billing shape |
| Layer 1 `store_file_downloaded` | Layer 2 `file_downloaded` plus project log, plus first-download row | Owner decision |

### 7.5 Opening access: mail and panel notification

When the gate becomes open for a project that has at least one available version, by full
payment or by a grant:

- A **panel notice** of kind `delivery_access_opened` (bell; and the attention item
  `delivery_ready` until the first download).
- A **mail** to the client's owners and admins with a checked address, in their language
  (en, hi, ar), from the Billing sender, with a link to the project's Delivery tab (pids
  only). The mail names the project and version number and says files are in the panel; it
  carries no file and no direct download link. A grant mail does not say why.
- If access is open but no version exists yet, the mail waits for the first version.
- One job per notice and person, key `delivery-access:<project pid>:<cause pid>:<user pid>`;
  the job re-checks that the person is still an owner or admin with a checked address, and a
  repeated run sends nothing more. The cause is the payment or the grant, so paying,
  reversing and paying again within a day sends one mail, not three.
- Staff see the mail's result in the project's Messages tab and can resend it (existing rule).

### 7.6 New version while access is open

A notice `delivery_version_ready` and a mail per version, once per person. Setting: on by
default (Settings > Delivery). A version in review is not announced until published.

### 7.7 Failure cases (gate and download)

| Case | What happens |
| :--- | :--- |
| Payment recorded but the "paid" job is late | The gate is live, so the download works; the mail is late, not the access |
| Payment is a bank transfer waiting for approval | Does not count; the Delivery tab shows "Waiting for approval" with the usual row |
| Client pays; Razorpay confirms later | The client sees locked until the payment is recorded; the page re-reads after the payment returns |
| Amount of the project raised after it was paid | The project is no longer paid in full, so access closes until the added amount is paid (default; Q4). The dialog that adds the amount warns staff and asks them to confirm. Staff are advised to sell new work as an add-on |
| Payment reversed or refunded after download | Access closes at once (not fully paid). Files already downloaded cannot be recalled. Layer 1 holds the first-download rows. The licence (Phase 2) is suspended (section 13) and the Owner is asked to decide |
| Disputed or charged-back payment | Same as reversal; the Owner gets a Home attention item; support clock keeps running; the Owner decides to reinstate, revoke or ask for payment |
| Project cancelled or store-style closed | Gate `closed`; versions kept; stored files kept while a licence or a dispute may need them (Q19); licence revoke is prompted |
| Project hard delete | Refused when any payment, version or licence exists |
| Grant ends or expires while a download link is waiting | The link is checked again when used; refused with `access_closed` |
| Storage unavailable at download | `storage_unavailable`; link not consumed; retry |
| Download interrupted | Counted only when read completes server-side; a new link may be asked at once |
| Client has two organizations | Each project is checked against its own organization; another organization's project is `not_found` |
| Owner removed from the organization mid-download | The link is refused when used (still manages the organization is checked) |

## 8. Phase 1 flows: final delivery, support, handover

### 8.1 Mark delivered (staff)

1. Project > Delivery > **Mark delivered** (`manage_delivery`).
2. The dialog lists what the client will receive and warns about anything missing: no
   available version (unless assisted delivery is the delivery), not paid in full (downloads
   stay locked), open optional services. Staff confirm; a note is optional.
3. The server sets `deliveredAt` (UTC, today), `deliveredBy`, and offers "Also mark project
   Completed", preselected when the project is paid in full. Audit `project_delivered`.
4. Support end is computed (section 5). The client gets a notice and mail "Your project is
   delivered. Free support until <date>" and, once, a request to accept (8.3).
5. **Correcting** the date (Owner only, with a reason, `delivery_date_changed`) recomputes the
   support end. Undo of delivery is the same correction (clears `deliveredAt`) and asks a
   code. The free months for one project can be overridden by the Owner with a reason.
6. Delivered is possible once per project; a later "delivery" of new work is a new version or
   an add-on, not a new `deliveredAt` (Q1 asks who may do this).

### 8.2 Free support and the strip

- Free support lasts 3 months after delivery (owner rule; setting `support_free_months`).
  Everything else is optional and paid.
- The panel strip shows `support_ending` when 30 days or fewer remain, with date and the
  optional "Extend support" action, never red, gone after the end date
  (`client-tour-and-attention-wireframe.md` section 2.1 and 3). Inputs the server sends:
  `projectPid`, `projectName`, `supportEndsOn`, `extendUrl?`.
- The Delivery tab always shows "Free support until <date>" after delivery, and "Free support
  ended on <date>" afterwards, with the paid options.
- "Extend support" opens the optional-service request (8.5) of type Support extension. Until
  the support system exists (Q17) the request is how the client asks.
- **Suggestion S5:** one mail 30 days before the end (off by default, `support_ending` key
  `support-ending:<project pid>:<date>`), because a strip is only seen on a visit.
- Support is not paused by hold, but staff may decline support while a payment is disputed.

### 8.3 Handover package

All in the project's Delivery tab, for the client, in this order:

1. **Files**: versions (section 7).
2. **Documentation**: files staff upload for this project (kind `documentation`, PDF, DOCX,
   ZIP; same private storage and the same download rules). The release changelog is
   separate.
3. **Quotation and receipts**: links to the quotation PDF (from the sales documents module)
   and to each receipt (existing receipt downloads, same permission and same
   `receipt_downloaded` event). Nothing is copied; they are drawn from the records.
4. **Licence and certificate** (Phase 2), shown "Coming with the final version" before.
5. **Credentials checklist**: a list staff define per project (domain, hosting login, store
   accounts, API keys to rotate, admin user to change). Each item has a title, a hint and a
   state the client sets: "Received", "Done" or "Not applicable". **Arknox never stores the
   credentials themselves**; the checklist records only that the client has them and has
   changed them. Staff see progress.
6. **Accept delivery**: a button for the Owner or Admin: "I accept this delivery", with the
   version listed, a checkbox, and an optional note; or **Report a problem**, which sends a
   message to staff (Support) and mails them, in English, and is shown in the project's
   Messages tab. Accepting records `acceptedAt`, who, and the version, and writes layer 1
   `delivery_accepted`. It is available only after `deliveredAt`. It can be given once; a
   later version needs its own acceptance only if staff ask.
7. **What acceptance does** is Q5. Default: it **gates nothing**; it is the client's record
   (and later a testing window may start from it).

### 8.4 Staff screens for handover

Delivery > Handover shows the same list with staff controls: upload documentation, edit the
checklist, see the client's answers and acceptance, resend the handover mail (existing resend
rule).

### 8.5 Optional paid services (assisted or personal delivery, support extension)

One mechanism, three first types: Assisted delivery (installation on the client's server,
publishing to app stores, a walkthrough session), Support extension, Other.

```
Client                                         Staff
Delivery > Optional services > Request
  type, note, wanted dates       ---->  Delivery > Services: request waiting
                                        Approve (price, currency, plan)  or  Decline (reason)
  sees: Waiting / Approved (price)  <----
  Confirm price (Suggestion S6)    ---->  creates its own billing project "Add-on: <title>"
  Pay as usual                              with one bill, tax as for all projects
                                        Status: In progress -> Done (date, note)
```

- Statuses: `requested`, `approved`, `confirmed`, `in_progress`, `done`, `declined`,
  `cancelled`. Each has its own history and mail to the client (project mail rules: owners and
  admins, their language).
- The add-on has its own bill and receipts through the existing billing; the main project's
  gate never looks at it. **Suggestion S6:** the client confirms the price before the bill is
  made, because billing an unconfirmed amount is unfair and unlike the project amount change
  rule, which applies at once because the work is already agreed.
- No file is needed for an assisted delivery: its deliverable is a step list and a done date.
- Staff do the work outside the system; access to the client's servers is done by the client
  giving temporary access and revoking it (the checklist reminds them); Arknox stores none.
- Staff roles: `manage_delivery` approves and updates; money is handled by Billing.
- Failure: client cancels before approval (allowed), after confirmation (staff decide,
  billing rules for the bill apply); price changes by staff after approval need re-confirm.

## 9. Phase 2 flows: licence, manifest, verification, certificate

### 9.1 What the licence is

A record that Arknox delivered a specific version of a project to a holder, under licence
terms the owner writes, signed so the record cannot be altered and checkable by anyone.

- **Public code**: a random 16-character code (Crockford Base32, a check character, shown
  in groups, for example `ARK-7K3Q-9XMD-4TFH-2`), unique, never sequential, never derived from
  a row number, project number or date. It is separate from the licence's `pid`, which stays
  inside the apps. The same code is the QR's content (a verify link) and the short code a
  person types.
- **Status**: `draft`, `pending` (issued, not yet active), `active`, `suspended`, `revoked`.
  A licence becomes `active` when the project is paid in full (legacy rule: ownership passes
  on full payment, 7.6; an early-download grant never activates it; Q8).
- **Signature**: Ed25519 over a short canonical record (format version, licence code, project
  display name, version number, issue time, holder name, issuer legal name, manifest digest,
  key id). The private key lives in a managed key service (Google Cloud KMS supports Ed25519
  signing; PureEdDSA signs the exact bytes, so we sign the short record, never a file). The
  key is never in the repository, `.env`, a database column or a log; only the API's service
  account may ask for a signature, and the key cannot be exported. Development and tests use
  a clearly labelled test key that production refuses to start with.
- **No phone-home**: delivered software contains no call to us and no licence key check at
  run time. A licence never switches a client's product off.
- **Revocable**: staff can revoke or suspend a licence at any time; the public page changes
  at once.

### 9.2 Issue a licence (staff)

1. Project > Delivery > Licence > **Prepare licence** (`manage_licences`), after at least one
   available version exists. Staff pick the version the licence covers (normally the final
   one), the holder name (default: the client organization's legal name), the **public
   display name** (default: project name; Q10) and the licence terms text (default from
   settings, English authoritative).
2. The server builds the **manifest** (9.3) and shows a **draft certificate** preview with a
   DRAFT stamp, in the client's language.
3. Staff press **Issue**. The server signs, stores the signed record, writes `licence_issued`
   (layer 1), makes the delivered zip (9.3) and sets status `pending`, or `active` at once
   when the project is already paid in full.
4. A licence is one per project. A later version (a patch during support) gets its own
   manifest under the same licence code (`licence_manifests`), and the verify page lists the
   versions.
5. The client is told (notice, mail) when it becomes `active`.

Failure: key service unreachable (`signing_unavailable`): the licence stays `issuing`; the
job retries; staff see a banner; nothing public exists yet. Manifest build fails
(`manifest_failed`): nothing is issued. Two staff pressing Issue together get one licence
(`busy`).

### 9.3 Signed release manifest and the delivered zip

- The manifest lists every **tracked file** of the delivered archive: normalized path
  (forward slashes, one Unicode form), size, SHA-256. It also holds the format version, the
  licence code, the version number, the algorithm names, the **ignore rules used**, the
  manifest digest and the signature with its key id.
- **Ignore rules** (written into the manifest so a verifier uses the same rules that were
  signed): `node_modules`, build output (`dist`, `build`, `out`, `.next`, `target`,
  `__pycache__` and similar), `.env` and `.env.*` except `.env.example`, lock files
  (`package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `Cargo.lock`, `composer.lock`, and
  similar), `.git`, operating-system and editor files. The list is a setting the Owner can
  change for new licences. Ignored files are not checked and the report says so.
- A **MANIFEST file** (`ARKNOX-MANIFEST.json`) sits at the zip's root inside the delivered
  zip; it holds the signed manifest but never the holder's name. A **signed copy** is stored
  by us (database record plus storage object) and is the one that counts; a manifest edited
  inside a zip can never be accepted by us.
- The **delivered zip** is the stored release archive plus the MANIFEST file, stored with its
  own SHA-256 and used for the client's downloads of that version once the licence exists.
  Files that are not archives (an app package, a PDF) get a single-file entry with their
  hash.
- **Suggestion S7, line fingerprints:** for text files the manifest also holds a short hash
  of each line (8 bytes). It lets the command-line tool report unchanged lines locally and
  say which line numbers changed, without any original text. Cost: a larger manifest (about
  1 MB for 100,000 lines); a short or common line can be guessed from its hash, so only
  files up to a size cap are fingerprinted. Without it the tool reports files only (Q13).

### 9.4 Verification report

Input: a zip, or a folder, of what the client holds. Output, for each file by its path:

| Result | Meaning |
| :--- | :--- |
| Unchanged | Path and SHA-256 match the manifest |
| Changed | Path present, hash differs. For text files a line-level diff against our stored original is available (who may see its text: 9.6) |
| Added | Present in the upload, not in the manifest, not ignored |
| Removed | In the manifest, absent from the upload |

Then two numbers: **percent of unchanged files** (unchanged, divided by files in the
manifest) and **percent of unchanged lines** (original lines still present in order in the
changed or unchanged file, divided by all original lines of text files; a removed file counts
all its lines as lost; added lines are reported separately and do not lower the percentage).
Binary files have no lines. A renamed file shows as removed plus added. The report states the
licence code, version, signing key and key status, and the checking date.

Signature check first: the MANIFEST's signature must verify against the key it names; a
manifest edited or signed by a key we never issued fails with "this manifest was not issued
by Arknox" and nothing else is compared.

### 9.5 Where verification runs

1. **Website (Check files)**, no account. Two modes. **Suggestion S8:**
   - *Quick check in your browser*: the browser hashes the files itself and sends only
     hashes. Nothing is uploaded. File-level result and percent of files.
   - *Full check*: uploads the zip (limit, default 200 MB; processed in a job, deleted at
     once when done and no later than an hour) for the line-level result. The page says so
     before upload.
2. **Command-line tool** `arknox-verify` (small, one file, no install, offline): hashes
   locally, reads the MANIFEST, checks the signature against public keys built in (and,
   optionally, a published key list online for revocation of a key), prints the report as in
   9.4 at file level, and line level when fingerprints exist (S7). It sends nothing unless
   the user asks for `--online` to check licence status. The source is published so anyone
   can audit it (Q12); the tool is released with its own checksum and signature.
3. **Holder in the panel**: the Owner or Admin of the licence's organization can run the full
   check from the Licence screen, with the diff text.

### 9.6 What the public may and may not see

- Anyone may learn: licence status, project display name, issue date, version, issuer name.
- Without proof of holding a delivered copy, a verifier never sees **original code**. In a
  public check, the report shows counts, names of files that appear in the uploaded MANIFEST,
  and for changed files the line numbers and the uploader's own added lines. **The text of
  removed or changed original lines is shown only to a signed-in holder (Owner or Admin of
  the licence's organization) in the panel.** Otherwise a stranger who knows only a public
  code could use the diff to read the original source.
- Names of removed files come from the uploaded MANIFEST; an upload without it gets counts
  only and a hint to include it.
- A report is generated live; it is not a certificate and is not stored (the holder may
  download their own report as PDF or JSON).

### 9.7 Public verify page

Address by code (for example `/verify/<code>`; other languages under `/<lang>/`). Shows:
status with date (Valid, Not valid, Revoked on <date>), project display name, issue date,
version(s) covered, the issuer's legal name, and "Check files". **Never** the client's name
unless the Owner turned it on for that licence (`licence_name_shown`, audited), and never
email, phone, address, amount, any pid, or any internal number.

Unknown or malformed code, and a draft or pending licence, show the same neutral "No valid
licence found for this code". Revoked and suspended show "Not valid"; only revoked shows a
date. The page is not indexed (noindex), lookups are rate limited by network, answers use
the same timing, short cache (60 seconds at most) so a revocation shows quickly. The page's
JSON is the same data and feeds the badge.

### 9.8 Certificate and badge

- **PDF**: A4 landscape and an A3 landscape option, same vector layout scaled, generous safe
  margin for framing, fonts embedded, produced by the existing Tectonic pipeline (same
  builder, same escaping, same `pdf_busy` rule). Contents: issuer logo and legal name, title,
  holder name, project display name, version, issue date, licence terms in short, QR with the
  verify link, short code, signature seal id (first bytes of the signature), signatory name
  and title, and the credentials the owner has confirmed. All company facts (legal name,
  address, registration and tax identifiers, ISO or similar, signatory, logo, seal graphic)
  come from Settings; nothing is hard-coded. A credential not marked "confirmed by owner"
  never prints.
- **Languages**: English, Hindi and Arabic (right to left), chosen at download, default the
  holder's language. The legal terms line stays English authoritative; a translation is marked
  "translation, English prevails" and is never machine-translated. Hindi and Arabic rendering
  is the known risk from `sales-backend.md`; a sample certificate in each language is the
  first build step and the owner approves it before anything else is built.
- **Graphics**: border, seal and guilloche are made once as SVG or by the owner's image tools
  and checked in as assets (vector preferred, 300 dpi if raster). The QR is vector and made by
  the server, not by a TeX package.
- **Print**: RGB PDF; a print-shop CMYK version is Q15. Crop marks are not included.
- **Screen version** in the panel: the same data drawn as a page (not a picture of the PDF),
  printable, with Download PDF (A4 or A3) and Copy verify link.
- **Digital badge**: a small image and a link snippet served from our address showing
  "Licensed by <issuer>" and the live status from the verify data; revoked shows as not
  valid. It names no client. Embedding it makes the client's page load an image from us,
  which tells us which page asked; the badge is optional and the screen says so.
- A printed or downloaded certificate cannot be recalled: its meaning always comes from the
  verify page.
- PDFs are drawn on demand from the records with a stored `templateVersion`, so a later
  design change does not alter an issued certificate; a short cache keyed by licence,
  language, paper and template keeps cost low.

### 9.9 What verification can and cannot prove (text shown on the page and the tool)

- It **detects** whether files match what Arknox issued under this licence code and version.
- It **cannot prevent** copying, editing or leaking of the files.
- It **cannot say who** changed a file, when, or why. A change is not wrong: clients are
  allowed to edit what they own.
- A **match** shows the files are identical to the delivered ones, not that the person
  presenting them is the licensee (a copy of the zip matches too).
- Ignored files (dependencies, build output, `.env`, lock files) are not checked, so a change
  made only there is not detected.
- It checks the files you give it, not the running system.

### 9.10 Revoke, suspend, key rotation, reissue

| Case | What happens |
| :--- | :--- |
| Revoke | Owner, code, reason (staff-only). Status `revoked` with date; layer 1 `licence_revoked`; the public page changes at once; the panel shows the holder a plain notice and mail; the certificate PDF already printed stays, and its QR now shows Revoked. Revoking never removes the client's files. Revoke is final; a new licence is a new code |
| Suspend and reinstate | Owner, code, reason. Used when a payment is reversed or disputed (suspended automatically, 7.7) and when it is settled (reinstated). Layer 1 rows both ways |
| Payment reversed after download | Licence auto-suspended, Owner asked to decide (Q9) |
| Key rotation | Owner adds a new key version; it becomes the signer for new records. Old keys stay as **verify only** (public part kept forever); old licences stay valid and their signatures still verify. The public key list (also built into the tool) gets the new key. Layer 1 `signing_key_rotated` |
| Key suspected compromised | Owner marks the key `compromised` (code). Licences signed with it show on staff screens as "needs re-signing", a job re-signs each with the new key under the same code, the old signature is marked superseded. The tool warns "signed with a key since withdrawn" when it can reach the key list |
| Key service down at verify time | Verification of signatures uses the stored public keys, not the key service, so public checks keep working |
| Delivered zip lost or unavailable | The stored original and hash let staff rebuild the delivered zip identical to the issued one; if the hash differs the rebuild is refused |
| Wrong data on the certificate | Staff cannot edit an issued licence. Revoke and issue a new one (new code), or, for a spelling of the holder, Owner reissues with the same code and a new signature (`licence_reissued`), the old record kept |
| Holder name shown on the public page | Owner switch per licence, off by default |

## 10. Settings needed

Settings > Delivery (Owner; saving the sensitive ones asks a fresh code; every change is
written to layer 1 as `settings_updated`):

| Setting | Default | Notes |
| :--- | :--- | :--- |
| GitHub App connection | not connected | Installation status; the App id, private key and webhook secret in the secret store |
| `support_free_months` | 3 | 1 to 24; per-project override by Owner |
| Project file size limit | 500 MB | Architect checks storage and hosting limits |
| Allowed file types | archives, PDF, DOCX, APK, AAB, IPA | |
| Secret scan | on | rule set version shown |
| Pre-releases published to the client | off | Q7 |
| New version notice | on | |
| Support ending mail | off | S5 |
| Link request rate | 20 an hour | |
| Early grant default end | none | Suggestion 30 days |
| Ignore rules for manifests | list in 9.3 | Phase 2 |
| Line fingerprints | off until Q13 is answered | Phase 2 |
| Certificate facts | empty | Legal name, address, identifiers, credentials list (each with number, issuer, valid until, confirmed by owner yes or no), signatory, logo, seal image, licence terms text, verify address |
| Public name display default | project name | Q10 |
| Signing key | none | Key service resource name (a reference, not a secret); active key id and retired keys |
| Upload limit for Full check | 200 MB | Phase 2 |

## 11. Jobs needed

All through the outbox, with unique keys and idempotent handlers (`jobs.md`). A job carries
only public ids.

| Job | Trigger | Key |
| :--- | :--- | :--- |
| `delivery.release_ingest` | Webhook, Sync now, reconcile | `<link pid>:<GitHub release id>:<update stamp>` |
| `delivery.reconcile` | Daily run | `delivery.reconcile:<date>` per link |
| `delivery.link_health` | Daily run | `delivery.health:<date>` checks the App can still see each repository |
| `delivery.access_notice` | Gate opens (payment or grant), first version, new version | `delivery-access:<project pid>:<cause pid>:<user pid>` |
| `delivery.support_ending_mail` | Daily run (only if S5 on) | `support-ending:<project pid>:<date>` |
| `delivery.cleanup` | Daily run | Expired link tokens, unmatched storage files after 7 days, expired grants closed and noticed |
| `licence.issue` (Phase 2) | Issue pressed | `licence.issue:<project pid>:<version pid>` builds manifest, signs, builds delivered zip |
| `licence.activate` (Phase 2) | Payment completes | `licence.activate:<licence pid>:<payment pid>` |
| `licence.suspend` (Phase 2) | Payment reversed | `licence.suspend:<licence pid>:<payment pid>` |
| `licence.resign` (Phase 2) | Key marked compromised | `licence.resign:<licence pid>:<key id>` |
| `verify.full_check` (Phase 2) | Upload for a full check | Per upload pid; result kept 1 hour; file removed at the end or by cleanup |
| `certificate.render` (Phase 2) | On demand, cached | Not a queued job when quick; the render uses the same one-at-a-time rule |

Payment events (recorded, reversed) call a small hook that enqueues the access notice or the
licence jobs after commit; the live gate never depends on that job having run.

## 12. Security and audit

- **Identifiers**: only pids in URLs, forms and answers; no row number anywhere, including
  mail, manifest, certificate and the public page. The licence public code is not an id of a
  row. Ownership is checked on every request; a stranger gets `not_found`.
- **Downloads**: single-use, 5 minutes, bound to the person who asked and the organization
  they still manage; attachment only; private storage with random object names; names
  sanitised in the header; no GitHub link ever reaches the client.
- **GitHub**: App, never a personal token; smallest rights; webhook signature checked in
  constant time before anything else; deliveries de-duplicated; no GitHub call inside the
  request; installation tokens short-lived and never logged; App key and webhook secret in the
  managed secret store.
- **Copy safety**: archives unpacked under limits (no zip bombs, no path escape, no symlink
  follow), never executed; secrets scan warns; no secret value stored.
- **Public endpoints** (webhook, verify, check files, badge): rate limited, bot-check where
  uploads are accepted, no data beyond 9.7, no timing difference between unknown and not valid.
- **Personal data**: client name hidden by default; the public page holds none; uploads for
  the full check removed; the mail carries no file.
- **Keys**: private signing key never leaves the key service; no export; access only for the
  API's service account; key use appears in the key service's own log.
- **Layer 1 actions (new)**, all append only: `repo_linked`, `repo_unlinked`,
  `github_connected`, `github_disconnected`, `version_review_accepted`, `version_withdrawn`,
  `delivery_grant_created`, `delivery_grant_revoked`, `delivery_first_download`,
  `project_delivered`, `delivery_date_changed`, `delivery_accepted`, `addon_confirmed`,
  `licence_issued`, `licence_reissued`, `licence_revoked`, `licence_suspended`,
  `licence_reinstated`, `licence_name_shown_changed`, `signing_key_rotated`,
  `signing_key_compromised`. Each holds project pid, version or licence pid, who, reason
  where there is one; never a secret and never file contents.
- **Layer 2**: `file_downloaded` for every project file download (client and staff);
  `receipt_downloaded` for receipts and the quotation from the handover list.
- **No hidden data in files**: nothing personal in the manifest or the MANIFEST file.

## 13. Cases across the whole feature

| Case | Rule |
| :--- | :--- |
| Client changes organization role (demoted to member) | Delivery routes answer `not_found` at once |
| Organization suspended | Downloads still follow the gate (a suspended client still gets money mail, store rule); new optional services are refused |
| Version withdrawn after the client downloaded it | The client keeps the copy; the list hides it; the licence manifest for it stays valid |
| Release file deleted from storage by mistake | Re-ingest from GitHub if the release still exists, hash must match what we recorded; otherwise the version is flagged and staff upload the file again |
| Client asks for a repository copy | Not part of this feature; an assisted-delivery request (8.5) may include it by staff |
| Refund policy | Legal text is the owner's own and is not changed by this spec; the code only closes access and suspends the licence; money moves through billing |
| Store order projects | Not handled here; they have their own downloads |

## 14. Phases

### Phase 1: repo link, versions, copy, gate, notifications, delivery, support

1. GitHub App connection and settings.
2. Link and unlink; webhook receive and verify; ingest job; storage copy with SHA-256;
   secret scan; versions screens (staff and client).
3. Payment gate; early-download grants; download links; download log; layer 2 and layer 1 rows.
4. Notices and mail when access opens and for new versions; the `delivery_ready` strip item.
5. Mark delivered, `deliveredAt`, support end, `support_ending` fed by it, correction by Owner.
6. Handover list: documentation, quotation and receipts links, credentials checklist,
   acceptance, report a problem; optional services (assisted delivery, support extension).

Delivers: the one legacy rule, enforced; proof of what was sent and when. Needs the
database-engineer for projects (`deliveredAt`, links, versions, files, grants, download log,
acceptance, add-ons), backend-builder for the routes and jobs, frontend-builder for staff and
client screens.

### Phase 2: licence, manifest, verify, certificate

1. Key service, key table, signing, rotation; licence record and states.
2. Manifest builder, delivered zip, MANIFEST file, stored signed copy.
3. Public verify page, badge, rate limits.
4. Check files: browser mode, full check job, report; the command-line tool and its release.
5. Certificate PDF (A4, A3), screen version, language samples approved first.
6. Payment hooks: activate, suspend; Owner revoke and reinstate; key compromised flow.

Dependencies: Phase 1 files and project hash records; Settings company facts; owner-approved
certificate wording; Hindi and Arabic samples; the key service chosen by the architect.

## 15. Open decisions for the owner

Each has a recommended default; none blocks the Phase 1 design except Q1, Q3 and Q4.

1. **Who may mark delivered and correct the date?** Recommended: Owner and Support mark it;
   only the Owner corrects it, with a reason.
2. **Does an early grant need an authenticator code, and a default end date?** Recommended:
   yes, and 30 days unless staff choose "no end".
3. **Do clients see versions and changelogs before they have paid?** Recommended: yes, files
   locked with the amount owed and a Pay button (helps the client see progress). Alternative:
   hidden until access opens.
4. **If the agreed amount is raised after full payment, does access close until it is paid?**
   Recommended: yes (the rule is "100 percent of the project"), with staff warned and a
   suggestion to sell new work as an add-on. Alternative: access already earned stays.
5. **Does the client's "I accept" gate anything?** Options: nothing (recommended); starts a
   testing window; or counts as accepted after N days of silence. Legacy left the testing
   window and revision rounds blank.
6. **Download limits for project files.** Recommended: no count limit and no expiry while the
   project is paid or granted, a rate limit on links. Store keeps 5 downloads and 30 days.
7. **Draft and pre-release GitHub releases.** Recommended: ignored; staff may publish a
   pre-release by hand.
8. **When does a licence become active?** Recommended: on full payment only (matches
   ownership on full payment); an early grant never activates it.
9. **A reversed or disputed payment after delivery.** Recommended: automatic access close and
   licence suspension, the Owner decides to reinstate, revoke or collect.
10. **Public page names.** Client name off by default, switchable per licence (decided). Is
    the project name safe to show, or should each licence have a separate public display name
    (Recommended: a display name, default project name)?
11. **Where does the verify page live while the website waits?** Recommended: a public route
    of the panel app first, moved to the website later with `/<lang>/` and hreflang.
12. **Browser-only quick check, upload full check, and a public command-line tool.**
    Recommended: all three; the tool's source published for trust; releases signed.
13. **Line fingerprints in the manifest (S7).** Recommended: yes for text files under a size
    cap, so the tool can report unchanged lines offline. Alternative: files only in the tool.
14. **Who sees diff text.** Recommended: only the signed-in holder in the panel (9.6).
15. **Certificate details**: languages (one per PDF, recommended), signatory name and title,
    licence terms wording, which credentials are confirmed for printing, and whether a
    print-shop CMYK file is needed.
16. **Optional services**: does the client confirm the price before the bill is made
    (Recommended: yes, S6)?
17. **Support**: what free support covers, where the client asks while the Support page and
    tickets do not exist (Recommended: the "Report a problem" message and optional service
    request), the price and page behind "Extend support", per-project override, and whether a
    disputed payment pauses support.
18. **One repository to one project only.** Recommended: yes.
19. **Storage kept after a project closes.** Recommended: keep release copies while a licence
    exists or a payment is disputed, otherwise a retention set with the owner; cost is small
    but not zero.
20. **A 30-day support-ending mail** (S5): on or off.
21. **Licences for Store products** later, using the same engine.
22. **Credential and tax claims**: any ISO or registration printed on the certificate waits
    for the owner's confirmation per item.

## 16. Wireframes needed (text only, for approval, in this order)

1. Admin, Project > Delivery tab in four states (no repo, repo linked with versions, locked,
   delivered).
2. Admin, Link repository dialog and the "earlier releases found" step.
3. Admin, version row and secret-scan review.
4. Admin, Allow early download dialog and the grants list.
5. Admin, Mark delivered dialog (warnings, Completed offer).
6. Admin, Settings > Delivery, including GitHub and certificate facts.
7. Client panel, Delivery tab: locked with Pay, open, closed, and after delivery with
   support end, documentation, checklist, Accept and Report a problem.
8. Client panel, optional service request, and the staff approval screen.
9. Home attention items `delivery_ready` and `support_ending`, bell text, and the mails
   (access opened, new version, delivered, support ending).
10. Admin, Licence tab: prepare, preview, issue, revoke, suspend, key status.
11. Client panel, Licence and certificate screen and the badge.
12. Public verify page (valid, not valid, unknown) and the Check files page with its two modes
    and the report.
13. Certificate PDF layout, A4 and A3, in English, Hindi and Arabic.
14. Command-line output text.

## 17. Decisions to record

| Id | Decision | Answer |
| :--- | :--- | :--- |
| D1 | GitHub App, private repo, release becomes a version by webhook, copy in our storage with SHA-256 | Owner, 24 Dec 2026 |
| D2 | Download only after 100 percent payment; Owner or Finance may grant early download with a mandatory reason, in layer 1; mail and panel notice when access opens; `deliveredAt` starts 3 months free support | Owner, 24 Dec 2026 |
| D3 | Ed25519 licence, public random code, QR, verify page, manifest, report, website and tool; client name off by default | Owner, 24 Dec 2026 |
| D4 | Certificate PDF A4 landscape and A3, screen version, badge, facts from settings, existing PDF pipeline | Owner, 24 Dec 2026 |
| D5 | Handover package; assisted delivery as an optional paid service | Owner, 24 Dec 2026 |
| S1 | Delivery column and filters in Projects, no new rail item | |
| S2 | Chip on the client's project list | |
| S3 | Pay and download on one page | |
| S4 | Layer 1 row on the first download of each file | |
| S5 | 30-day support-ending mail | |
| S6 | Client confirms an optional service price | |
| S7 | Line fingerprints in the manifest | |
| S8 | Browser-only quick check plus full check by upload | |
| Q1 to Q22 | Section 15 | |

## Owner decisions (24 Dec 2026): recommended defaults accepted for Q1 to Q22

Highlights: Q3 clients see versions and changelogs before paying, files locked with the amount owed and a Pay button; Q4 raising the agreed amount after full payment closes access until paid; Q5 acceptance gates nothing, it is a record; Q8 licence active only on full payment; Q9 a reversed or disputed payment after delivery suspends access and the licence, the Owner decides; Q12 all three check modes with the command-line tool's source public; Q15 each credential printed on the certificate needs the owner's per-item confirmation; Q17 support request through "Report a problem" and an optional service request; free support is 3 months from `deliveredAt`. Verify page hides the client name by default. Early-download grants need a fresh code and end after 30 days unless staff choose no end.
