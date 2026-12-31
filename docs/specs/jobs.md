# Background jobs

Approved by the user, 2026-12-13. Interface built 2026-12-19; nothing deployed.

## Why

The API uses Loco's PostgreSQL queue, whose worker polls the database even when there is nothing
to do. On Cloud Run with Neon, which bill by use, that keeps the server and database awake.
Production pushes work to the API instead. No Redis is needed for this.

## Design

```
API ──> outbox row (same transaction) ──> Cloud Tasks ──> POST /internal/jobs/{pid}
Cloud Scheduler ──> POST /internal/schedules/{name}
```

| Kind | Trigger | Examples |
| :--- | :--- | :--- |
| Immediate | Cloud Tasks | email, `mark-paid` to a monitor, receipts |
| Timed | Cloud Scheduler | invoices on the 1st, auto-pay on due dates, reminders, hosting sync, clean-up |

- Development and tests keep Loco's queue. Code enqueues through one interface; the
  environment picks the delivery.
- Outbox: the job row is written in the same transaction as the change that needs it. The task
  is created after commit. A scheduled sweep sends rows that were never delivered.
- A task carries only the job `pid`, never tokens, amounts or personal data.
- Handlers are idempotent: a finished job does nothing when called again, and money moves are
  unique per bill.
- Retries with backoff come from Cloud Tasks. After the last attempt the job is marked failed
  and staff can see and retry it.
- Internal endpoints accept only a Google-signed token for one of our service accounts and the
  route's audience. Anything else is answered 403 `internal_forbidden`.
- Few schedules: one daily run and one monthly run start the smaller jobs, plus the sweep. The
  sweep runs rarely enough for the database to sleep in between.

## To confirm before deploy

- Current prices and free limits of Cloud Tasks, Cloud Scheduler, Cloud Run and Neon.
- That production runs no queue worker.
- If hosting moves to a fixed-price server, Loco's queue can stay and this design is not needed.

## Built

- `jobs` table is the outbox. `jobs::enqueue` writes a row inside the caller's transaction;
  `jobs::dispatch` hands it over after commit. A `unique_key` makes a repeated run write
  nothing new (the daily run uses `billing.autopay:<date>`).
- Delivery is chosen by `settings.jobs.delivery`: `loco` (default, all environments) or
  `cloud_tasks`. With `loco` the internal endpoints answer 403 unless `jobs.dev_bypass` is on.
- Each delivery runs through `jobs::run`: it takes the row (`queued`, or `running` and
  silent for 15 minutes), runs the handler, and marks it `done`, `queued` again with the
  error, or `failed` after 5 attempts. A finished job does nothing when called again.
- Cloud Tasks: one task per delivery, named `<job pid>-<send number>`, calling
  `POST /internal/jobs/<pid>` with a Google OIDC token. `204` ends it, `503` asks for a retry.
- Timed runs: `POST /internal/schedules/{daily|monthly|sweep}`. Daily starts auto-pay and
  the clean-up; monthly starts the due archives of the activity log as a stand-by; the sweep resends queued
  jobs not sent for an hour and running jobs silent for 15 minutes.
- Tokens are checked against Google's published keys: RS256 signature, issuer Google,
  one of our service accounts (`CLOUD_TASKS_SERVICE_ACCOUNT`, comma separated; the first signs
  the tasks we create) with a verified email, the time window, and the endpoint's own
  audience: `CLOUD_TASKS_AUDIENCE` + `/jobs` for tasks, + `/schedules` for Cloud Scheduler.
  A token for one cannot open the other.
- Only the delivery that holds a job's claim can finish it. A delivery that died without an
  answer still uses an attempt, so a job that keeps crashing ends `failed` (`abandoned`).
