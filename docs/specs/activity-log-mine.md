# Activity log and log retention

Flow spec, 24 Dec 2026. Written by the design agent from the owner's three-layer decision of
the same day. No code, no wireframe yet. Items marked **Suggestion** wait for the owner to
accept or refuse; the owner's answer is written next to each in "Decisions to record".

Related specs: `staff-auth.md` (roles, step-up, audit log rules), `jobs.md` (daily and
monthly runs, outbox, Operations screen), `admin-wireframe.md` (rail, Audit page),
`sales-backend.md` (private R2 bucket through Loco storage).

## Why

- The security and money trail must be complete and permanent. It is small and cheap.
- Everything else we could log (who looked at what) grows without limit and is personal
  data. It is useful for weeks, then only as a rarely opened record.
- The company needs a way to keep the cost down and to answer a privacy request, without a
  developer touching the database, and without anyone being able to erase the trail of
  money or access.

Legacy: nothing to port. No purge, archive or read logging exists today. The only old flow
this changes is the single Audit list (see "What moves, what stays").

## Who uses it

| Person | Job they come to do | Sees |
| :--- | :--- | :--- |
| Owner | Check who looked at sensitive data; look at a risk signal; keep storage and cost in hand; hand a month to the CA or an authority; delete old activity on request | Everything below, on three Audit tabs |
| Support, Finance | Their own work; today they see only their own rows in Audit | Unchanged: their own security and money rows. No Activity tab, no Log retention, no archive |
| Customer | Check that nobody else is in their account | Only their own recent sign-ins (Suggestion S1), nothing else. Never staff views of their data (Q6) |
| Server (jobs) | Archive, clean up, record the result | Not a person; actor is the nil pid, as today |

Roles are checked on every request. A role without the permission gets 404 `not_found`,
as the other staff routes do. `owner_only` (403) is used only inside an allowed route.
Two new permissions, both Owner only, added to the one permission table that the API and
`permissions.ts` share (a test keeps them equal):

- `view_activity`: the Activity tab and its list.
- `manage_logs`: the Log retention tab, archive now, download, delete, rules.

## The three layers

| Layer | What | Where | Kept | Can the UI delete it |
| :--- | :--- | :--- | :--- | :--- |
| 1 Security and money trail | Today's `audit_logs`: sign-ins, password and 2FA changes, staff and role changes, settings, every money row with balance before and after, plus the new `log_*` rows below | `audit_logs`, append only (database triggers already refuse update, delete and truncate) | Forever. A "keep years" setting exists only as a reminder (see Settings). No code deletes layer 1 | Never |
| 2 Daily activity | Sensitive reads and risk signals only, not every click | New table `activity_events`, compact rows | Live in the database for the "live days" setting (default 90), then archived by month | Owner only, by month or year, with a fresh code, never the last 30 days |
| 3 Monthly archive | One compressed file per UTC month of layer 2 | Private object storage (R2; local folder in development, memory in tests), reached through Loco storage | Until an Owner deletes it, or the optional expiry setting (default off, Q2) | Owner only, same rules as layer 2 |

A "month" is always a calendar month in UTC. The screen shows the label with `Intl` and
says "UTC" once in the page text, so a row at 00:30 on the 1st in Mumbai may sit in the
previous month. Times in the lists use the staff member's own zone.

## Layer 2 events

Fixed list of ten names, snake_case like the staff contract names, stored and shown under
the same name (no second naming scheme as layer 1 has). The API sends the name; the apps
word it through Paraglide. Adding a name later is a code change plus a message in all three
languages, never free text.

