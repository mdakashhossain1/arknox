# Activity log (backend)

Status: API and database built 24 Dec 2026 on `activity-log-backend`. No screen: the text
wireframe is drawn separately and waits for the owner's approval. The owner's decisions of
24 Dec 2026 are marked **Owner**; the rest are choices made while building, each with its reason.

## Three layers

| Layer | Where | What | How long |
| :--- | :--- | :--- | :--- |
| 1 | `audit_logs` | who changed what, as before, with 7 new actions | always; no screen or API deletes it, and its triggers refuse every update and delete (**Owner**) |
| 2 | `activity_events` | who looked at or took what: 10 fixed events | in the database until the month's days are over (**Owner**) |
| 3 | one ZIP per UTC month in private storage | layer 2 rows as CSV with a manifest | for ever, unless an Owner sets a limit (**Owner**) |

New layer 1 actions: `activity_archive_created`, `activity_archive_failed`,
`activity_archive_downloaded`, `activity_delete_started`, `activity_delete_completed`,
`activity_delete_failed`, `activity_retention_changed`. The target is the month; for a created
archive also the file's version and state (`2026-08 v2 ready`). Work the server starts by itself
has no staff member in it.

## Layer 2: events

| Event | Written when |
| :--- | :--- |
| `bank_details_viewed` | a client or an Owner is shown the company's bank details |
| `data_exported` | a client takes out the payment report (`GET /organizations/{pid}/payments/export`) |
| `receipt_downloaded` | a client or staff download a receipt PDF |
| `file_downloaded` | a bought file, a transfer slip, a quotation PDF or proof, a lead's file or a company certificate is downloaded |
| `client_data_viewed` | staff open one client, project, balance, service, order, quotation or lead |
| `sign_in_new_device`, `sign_in_new_country` | a client or staff sign in from one not seen before |
| `sign_in_failed_repeated` | 5 wrong passwords within 10 minutes |
| `code_failed_repeated` | 5 wrong authenticator or one-time codes within 10 minutes |
| `access_denied_repeated` | 5 requests within 10 minutes for something the person may not open |

A row holds public ids (who, the client, the subject), the network part of the address (IPv4
/24, IPv6 /48), the country as two letters, the device as two fixed words such as
`chrome/windows`, a count and two times. Never a name, email, amount, file name, full address,
browser text or free text (**Owner**). Checks in the database refuse anything else.

- **Names.** The owner wants names in the list and none in the row. The name is looked up when
  the list is read. `gone: true` with no name means the account was deleted.
- **Merging (Owner).** The same person, event and subject within 10 minutes of the first row is
  one row whose count grows. The 10 minutes do not slide, or a busy screen would stay one row
  all day.
- **200 rows a day for each person (Owner).** The first 190 are full rows. The last 10 are one
  row for each event that only counts (`over_limit`, no subject). With a hard stop at 200 the
  fail-closed rule would either lock staff out for the day or let views go unwritten.
- **When a write fails (Owner).** A data export, and staff reading or downloading what belongs
  to a client, answer `503 activity_unavailable`. Everything else goes on. The failure is
  counted in `activity_write_failures`, and `GET /admin/jobs/summary` answers
  `activity: { writeFailures, lastFailureAt, failedMonths }` for the Operations screen (last two
  UTC days; `failedMonths` counts archives and deletions that failed).
- Not written: list pages (they hold no private detail of one client) and downloads through a
  public quotation link (nobody is signed in there). A client's `access_denied_repeated` has no
  network, country or device.
- Wrong passwords for an address without an account belong to nobody and are only in the
  existing limits.

### Country and device

The country is not looked up from the address. It is read from the header that
`CLIENT_COUNTRY_HEADER` names, `cf-ipcountry` on Cloudflare, so its accuracy is Cloudflare's. The
API refuses to start when that is set without `CLIENT_IP_HEADER`: without a trusted proxy a
visitor could name their own country. When the header is off, missing, `XX` (unknown) or `T1`
(Tor), the country is unknown: no event, no mail, and an empty country in the lists.

A device is known by a random cookie (`__Host-arknox_device`, 400 days, `HttpOnly`); only its
hash is stored. The first sign-in only teaches what is usual, also for accounts that existed
before this was built. Clearing cookies makes a new device.

## Layer 3: archives

`activity_archives` has one row for each month, and it stays after a deletion as history.

| Status | Meaning |
| :--- | :--- |
| `none` | no archive yet; the rows are in the database (not stored, only answered) |
| `running` | asked for or being written |
| `copy_only` | a checked copy of a month still within its days; every row is still here (**Owner**) |
| `ready` | the last file, checked; the rows are removed |
| `failed` | the last try failed; no row was removed, and an older copy still counts |
| `deleting`, `delete_incomplete`, `deleted` | an Owner's deletion: under way, stopped half way, done (`deletedAt`) |

1. A month is due once its last day is `keepDays` old (default 90).
2. The job writes `activity/<pid>-<version>.zip`: `activity-YYYY-MM.csv` and `manifest.json`
   (month, version, rows, bytes, SHA-256 of the CSV).
3. It reads the file back from storage and compares size, SHA-256 and row count.
4. Only then the rows are deleted, 5,000 at a time. If the database holds more rows than the
   file, nothing is deleted and the job fails.
