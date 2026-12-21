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
- Internal endpoints accept only a Google-signed token for our service account and audience.
  Anything else is answered 404.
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
  `cloud_tasks`. With `loco` the internal endpoints always answer 404.
- Each delivery runs through `jobs::run`: it takes the row (`queued`, or `running` and
  silent for 15 minutes), runs the handler, and marks it `done`, `queued` again with the
  error, or `failed` after 5 attempts. A finished job does nothing when called again.
- Cloud Tasks: one task per delivery, named `<job pid>-<send number>`, calling
  `POST /internal/jobs/<pid>` with a Google OIDC token. `204` ends it, `503` asks for a retry.
- Timed runs: `POST /internal/schedules/{daily|monthly|sweep}`. Daily starts auto-pay and
  the clean-up; monthly starts nothing until invoices are built; the sweep resends queued
  jobs not sent for an hour and running jobs silent for 15 minutes.
- Tokens are checked against Google's published keys: RS256 signature, issuer Google,
  our service account with a verified email, the time window, and the endpoint's own
  audience: `CLOUD_TASKS_AUDIENCE` + `/jobs` for tasks, + `/schedules` for Cloud Scheduler.
  A token for one cannot open the other.
- Only the delivery that holds a job's claim can finish it. A delivery that died without an
  answer still uses an attempt, so a job that keeps crashing ends `failed` (`abandoned`).
- Retention (chosen 2026-12-19, as no rule was set): the daily clean-up job
  (`jobs.cleanup`) deletes `done` jobs that finished more than 90 days ago, oldest first,
  at most 10,000 a day. Queued, running and failed jobs are never deleted; failed ones stay
  for staff. A `unique_key` stops a repeat only while its row exists, so keys must not come
  round again after 90 days; date them, as the daily run does.
- Mail is a job too. Account mail (`mail.account_verify`, `mail.account_reset`) names the
  user and staff mail (`mail.staff_link`, `mail.staff_code_locked`) names the staff member,
  by `pid` only. The handler reads the address, and the current token or lock end, when it
  writes the mail, and sends nothing when the mail is no longer wanted (address already
  checked, reset link expired, invite accepted, lock over). The job row is written in the
  same transaction as the new token. `JobWorker` is the only Loco worker; nothing else is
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
- Development: `cargo loco task jobs schedule:daily`, `schedule:sweep` or
  `retry:<job pid>`; a worker process (`start --server-and-worker`) runs the jobs.

Production settings for `cloud_tasks`: `JOBS_DELIVERY=cloud_tasks`, `CLOUD_TASKS_PROJECT`,
`CLOUD_TASKS_LOCATION`, `CLOUD_TASKS_QUEUE`, `CLOUD_TASKS_SERVICE_ACCOUNT`,
`CLOUD_TASKS_AUDIENCE`, `API_URL`. The app refuses to start when one is missing.

## Not built yet

- Staff screen to see and retry failed jobs (needs the admin Operations wireframe). Until
  then: `cargo loco task jobs retry:<job pid>`.
- The Cloud Tasks queue (max attempts at least 5) and the three Cloud Scheduler jobs (same
  service account, audience ending in `/schedules`) are created at deploy time.
- Failed rows are kept until staff retry them; there is no clean-up for them yet.
