# Activity log and log retention: wireframes (condensed)

Status: draft for the owner, 24 Dec 2026. Text only; nothing is built until each screen is approved. Spec: `activity-log.md`. Labels are message keys (en, hi, ar together); dates, sizes and counts through `Intl`; "month" is a UTC month; Hugeicons rounded only; parts come from coss ui and the admin's shared pieces (`PageHeader`, `EventTable`, `EmptyState`, `LoadFailure`, `CodeInput`, `FilterSelect`, `SearchInput`).

Owner answers applied: Q1 90 days in the database then archive; S1 customer sees own recent sign-ins plus mail on a new country; S2 network part of IP only; S3 fail closed for exports and staff views of private data; S4 one Audit rail item with three Owner tabs; S5 "archive now" on a live month only writes a copy; S6 daily run starts due archives, monthly run is the safety net; S7 download needs a fresh authenticator code; Q2 archives never expire by default; Q7 ZIP with CSV.

## Who sees what

| Role | Audit | Activity tab | Log retention tab | Home item | Customer sign-ins |
| :-- | :-- | :-- | :-- | :-- | :-- |
| Owner | Three tabs | Yes (`view_activity`) | Yes (`manage_logs`) | Yes | n/a |
| Support, Finance | Today's page, own rows, no tabs | 404 page | 404 page | No | n/a |
| Customer | n/a | n/a | n/a | n/a | Own sign-ins only, in the panel |

API checks roles; hiding on screen is a courtesy only.

## Shared states

Loading: skeleton of final shape. Empty: icon, one line, one hint. Error: message for the code plus Retry, filters stay. Busy: row badge "Running" with spinner, actions off, tab refreshes every 5 s while a month runs. Sending: pressed button spins. Session ended: sign in, return to the same tab, nothing started. Focus: dialogs focus the first field, trap focus, Esc closes, focus returns to the opener; one `aria-live="polite"` region; disabled actions give a text reason; colour is never the only signal.

## 1. Audit page, three tabs

```
  Audit                                              (nav_audit)
  [ Security and money ]  [ Activity ]  [ Log retention ]
  (tab content)
```
Three route links: `/audit`, `/audit/activity`, `/audit/retention` (address is the state; filters stay per tab). Security and money is default, gains the new `log_*` actions in the action filter, footer `audit_kept_permanently`, never shows archived or deleted markers. A dot on the Log retention tab when a month failed, is overdue, a delete is incomplete or storage is down. Support and Finance see today's page without tabs. Mobile: own sideways-scrolling tab strip. RTL: strip starts at the right; arrow keys swapped. Alternative B: move Log retention into Settings under "Data and privacy" (not recommended).
Decisions: tab labels; attention dot (recommended yes); rail item stays "Audit" (recommended yes).

## 2. Activity tab (Owner)

Filters: event (ten names plus `events_suppressed`), who, organization, country, date range, "risk events only", Clear, Export (records `data_exported`, scope activity). Columns: time (viewer zone, newest first), event (icon, word, fixed name), who (resolved name, `activity_account_gone` if deleted), subject (link by `pid`), country, network part, device mark, count ("x3" when merged). Row click or Enter opens a side sheet (bottom drawer on mobile) with all fields and the row `pid`, never a row number.

Markers at the list end, one per month, newest first, never reading archive files: archived (link to Log retention at that month), running, failed (link), deleted on a date, delete incomplete (link), "nothing is kept". An older date filter shows the same markers above an empty list (`marker_filter_before_window`), not a plain "no results".

States: empty with and without filters, load failure keeps filters, "load more" failure toast, `banner_not_recording` banner, export failure toast. Mobile: cards; network, device mark and count move to the drawer. RTL: times, ranges, marks, counts and months stay left to right; side sheet opens from the inline end. Keyboard: arrow keys between rows, Enter opens, Esc returns focus to the row.
Better flow: a coverage line above the table ("Live from 25 Sep 2026. Earlier: 2 archived, 1 deleted").
Decisions: coverage line; resolved names (recommended); country as name plus code; export row limit and formats; show the "more events not recorded" marker (recommended yes); Support and Finance get the not-found page.

## 3. Log retention tab (Owner)

Cards: Rules, Security and money trail, Months table.
- Rules: days kept in the database (30 to 365, default 90), archive expiry (never by default, or 12 to 120 months), years the accountant says to keep the trail (reminder only, may be empty). Save opens the fresh-code dialog and states the effect in numbers first ("N months will be archived at the next daily run", "N archive files older than 36 months will be deleted"). A saved change writes `log_retention_changed`.
- Trail card: no buttons by design; "kept permanently, cannot be deleted here", row count, oldest date, size; a note when rows are older than the years set (nothing is deleted).
- Months table, newest first, years as groups (current open, older collapsed); columns month, live rows, live size, archive status, archive size, archived on, actions; footer totals. Delete year hidden for the current and just-ended year. Rows inside 30 days show "Protected until <date>" as text. SHA-256, row count, first and last time and version in the row detail.

| Status | Actions |
| :-- | :-- |
| None | Archive now; Delete if past 30 days |
| Copy only (S5) | Archive now again, Download; no Delete before 30 days |
| Running | none, row inert |
| Ready | Download, Delete (rows left shown if any) |
| Failed | Retry; Delete if past 30 days |
| Deleting | none |
| Delete incomplete | Retry delete |
| Deleted on date | none; row stays as history |