| Event | Actor | Written when | Detail (fixed codes, never free text) |
| :--- | :--- | :--- | :--- |
| `bank_details_viewed` | customer or staff | A screen opens that shows the company's bank transfer details (customer paying; Owner opening the bank settings). Staff opening a client's own bank data is `client_data_viewed` instead (Q3) | scope: `company` |
| `data_exported` | customer or staff | An export is produced: a customer's account data, a list or report from staff, an Audit or activity export | scope: `account`, `invoices`, `clients`, `audit`, `activity`; row count bucket (1-100, 101-1000, over 1000) |
| `receipt_downloaded` | customer or staff | A receipt, invoice or quotation PDF is downloaded | document kind; document pid as subject |
| `file_downloaded` | customer or staff | A private file other than a paid store file is downloaded | file pid as subject. Paid store files stay in layer 1 as `store_file_downloaded` (Q4) |
| `client_data_viewed` | staff | Staff open a client's private data: contact and identity, billing profile, bank, documents. Opening a name in a list is not logged | area: `contact`, `identity`, `billing_profile`, `bank`, `documents`; user or organization pid as subject |
| `sign_in_new_device` | customer or staff | A successful sign-in from a device not seen on this account in the last 13 months | none |
| `sign_in_new_country` | customer or staff | A successful sign-in from a country not seen on this account in the last 13 months. The first ever sign-in is neither new device nor new country | none |
| `sign_in_failed_repeated` | customer or staff | The failure count of one account or one network crosses the threshold (default 5 in 15 minutes). One row per window, not one per failure | scope: `account`, `network`; count |
| `code_failed_repeated` | staff | Same for sign-in and step-up codes, as the lock is counted today | count |
| `access_denied_repeated` | staff | A staff session hits routes its role may not use 10 times in 10 minutes | count |

Considered and left out, to keep volume and cost low: every page view, every list or
search, successful ordinary sign-ins (layer 1 has them), single failed sign-ins (layer 1
has them and the lock uses them), IP rate-limit hits, API key use, anything a customer
does on their own non-sensitive screens.

### Keeping the volume down

- **Same actor, event and subject within 10 minutes is one row** with a count. Opening the
  same receipt five times writes one row.
- **A cap per actor per day** (default 200). When reached, one row `events_suppressed`
  is kept for that actor and day with the number skipped (internal marker, not in the list
  of ten, shown as "More events not recorded").
- Rows are small (see below), written with a single insert and no read-before-write except
  the device check, which reads one small table.
- Deletes and archive reads work in batches of about 5,000 rows, oldest first, so Neon is
  never held by one long statement.
- Rough size, as an assumption to check with real traffic: 10,000 events a day at about
  150 bytes is 1.5 MB a day, about 135 MB for 90 days, and about 4 MB a month once
  compressed.

### What a layer 2 row holds

Kept: row `pid`; time in UTC; event name; actor kind (`customer`, `staff`, `server`) and
actor `pid`; organization `pid` when there is one; subject kind and subject `pid`; a
network part of the IP; two-letter country from the edge header; a short device mark
(first 8 characters of an HMAC of the browser family plus a random device cookie, key from
the same secret store as the staff keys); a detail code; a count.

Never kept: names, emails, phone numbers, full user-agent text, file names, URLs and query
strings, amounts, bank or card numbers, anything a person typed, tokens or codes. Rows
carry `pid` only, so after an account is deleted its rows point at nothing that can be
resolved. The database's internal numbers never appear in a row copy, a file, a URL or a
response.

**IP handling (Suggestion S2).** For the data events (`bank_details_viewed`,
`data_exported`, both downloads, `client_data_viewed`) store only the network part from the
start: first three parts of an IPv4 address, first 48 bits of an IPv6 address. For the
risk events keep the full IP while the row is live, because the owner may need it to block
an address, and cut it to the network part when the month is written to the archive. The
archive file therefore never holds a full IP. Layer 2 is always rewritten by us before
archiving, so this needs no change to the append only rule.

Layer 1 holds full IPs already and cannot be updated. For new layer 1 rows, store the full
IP only on sign-in and security rows and the network part on money and settings rows
(Q5 asks the owner to confirm; existing rows stay as they are).

Device state is not a log: a small table `known_devices` (user or staff `pid`, device
mark, country, first and last seen) feeds the two "new" events and is pruned 13 months
after last seen.

## Flow: how a row is written

1. A request reaches a sensitive read. The handler calls one function to record the event
   after the access check has passed, so a refused request records nothing.
