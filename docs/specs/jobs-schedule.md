# Scheduler and queue definitions

Code ready 25 Dec 2026; nothing created in Google Cloud. Files live in
`arknox-platform/infra/scheduler/`. Context: `jobs.md` (design), `deploy-plan.md` (hosting).

## Files

| File | What |
| :-- | :-- |
| `queue-arknox-jobs.json` | Cloud Tasks queue: 5 attempts, backoff 10 s to 1 h, 5 per second, 5 at once |
| `arknox-daily.json` | `POST /internal/schedules/daily`, 02:30 Asia/Kolkata (Q6 still open) |
| `arknox-contact-purge.json` | `POST /internal/schedules/contact-purge`, 03:15 Asia/Kolkata; deletes contact messages older than 12 months and clears stored addresses older than 7 days (create it when the API with this route is deployed) |
| `arknox-monthly.json` | `POST /internal/schedules/monthly`, 1st of the month 03:00 |
| `arknox-sweep.json` | `POST /internal/schedules/sweep`, every hour at :15 |
| `arknox-keepalive.json` | `GET /internal/keepalive`, every hour at :45 |
| `arknox-db-backup.json` | Starts Cloud Run Job `arknox-db-dump` (Run API, OAuth, service account `arknox-backup`), 03:30 |
| `apply.sh` | Prints the `gcloud` commands; `--apply` runs them |

Every `/internal` job sends a Google OIDC token for service account
`arknox-scheduler@<project>.iam.gserviceaccount.com` with audience
`CLOUD_TASKS_AUDIENCE` + `/schedules` (the API checks audience and account; see `jobs.md`).
Retries: 3 tries with backoff 30 s to 10 min, 180 s attempt deadline. The handlers are
idempotent (unique keys per date), so a retry never pays twice.

`keepalive` is `GET /internal/keepalive` (built): it runs `select 1`-style size query only, writes nothing and answers 200 with `{ok, dbSizeMb}`. It uses the same OIDC audience as the timed runs (`API_URL` + `/schedules`). Apply it only after checking it with a real Google token (`deploy-state.md`).

## Setup order (owner, later)

1. Create the service accounts `arknox-scheduler` and `arknox-backup` (the one name for Scheduler and Cloud Tasks tokens; `arknox-jobs` is only the queue name); give `arknox-backup` the
   role `roles/run.invoker` on the job `arknox-db-dump` only. `arknox-scheduler` needs no IAM
   role: the Cloud Run service must allow unauthenticated calls (deploy-plan Q5) because the
   API checks the token itself against its custom audience. With Cloud Run IAM left on, the
   platform would refuse the token before the app sees it.
2. Set the service env: `CLOUD_TASKS_SERVICE_ACCOUNT`, `CLOUD_TASKS_AUDIENCE` (the Cloud Run URL),
   `CLOUD_TASKS_QUEUE=arknox-jobs`, `CLOUD_TASKS_PROJECT`, `CLOUD_TASKS_LOCATION`.
3. Look at the plan: `API_URL=https://<run url> arknox-platform/infra/scheduler/apply.sh`
4. Create: `API_URL=https://<run url> arknox-platform/infra/scheduler/apply.sh --apply`
   (needs `gcloud` login, `jq`, and the Cloud Scheduler and Cloud Tasks APIs enabled).
5. Test once: `gcloud scheduler jobs run arknox-sweep --location asia-south1`, then look at
   Admin > Operations.

The print mode always shows `create`; `--apply` checks whether each job exists and uses
`update` instead.

## Rollback

`gcloud scheduler jobs pause <name> --location asia-south1` stops a job at once;
`gcloud scheduler jobs delete <name> --location asia-south1` removes it;
`gcloud tasks queues pause arknox-jobs --location asia-south1` holds delivery without losing
tasks. The existing service's job `embedr-tick` is never touched by these files.

Free limits and prices of Cloud Scheduler and Cloud Tasks are unverified (deploy-plan Q10).