Each card has its own `LoadFailure`. Refresh failure keeps last data with Retry. Storage down: Download and Archive now replaced by `storage_unavailable_short`. Mobile: one card per month, status badge top right, primary action at the bottom, others in a menu; dialogs become bottom drawers. RTL: month labels, sizes, counts and SHA-256 stay left to right. Alternative B: months table first, rules and trail below (recommended; keep the rules card open until the first save).
Decisions: card order; collapse older years; SHA-256 in the row detail only; "last changed by"; a fresh code for every rule save; effect numbers in the dialog (recommended); bottom drawers on mobile.

## 4. Archive now dialog (no code needed; the file is verified before rows are removed)

Past the live window: explains three steps (write file, check file, only then remove rows; cannot be put back in the list). Live month (S5): "Save a copy" — rows stay, month is archived again later and replaces the copy, events after the copy are not in it. After pressing: row shows Running, then Ready with size and date. Cases: already running (toast `archive_already_running`), nothing to archive (`archive_nothing`), storage down (in-dialog error plus banner), failed (row shows Failed, "Nothing was deleted", Home item appears), network error (dialog stays), counts read fresh on open. Mobile: bottom drawer. Keyboard: focus starts on the title.
Decisions: no code for archive now; label "Save a copy" for live months (recommended); show only the latest version of a month, or both.

## 5. Download confirmation with fresh code (S7)

Step 1: warning (file holds network ranges, countries, device marks; the download is recorded), file name and size, contents (events.csv, manifest.json), authenticator code (backup codes do not work). Step 2 after a correct code: "Your file is ready", link works 5 minutes (countdown updated about every 30 s), SHA-256 with copy, a "Download file" button (must start from a press). After expiry: "Get a new link" asks for a new code. Cases: invalid code (field cleared, focus back), too many attempts (locked), storage down, archive deleted meanwhile, not ready, expired link, session ended, network error (code kept). Last digit does not auto-submit. Mobile drawer with numeric keyboard and one-time-code autofill. Download writes a layer 1 row.
Decisions: two steps (recommended); SHA-256 in the dialog; typed reason (skipped).

## 6. Delete month or year (Owner, fresh code)

Month: states removals (live rows, archive file, total size), "the security and money trail is not touched", code field, destructive "Delete 2026-06" button off until six digits. Year: list of months with a scrollable table, totals, a tick box "I understand <month> is gone for good" shown only when a month was never archived (button needs it). Dialog closes on the 202 answer; row shows Deleting, then "Deleted on <date>" with no actions, or Delete incomplete with Retry delete. Cases: too recent, busy, nothing left, invalid code, too many attempts, two Owners together, network error, session ended. Mobile: bottom drawer, month list scrolls, code and button pinned.
Decisions: tick box for never-archived months (recommended); optional typed reason (recommended); also type the year; name the period on the button; no Delete while an archive runs.

## 7. Banners and Home item

Banners (at most three, most serious first, not dismissible, on Activity and Log retention): storage not reachable (Check again), archive overdue (Show months), delete incomplete (Retry delete), not recording (S3, Open Operations). Staff meet `error_activity_unavailable` when S3 refuses a request. The Owner gets at most one mail a day after two failed days. Home "Needs attention" gets one Owner-only line for months that are Failed, overdue or Delete incomplete (`attention_archive`), opening `/audit/retention` at the first month in trouble; hidden at 0.
Decisions: one Home line or several; muted "could not check archive status" line if the check fails (recommended); overdue mail stays English; "not recording" banner on the Security tab too (recommended yes).

## 8. Customer panel: recent sign-ins and the new-country mail (S1)

Panel Account has no Security page, so add a full-width "Recent sign-ins" section after Sessions: last 90 days, up to 30; each row has device icon, browser and system, country name (`Intl.DisplayNames`), time in the customer's zone, badges "This device" and "New country"; never an IP or network range, staff views or organization names. Buttons: Change password, Sign out everywhere, Show more. States: loading, empty (`signins_empty`), unknown place, error with Retry. Better placement: a "Last sign-in" line at the top of Account with a link to the full list.
New-country mail: only on `sign_in_new_country`, in the customer's language, shows country, device and UTC time, a button to the panel Account page (no token and no pid in the link), no IP, Arabic in `dir="rtl"`; security wording human-reviewed.
Decisions: section or "Last sign-in" line (better); "New country" badge in the list; mail time in UTC with a label or customer's zone; failed attempts in the list (spec says successful only); mail button target (Account page, safer); device label storage is for the architect.

## Cross-cutting

Hindi and Arabic copy for event names, statuses and banners; download and delete warnings need human review. "Protected until <date>" must not read as a retention promise. Because S3 fails closed, a database fault stops staff exports and client-data views; decide who gets the "not recording" alert mail (all Owners?). Spec notes: the spec says "Panel, Account, Security" but the panel has no Security page; the S5 "copy only" status is missing from the spec's status list.

## Owner decisions (24 Dec 2026): recommended defaults accepted

Months table first with rules open until the first save; coverage line above the Activity table; attention dot on the Log retention tab; optional typed reason on delete; tick box before deleting a never-archived month; resolved names in the Who column; "Save a copy" label for live months; two-step download with SHA-256 in the dialog; one Home line for failed, overdue and incomplete months with a muted "could not check" line; "Not recording" banner on the Security tab too; overdue mail stays English; panel shows a "Last sign-in" line with a link to the full list; "New country" badge in the list; new-country mail shows UTC time with the label, button goes to the Account page; successful sign-ins only. Add the S5 "copy only" status to the spec's status list.