2. The function applies the 10-minute merge and the daily cap, and inserts the row.
3. **If the insert fails.** For `data_exported` and `client_data_viewed` the request is
   refused with `activity_unavailable` (a read of private data must not go unseen). For the
   other events the request goes on, a counter is raised and Operations shows "activity
   log not recording" (Suggestion S3; the owner may choose to fail open everywhere).
4. Risk events are written by the code that already counts failures and signs people in,
   not by a second counter.

## Flow: the screens

### Navigation (Suggestion S4)

Keep one rail item, **Audit**, and give Owners three tabs inside it; other roles see no
tabs and the page they have today.

```
Audit   [ Security and money ]  [ Activity ]  [ Log retention ]
         /audit                  /audit/activity   /audit/retention
```

Why: three rail items would crowd the rail for a rarely used feature; the Owner arrives
from one place; "Security and money" stays the default so nothing changes for anyone else.
Alternative if refused: Log retention as an Owner item under Operations.

Home's needs-attention list gains one item for the Owner when the archive failed or is
overdue (see failures).

### Audit, tab "Security and money" (existing)

Same list, same filters. Changes: new `log_*` actions appear and can be filtered; the
footer says "Kept permanently". Nothing here is ever archived or deleted, so it never
shows an archived or deleted marker.

### Audit, tab "Activity" (Owner)

1. Owner opens the tab. List of live layer 2 rows, newest first, same cursor paging as
   Audit (the cursor holds time and `pid`, never a row number).
2. Filters: who (customer or staff, by `pid`), event, organization, date range, country,
   "risk events only". Active filters live in the address like Audit's do.
3. A row shows time, event, who, subject, country, network, device mark and count.
4. Opening a row in a side panel shows the same fields and a link to the client or staff
   page by `pid`.
5. Export of what is on screen is `data_exported` with scope `activity`, and needs no code
   (it holds the same data the Owner can already see).
6. **Before the live window.** The list ends with a marker row stating what lies before
   the oldest live row, month by month:
   - archived: "2026-08 is in the archive. Download it in Log retention."
   - deleted: "2026-06 was deleted on 3 Dec 2026."
   - archive failed or running: "2026-09 is being archived" or "the archive of 2026-09
     failed".
   A date filter that starts before the live window shows the same marker above an empty
   or shortened list, never a plain "no results". The list never reads the archive files.
7. Empty live data shows the usual empty state. Load failure shows `LoadFailure` with retry.

### Audit, tab "Log retention" (Owner)

Top to bottom:

1. **Rules card**: live days (default 90), archive expiry (off by default), and the
   security trail "keep years" note. Saving needs a fresh code and writes
   `log_retention_changed`.
2. **Security and money trail card**: row count, oldest row date, size estimate, "Kept
   permanently, cannot be deleted here". If the "keep years" setting is filled and rows
   are older, a note: "N rows are older than the period set with the accountant. Nothing is
   deleted automatically." No buttons.
3. **Months table**, newest first, one row per UTC month that has layer 2 data or an
   archive: month; live rows; live size (estimate); archive status (none, running, ready,
   failed); archive size; archive date; per-row actions: **Archive now**, **Download**,
   **Delete**. Rows inside the last 30 days show Delete disabled with a short reason.
   A year header row groups months and carries **Delete year**.
4. A totals line: live size, archive size, estimated storage cost is not shown (prices
   change); only sizes.
5. Mobile: the table becomes cards; actions move into a menu.

### Archive now

1. Owner picks a month, presses Archive now. A dialog says what will happen. For a month
   already outside the live window: rows are written to a file and then removed from the
   database. For a month still inside the window: a copy is written and the rows stay
   (Suggestion S5; the monthly run later replaces the copy by the final file). No code
   needed: nothing is destroyed.
2. The request is accepted with 202 and a job is queued; the row shows "Running" and the
   tab refreshes itself every few seconds while any month is running.
3. Done: status "Ready", size, row count and SHA-256 shown; a `log_archive_created` row
   goes to layer 1. Failed: see below.
4. Pressing twice, or two Owners pressing together, returns the one running job.