- Retention (chosen 2026-12-19, as no rule was set): the daily clean-up job
  (`jobs.cleanup`) deletes `done` jobs that finished more than 90 days ago, oldest first,
  at most 10,000 a day. Queued, running and failed jobs are never deleted; failed ones stay
  for staff. A `unique_key` stops a repeat only while its row exists, so keys must not come
  round again after 90 days; date them, as the daily run does. The same job deletes store
  download links that ended over a day ago.
- Mail is a job too. Account mail (`mail.account_verify`, `mail.account_reset`) names the
  user and staff mail (`mail.staff_link`, `mail.staff_code_locked`) names the staff member,
  by `pid` only. The handler reads the address, makes the link's token or reads the lock end
  when it writes the mail, and sends nothing when the mail is no longer wanted (address already
  checked, reset request too old, invite accepted, lock over). Only a hash of a token is
  stored. The job row is written in the same transaction as the request. `JobWorker` is the only Loco worker; nothing else is
  queued on Loco directly.
- Project mail (`mail.project_notice`) names a notice and a user by `pid`. Billing code
  writes these jobs deep inside shared money commands, so the caller runs its work inside
  `notices::sending`, which collects the pids that work wrote and hands over only those
  once it ends (in the background with Cloud Tasks, so the answer does not wait). Another
  organization's waiting jobs are never sent by someone else's request; the sweep covers
  any that were missed.
- Payment reminders (21 Dec 2026): the daily run also starts `billing.reminders`
  (`billing.reminders:<date>`), which mails reminders while they are on, and each reminder mail
  is a `mail.payment_reminder` job naming the reminder and the person. Bank transfer decisions
  are mailed by `mail.bank_transfer` jobs. See `projects-billing.md`.
- Activity log (24 Dec 2026): the daily run also starts `activity.due` (`activity.due:<date>`),
  which starts an `activity.archive` job for each month past its days; the monthly run starts it
  too, as a stand-by. `activity.delete` deletes a month an Owner chose, and `mail.new_country`
  tells a client about a sign-in from a new country. After the last failed try of an archive or a
  deletion the audit log says so. See `activity-log.md`.
- Contact messages (31 Dec 2026): the timed run `contact-purge` (`POST /internal/schedules/contact-purge`,
  daily 03:15) starts `contact.purge` (`contact.purge:<date>`): it deletes `contact_messages` older
  than 12 months, handled or not, and clears the stored `ip` of rows older than 7 days. It logs
  only the two counts. `mail.contact_message` mails the support address; past 200 messages in 24
  hours the row is still stored but no mail job is made. See `contact-messages.md`.
- Development: `cargo run -- task jobs schedule:daily`, `schedule:sweep` or
  `retry:<job pid>`; a worker process (`start --server-and-worker`) runs the jobs.

Production settings for `cloud_tasks`: `JOBS_DELIVERY=cloud_tasks`, `CLOUD_TASKS_PROJECT`,
`CLOUD_TASKS_LOCATION`, `CLOUD_TASKS_QUEUE`, `CLOUD_TASKS_SERVICE_ACCOUNT`,
`CLOUD_TASKS_AUDIENCE`, `API_URL`. The app refuses to start when one is missing.

## Route table (25 Dec 2026)
All routes are under `/internal`, need `Authorization: Bearer <Google ID token>` and answer 403
`internal_forbidden` otherwise; the Cloudflare origin check lets them through. Audience is
`CLOUD_TASKS_AUDIENCE` plus the suffix. Razorpay and other webhooks keep their own signature checks.

| Job | Route | Schedule | Audience suffix | Answer |
| :--- | :--- | :--- | :--- | :--- |
| Every queued job (mail, receipts, auto-pay, reminders, archives, ...) | `POST /internal/jobs/{pid}` | Cloud Tasks, on enqueue | `/jobs` | 204 done, 503 `job_retry` to retry |
| Daily run (billing services, auto-pay, clean-up, reminders, birthdays, activity due) | `POST /internal/schedules/daily` | once a day | `/schedules` | 204 |
| Contact purge (`contact.purge`) | `POST /internal/schedules/contact-purge` | once a day, 03:15 | `/schedules` | 204 |
| Monthly run (activity archives stand-by) | `POST /internal/schedules/monthly` | 1st of the month | `/schedules` | 204 |
| Sweep (resend lost jobs) | `POST /internal/schedules/sweep` | hourly | `/schedules` | 204 |
| Keep-alive: `select` on the database, reports its size | `GET /internal/keepalive` | as often as the database may sleep, for example every 10 minutes | `/schedules` | 200 `{ok, dbSizeMb}` |