5. A job that died can run again at any point. Once rows started to go, the file is never
   written again, or it would lose what already left.

- **Archive now (Owner).** For a month within its days it makes a copy and removes nothing. Each
  new file has the next version and takes the place of the one before, which is deleted only
  after the new one is checked. When the month's days are over, the last archive replaces the
  copy. No code is asked, since nothing leaves or goes away.
- **One at a time (Owner).** Archive and deletion hold the same PostgreSQL advisory lock for the
  month. The second one gets `409 month_busy`.
- **Runs (Owner).** The daily run starts what is due, and tries failed months that are due again.
  The monthly run does the same as a stand-by. A month is started once a day at most.

### Deletion (Owner)

Owner only, with a fresh authenticator code; a backup code is refused. The start is in layer 1
before anything happens, in the same transaction as the job. The job deletes every version of the
file, makes sure it is gone, deletes the rows, and writes the end. After 5 failed tries it writes
`activity_delete_failed`, and the Owner can ask again. A month with a day in the last 30 is
refused (`409 too_recent`), and a trigger on the table refuses it too, whoever asks.

### Download (Owner)

Owner only, with a fresh code. The link works once, for 5 minutes, for the Owner who asked. The
file is checked again before it is sent, and the download is written in layer 1.

### Settings (Owner)

| Setting | Default | Allowed |
| :--- | :--- | :--- |
| `keepDays` | 90 | 30 to 365 |
| `archiveKeepMonths` | `null`: files are never deleted by themselves | 3 to 120, counted from the day a file was archived |
| `auditKeepYears` | `null` | 1 to 50; a reminder only, nothing deletes layer 1 |

Every change needs a fresh code, because a shorter time removes rows sooner, and is in layer 1
with the old and new value.

**Two rules that pull apart.** Deleting needs an Owner and a code, yet a limit for files deletes
them with nobody there. The code is asked when the limit is set. It is off by default, and each
deletion is in layer 1 without a staff member. If this should not exist at all, leave the setting
off the screen: it stays `null`.

## API

All under `/api/v1/admin/activity`. Reading needs `view_activity`, the rest `manage_logs`; both
belong to Owners only. Support and Finance get `404` for all of it (**Owner**). Only public ids
leave the server.

| Route | What |
| :--- | :--- |
| `GET /` | rows, newest first, 20 a page: `event`, `count`, `firstAt`, `lastAt`, `actor {pid, kind, name?, gone}`, `organization?`, `subjectPid?`, `country?`, `network?`, `device? {browser, system}`, `overLimit`. Filters `event`, `actor` (`staff`, `customer` or a pid), `organization`, `from`, `to`, `cursor` |
| `GET /months` | every month: `status`, `rowsHeld`, `heldSize`, `firstAt`, `lastAt`, `file? {version, archivedAt, size, sha256, rows}`, `pid?` (there is a file to download), `deletedAt?`, `archiveOn?`, `deletable` |
| `POST /months/{YYYY-MM}/archive` | archive now, or copy |
| `POST /archives/{pid}/link` | `{code}` → `{url, expiresAt}` |
| `GET /downloads/{token}` | the file |
| `POST /deletions` | `{months, code}`, up to 24 months |
| `GET`, `PUT /settings` | both limits must be sent, as a number or `null` |

The last page of the list has `months: [{month, mark}]`: what became of the months whose rows are
no longer in it. `archived`, `running` (also while deleting), `failed`, `deleted`,
`delete_incomplete` or `nothing` (no row was ever written). A month whose rows are all still
listed has no mark. The marks follow `from` and `to`, not the other filters.

`version` counts the month's files from 1. `heldSize` is the rows' size in the table without
indexes; `size` is the ZIP's.

Error codes: `activity_unavailable`, `too_recent`, `month_busy`, `nothing_to_delete`,
`nothing_to_archive`, `archive_not_ready`, `archive_unreadable`, `invalid_code`,
`invalid_request`, `not_found`.

## The client's own sign-ins (Owner)

`GET /api/v1/auth/sign-ins`: the signed-in person's own successful sign-ins, newest first, at
most 30 of the last 90 days: `at`, `country` (two letters, named by the panel in its language) and
`device {browser, system}`. No address of any kind.

Successful sign-ins are not among the ten events, and an Owner may keep those for only 30 days, so
this list has a table of its own, `client_sign_ins`, cleaned after 90 days and deleted with the
account.

A client signing in from a new country gets a mail in the account's language with the country,
the device, the UTC time and a button to the Account page. It also links to a new password,
since the Account page has no form for one. It is sent only to a checked address, because
another one may be somebody else's. Staff get no mail, only the event.

## Storage

The code uses the app's own storage driver: local files in development, memory in tests. On this
branch production has no storage set up. The R2 settings and the `r2` build feature are on
`integration-fixes`, so archives work in production only once both branches are together. Until
then a production archive fails safely: the month shows `failed` and no row is removed.

## Known limits

- The panel's "Export" button still makes its file in the browser from the report it already has.
  It must call `/payments/export` before the rule on exports covers it; screens were out of scope.
- The database trigger protects the last 30 days from a delete, not from somebody who can alter
  the database itself.
- Not checked: a real R2 bucket, Cloudflare's real header, and the tests on Windows.