### Monthly archive run (scheduled)

Cloud Scheduler already starts a daily and a monthly run. **Suggestion S6:** the daily run
checks whether any month has fully passed the live window (one cheap query) and starts the
job; the monthly run is the safety net that repeats it. That way a month's rows leave the
database between 90 and about 120 days old, not up to 150. The job key is dated
(`log.archive:<month>`) so it never repeats, as `jobs.md` requires.

Steps for one month, under a lock on that month so only one archive or delete touches it:

1. Mark the month "running". Record the highest row (time, `pid`) it will archive; later
   rows are not touched.
2. Read the month in batches by time and `pid`. Cut each IP to the network part. Write a
   ZIP holding `events.csv` and `manifest.json` (event list as of that version, row count,
   first and last time, schema version, SHA-256 of the CSV), uploading in parts to
   `log-archive/<year>/<month>/v<version>.zip`. The key and bucket are never sent to the
   screen. ZIP with CSV is chosen so the owner or the accountant can open it on any
   computer without a special tool (Q7).
3. Verify: object size and checksum from storage equal what was sent; the row count in
   the file equals the count read.
4. In one transaction mark the month "ready" with the numbers and write the layer 1 row.
5. Only then delete the archived rows in batches up to the recorded highest row, and set
   live rows to zero. The monthly total is checked again; any difference is reported, not
   hidden.
6. Rerun of a finished month does nothing. Rerun of a month that is ready but still has
   rows only finishes the deleting. A month "running" with no sign of life for 15 minutes
   is taken over, as stale jobs are in `jobs.md`.

### Download

1. Owner presses Download on a "ready" month. Suggestion S7: a fresh code is required
   because the file holds network parts, countries and device marks of many people (Q8).
2. The API checks `manage_logs` and the month, writes `log_archive_downloaded` to layer 1
   (month, version, actor), and returns a link that works for 5 minutes (a signed storage
   link in production; the API streams the file in development).
3. The link names no file path the person can edit. The URL carries only the month's `pid`.
4. If storage is down the answer is `storage_unavailable` and the button offers a retry.

### Delete a month or a year

Delete removes layer 2 rows still in the database and the archive file for that period.
It never touches layer 1.

1. Owner presses Delete on a month, or Delete year on a year header.
2. Dialog lists what goes: months, live rows, archive files, total size, and whether any
   month has no archive ("These rows were never archived and cannot be recovered").
   A year or month inside the last 30 days is refused by the server with `too_recent`
   regardless of the screen. A year counts as recent until its last day is more than 30
   days old; Delete year is therefore not offered for the current or just-ended year.
3. The Owner types a fresh authenticator code in the same dialog. A backup code does not
   count (as for every step-up). Wrong code is `invalid_code`, counted toward the code lock
   as today; a locked account gets `too_many_attempts`.
4. The server checks Owner role, the 30-day rule, that no archive or delete is running on
   those months (`busy`, 409), then writes the layer 1 row `log_activity_delete_started`
   with the period, row counts and sizes, committed on its own, and queues a delete job.
5. The job deletes live rows in batches, then the archive file, then marks the month
   "deleted" and writes `log_activity_deleted` with the final counts. The month stays in
   the table as "Deleted on <date>" with no actions, so the history is visible; only its
   numbers go to zero.
6. If the job stops partway the month shows "Delete incomplete" with a Retry button (same
   code rule, since a retry is a new request) and a `log_activity_delete_failed` row exists.
   The start row proves the intent even if the job never ends.
7. Both Owners hitting Delete at once get one job. The other sees `busy` or the running
   state.

