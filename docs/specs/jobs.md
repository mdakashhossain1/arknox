# Background jobs

Approved by the user, 2026-12-13. Not built yet.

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