- Every route is safe to call twice: jobs and timed runs use unique keys and claims, and the
  keep-alive only reads. An unknown schedule name or a malformed job pid with a good token is 404.
- `jobs.dev_bypass` (`INTERNAL_DEV_BYPASS=true`) skips the token for local work and tests. It is
  ignored when the environment is production, and `production.yaml` does not read it.
  `CLOUD_TASKS_CERTS_URL` points the key fetch at a local stand-in for tests; production ignores it.
- Several service accounts may be listed, for example one for Cloud Tasks and one for Cloud Scheduler.

## Not built yet

- The Cloud Tasks queue (max attempts at least 5) and the three Cloud Scheduler jobs (same
  service account, audience ending in `/schedules`) are created at deploy time.
- Failed rows are kept until staff retry them; there is no clean-up for them yet.

## Operations screen (built 2026-12-21)

Decided by the design agent under the user's 2026-12-21 go-ahead; the user reviews the look
later. Admin `/operations`, a rail item for Owners (Hugeicons ServerStack01), moved out of the
Planned list.

```
Operations
Background jobs and the timed runs that start them.
[! No daily run in the last 26 hours — Auto-pay and the clean-up start from the daily run…]
┌ Scheduled runs ─────────────────────────────────────────────────────┐
│ ┌ Daily run ─────────┐ ┌ Monthly run ───────┐ ┌ Sweep ─────────────┐ │
│ │ Runs once a day…   │ │ Runs once a month  │ │ Runs every hour…   │ │
│ │ 8 h ago (Finished) │ │ Not run yet        │ │ 20 min ago (Fin.)  │ │
│ │ 2 jobs started     │ │                    │ │ 0 jobs started     │ │
│ └────────────────────┘ └────────────────────┘ └────────────────────┘ │
└─────────────────────────────────────────────────────────────────────┘
Background jobs
[Failed 1] [Waiting 0] [Running 0] [Done 34]              [Kind: All kinds v]
| Job               | Status   | Tries | Started    | Finished   |
| Quotation mail    | ● Failed | 5     | 2 h ago    | 2 h ago    |
                                    Showing 1–1 of 1   [‹ Previous] [Next ›]
Row → side sheet: kind, status, tries, created/started/finished, reference (pid, Copy),
last error (cut to 300 characters), and Retry for a failed job (below).
```

- Backend: migration `m20261221_000006_schedule_runs` (`name` daily|monthly|sweep,
  `started_at`, `finished_at`, `outcome` ok|failed, `jobs_started`). `jobs::run_schedule` writes a
  row before the run and finishes it after, `failed` when the run returned an error. Rows are never
  named from outside, so the table has no `pid`. The daily clean-up deletes runs older than 90 days.
  `jobs_started` is how many jobs the run handed over (a repeated daily run hands the same jobs over
  again; finished ones do nothing); for the sweep, how many it sent again.
- `GET /api/v1/admin/jobs/summary`: `{counts: {failed, queued, running, done}, runs: [{name,
  startedAt, finishedAt?, outcome?, jobsStarted}], noDailyRun26h, kinds}`. `noDailyRun26h` is true
  when no daily run finished well in the last 26 hours, including when none ever ran.
- `GET /api/v1/admin/jobs?status=&kind=&page=`: 25 a page, newest first; `{items: [{pid, kind,
  status, attempts, createdAt, startedAt?, finishedAt?, lastError?}], total, page, pageSize}`.
  An unknown status or kind, or a page outside 1–10,000, is `invalid_request`. A job's `args` and
  `unique_key` never leave the server; `lastError` is cut to 300 characters.