Not offered, by design: deleting a single event, deleting by actor or event type (use the
account deletion flow for a person's own data, Q6), deleting layer 1, deleting the last 30
days, restoring an archive into the database (archives are download only).

## New layer 1 actions

All small, rare, and added to the staff contract names and to `STAFF_ACTIONS`. None carries
money, so they are not billing actions and all Owners with `audit: all` see them.

| Action | When | Target and detail |
| :--- | :--- | :--- |
| `log_archive_created` | An archive reached "ready" | month; version; rows; stored size; SHA-256; by staff `pid` or the server |
| `log_archive_failed` | An archive ended failed after the last retry | month; error code |
| `log_archive_downloaded` | A download link was issued | month; version |
| `log_activity_delete_started` | A delete was accepted | period; rows and files named; reason not asked (Q9) |
| `log_activity_deleted` | A delete finished | period; rows removed; files removed |
| `log_activity_delete_failed` | A delete stopped | period; error code |
| `log_retention_changed` | A rule was saved | setting name; old and new value |

## Failure cases

| Case | What happens | What the Owner sees | Data safety |
| :--- | :--- | :--- | :--- |
| Archive fails while reading the database | Job retries with backoff (5 attempts, `jobs.md`); month "failed" with `archive_failed` | Row shows "Failed" with Retry; Home needs-attention item; Operations lists the job | Nothing deleted |
| Storage down or credentials wrong | Upload fails; same retry; code `storage_unavailable` | Banner "The archive store is not reachable"; Download and Archive disabled until it answers | Nothing deleted |
| Upload ends but verification differs | File is deleted, month "failed", code `archive_mismatch` | As above | Nothing deleted |
| Server dies after verification, before the row delete | Month "ready" with rows left; next run finishes the delete only | "Ready" with live rows shown until finished | Archive exists first |
| Archive file exists with no ready row (crash before step 4) | Daily clean-up removes files not matched to a ready month after 7 days | none | n/a |
| Delete pressed while an archive of that month runs, or the reverse | Refused, `busy` | "This month is being archived. Try again when it ends." | No half state |
| Delete job stops partway | "Delete incomplete" with Retry; start row already in layer 1 | Banner on the row | Partial delete is allowed; it only removes what the Owner chose |
| Download link used after the file is deleted | Storage answers not found; screen asks to refresh | "This archive no longer exists" | n/a |
| Owner's code wrong or locked | `invalid_code` or `too_many_attempts`; nothing changes | Message in dialog | Nothing deleted |
| Owner's session expires during a dialog | Sign-in screen; the delete is not started | Back to the tab after sign-in | Nothing deleted |
| Activity insert fails | See "How a row is written", step 3 | Operations notice | Layer 1 unaffected |
| Archive overdue (a month fully past the live window still has rows, or the database holds rows older than live days plus 45) | Owner mailed once a day at most after two failed days (English only, staff mail), and the Home item stays | Banner on the tab | Storage cost rising only |
| Clock or late writers add a row to an already archived month | The monthly run archives a new version (v2) containing all rows, then removes the late ones. The old version is deleted after v2 verifies | Version shown in the table | Never loses rows |
| Account deleted by its owner | Layer 2 live rows naming that account are removed with it, because they are our own data about a person; archived files are not edited. They hold only `pid` values that no longer resolve | n/a | Layer 1 keeps `account_deleted` |
| Someone asks for "all you hold on me" | Layer 1 and live layer 2 can be searched by the person's `pid`. Archives cannot be searched, only downloaded and filtered by hand (Q6) | n/a | n/a |

## What moves, what stays

- **Stays:** every current layer 1 action, the append-only triggers, the Audit filters,
  the `own` scope for Support and Finance, step-up for sensitive changes.
- **Moves:** the Audit page becomes the first of three tabs; the Operations rail item stays
  where it is.
- **Stays in layer 1 on purpose:** `store_file_downloaded` (tied to a paid order) and
  per-failure `sign_in_failed` and `code_failed`. The lock logic counts them through
  `count_since`; moving them would change behaviour for no saving, because failed attempts
  on a locked account already add no rows. Layer 2 only gets the threshold event.
- **Dropped:** the idea that everything is one forever list. Anything personal and
  non-financial now ages out.

## Settings

All stored in the existing settings area, read by the API, edited only on the Log retention
tab, and each change needs a fresh code and writes `log_retention_changed`.

| Setting | Default | Limits | Meaning |
| :--- | :--- | :--- | :--- |
| Live days for activity | 90 | 30 to 365 | Days a month's rows stay in the database after the month ends. 30 is the floor so the undeletable window and the live window agree |
| Archive expiry months | off | 12 to 120, or off | Archive files older than this are deleted automatically by the daily clean-up, with the same layer 1 rows as a manual delete. Off means keep until the Owner deletes (Q2) |
| Security trail keep years | empty | 1 to 99, or empty | A reminder number from the CA. Nothing is ever deleted because of it |
| Archive format | ZIP with CSV | fixed | Not a setting in the UI |
| Not settings, fixed in code | | | the 30-day undeletable window, the 10-minute merge, the daily cap, failure thresholds, batch size, link life of 5 minutes |

Keeping thresholds out of the UI is deliberate: fewer ways to quietly weaken the log.

Words to add in Paraglide (`en`, `hi`, `ar`, same change, mail to staff stays English):
the three tab names, the ten event names, the `log_*` action names, month table headings
and statuses, dialog and banner texts, the marker texts, and the error codes below.
Dates, sizes and counts through `Intl`. Layout uses logical properties; month labels and
SHA-256 values stay left to right inside right-to-left pages.

Error codes the API returns (codes only): `not_found`, `owner_only`, `invalid_code`,
`too_many_attempts`, `too_recent`, `busy`, `nothing_to_delete`, `archive_not_ready`,
`archive_failed`, `archive_mismatch`, `storage_unavailable`, `activity_unavailable`,
`invalid_setting`.

## Customer sign-in history (Suggestion S1)

The owner said "if at all". Proposal, small:

1. Panel, Account, Security: a list "Recent sign-ins", last 30 from the past 90 days,
   with time in the customer's zone, country, a short device label (for example browser and
   system) and "this device".
2. Source: layer 1 `sign_in` rows, which need a country and a device label stored on the
   row (two small columns; the architect decides where).
3. A mail to the customer, in their language, on `sign_in_new_country` (not on every new
   device) with a link to change the password. Uses the existing mail job.
4. The customer sees nothing about staff views of their data (Q6).

Refuse S1 and customers see no history; layer 2 still records the risk events.

## Cost summary

- Layer 1 grows slowly and is mostly money rows. No change in cost.
- Layer 2 is kept to ten events, merged and capped, so the live table stays at about
  a hundred megabytes for ordinary traffic.
- Archives are compressed files in R2: a few megabytes a month, no egress fee, inside the
  free storage for many years.
- No per-click logging, no per-request job, no extra schedule. Deletes and archive reads
  are batched and run as jobs, not in a request.
- Architect option: partition `activity_events` by month, so deleting a month is dropping
  a partition (instant, no vacuum). This needs the time column in the primary key. Left to
  the architect; the flow above works either way.

## Decisions to record

Owner decisions from 24 Dec 2026 (taken as given):

1. Three layers as described. Layer 1 never deleted from the UI; retention years is a
   setting; no default deletion.
2. Layer 2 default 90 days, a setting.
3. Monthly archive by the scheduled job to compressed object storage, then removed from the
   database; the Owner can download a month.
4. Staff screen "Log retention": size per month, archive now, download, delete month or
   year of layer 2. Owner only, fresh 2FA, recorded in layer 1, last 30 days protected.

Suggestions for the owner to accept or refuse (write the answer here):

| Id | Suggestion | Answer |
| :--- | :--- | :--- |
| S1 | Customer "Recent sign-ins" and a mail on new country | |
| S2 | Network part of the IP only, from the start for data events and at archive time for risk events; same for new money and settings rows in layer 1 | |
| S3 | Refuse the request when `data_exported` or `client_data_viewed` cannot be logged; others fail open with an Operations notice | |
| S4 | One Audit rail item with three Owner tabs | |
| S5 | Archive now on a month still in the live window writes a copy and keeps rows | |
| S6 | The daily run starts due archives; the monthly run is the safety net | |
| S7 | Download needs a fresh code | |

## Open questions for the owner