- Both are Owner only (`manage_settings`); Support and Finance get not found.
- Kinds are shown translated; a kind the admin does not know shows as "Other job", never its code.
  Status tabs: Failed (default), Waiting, Running, Done, with counts. Mobile shows cards.
- No next-run time is guessed (the scheduler lives on the host); each run says how often it runs.
- Home: Owners see "Failed background jobs" in Needs attention when there are any, linking here.
- `last_error` holds a fixed code only (2026-12-21, after the security review): `abandoned`,
  `unknown_kind`, `superseded`, `mail_send_failed`, `mail_payload_invalid`, `job_args_invalid`,
  or `job_failed` for any other error. A failure's own text (it can quote an address, a mail body
  or a storage path) goes to the API log only. The sheet says each code in words; a value that is
  not a code (rows written before this) shows under a "Technical detail" label.
- A timed run whose `schedule_runs` row cannot be written is logged and still runs.
- With no daily run ever recorded, the screen shows a calm note ("No daily run recorded yet. Check
  that the scheduler is set up…") instead of the 26-hour warning.
- A page number past the end moves to the last page; one the API refuses, to the first.
- Index `jobs_status_newest_idx (status, created_at DESC, id DESC)` serves the list
  (migration `m20261221_000007_jobs_list_index`).
- Counts in these screens use each language's plural forms (Paraglide variants; Arabic has six).

## Retry on the Operations screen (approved and built 24 Dec 2026)

The terminal way stays too: `cargo run -- task jobs retry:<job pid>`.

```
Background jobs
[Failed 12] [Waiting 0] [Running 0] [Done 34]        [Kind: Quotation mail v]
                                                     ( Retry all 12 failed... )
| Job               | Status   | Tries | Started    | Finished   |
| Quotation mail    | ● Failed | 5     | 2 h ago    | 2 h ago    |

Row -> side sheet
+------------------------------------------------+
| Quotation mail                            [x]  |
| ● Failed        Tries 5                        |
| Created   24 Dec, 09:10                        |
| Finished  24 Dec, 09:31                        |
| Reference 3f2a...  [Copy]                      |
| Last error                                     |
| The mail could not be sent.                    |
| (i) Check the connection first. Email settings >|
|------------------------------------------------|
|                                    ( Retry )   |
+------------------------------------------------+
```

```
Retry 12 failed jobs?                              (dialog)
---------------------------------------------------------
Kind: Quotation mail. Each one runs again with five new
tries. Mail that is no longer wanted is not sent.
                                 ( Cancel )  ( Retry 12 )
```

- **Retry** sits in the sheet of a failed job, where its error is read. It needs no second question
  and no authenticator code: it only repeats work that was already asked for, a finished job does
  nothing, and money moves once per bill. The button waits, then the sheet shows "Waiting", and the
  list and counts load again.
- **Retry all** appears on the Failed tab when there is more than one, for the chosen kind or for all.
  It takes the 100 oldest at a time and asks first. It is for the common case, a mail server that was
  down for an hour.
- **It fails again:** the job comes back to Failed with its new error. **Someone else retried it:** 409
  `not_failed`, a message, and the list loads again. **Loading, empty and error** stay as they are.
  **Phone:** the sheet is full width with the button at its end.
- Owner only, as the screen is. Audit `job_retried` with the kind and the job's `pid`, or one row for
  each kind with how many when many go at once. A retry is not limited further.
- API: `POST /api/v1/admin/jobs/{pid}/retry`, `POST /api/v1/admin/jobs/retry` `{kind?}` answering
  how many. Parts: Button, Sheet, AlertDialog and toast, all in the admin already.

J1, "Retry all" as well as one at a time: yes, a hundred at a time (the user, 24 Dec 2026).