- **Q1. What does 90 days mean?** This spec reads it as days in the database, after which
  the month goes to the archive (so rows leave at 90 to about 120 days). If you meant
  "everything is gone after 90 days", the archive would not be wanted, so we assume the
  first reading.
- **Q2. Should archives expire?** Archives hold personal data (network part, country,
  device mark). Keeping them forever may conflict with privacy law in some countries.
  Proposal: ask the company's lawyer or CA; the setting exists and is off by default,
  so nothing is lost until you choose. What number of months do you want to start with?
- **Q3. "Viewing bank details".** Does it mean a customer opening the company's transfer
  details, the Owner opening the bank settings, staff opening a client's bank data, or a
  customer's own saved bank details (if the product will have them)? The spec covers the
  first two as `bank_details_viewed` and the third as `client_data_viewed`. Customers paying
  is common, so this event may be noisy.
- **Q4. Store file downloads.** `store_file_downloaded` is in layer 1 today. Keep it there
  (assumed), or move to layer 2 so layer 1 stays only for security and money?
- **Q5. Layer 1 IP.** Layer 1 cannot be changed after writing, so every full IP stored there
  is permanent. Confirm S2 for new rows. For existing rows: leave, or have a one-time,
  reviewed migration (which would need an exception to the append-only rule, and we do
  not recommend it)?
- **Q6. Privacy requests.** Does the company want to show customers who from staff looked
  at their data? Archives cannot be searched by person. Is a manual search by `pid`
  acceptable for a rare request, or does a person-level delete or export tool need to be
  specified later?
- **Q7. Archive format.** ZIP with CSV (readable by anyone) or gzip lines of JSON (smaller,
  easier for programs)? Does the CA need to open it?
- **Q8. Is a download as sensitive as a delete?** We suggest yes for the code (S7).
- **Q9. Reason for delete.** Should the Owner have to type a reason when deleting? It
  costs one field and makes the layer 1 trail clearer. Not required by this spec.
- **Q10. Who else may see Activity?** Owner only today. A second Owner is the only extra
  person who sees it; Finance or Support do not. Confirm.
- **Q11. Years for layer 1.** Waiting for the CA. Until then the setting is empty.
- **Q12. Encryption of archives.** Private bucket, no public URL and the provider's
  encryption at rest are assumed enough. If the owner wants the file encrypted with our own
  key, it needs key rotation and a lost-key plan like the staff secrets, and the owner could
  no longer open a file without the app.

## Tests the spec expects

1. A role other than Owner gets 404 on every new route, and no `pid` of another
   organization's data leaks in any row.
2. Delete without a code, with a wrong code, with a backup code, within 30 days, and
   during an archive each change nothing.
3. Archive of a month: file row count equals database count; rows are removed only after
   verify; rerun after a crash at each step ends in the same state.
4. Delete writes the start row even when the job fails; the final row appears only on
   success.
5. Layer 1 rows can still not be updated or deleted by any code path.
6. The same event within 10 minutes writes one row; the daily cap writes one marker.
7. The Activity list shows the right marker for archived, deleted, running and failed
   months, and never reads archive files.
8. No row, file, URL or response contains a database row number, a name, an email or a full
   user-agent.
9. Times in UTC; month edges tested at 23:59:59 and 00:00:00 UTC.

## Screens that need a wireframe

Text wireframes, one at a time, each approved by the owner before building:

1. Audit page with the three tabs (Owner view and the unchanged view for other roles).
2. Activity tab: list, filters, row side panel, and the "before the live window" marker
   states (archived, deleted, running, failed).
3. Log retention tab: rules card, security trail card, months table with year headers,
   and its mobile card layout.
4. Archive now dialog, with the running and failed row states.
5. Download confirmation with code (if S7 is accepted) and its failure message.
6. Delete month and Delete year dialog with the code field, the "never archived" warning,
   and the refused states (`too_recent`, `busy`).
7. Banners: storage not reachable, archive overdue, delete incomplete; plus the Home
   needs-attention item.
8. Panel, Account, Security: Recent sign-ins (only if S1 is accepted), and the new-country
   mail text.
