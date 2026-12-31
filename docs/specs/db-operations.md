# Database operations (Supabase free plan)

Code ready 25 Dec 2026; none of it has run against Supabase or Google Cloud. Plan context:
`deploy-plan.md` sections 8 and 9. Scripts are in `arknox-platform/scripts/db/`.

## Schedule

| What | When | Who |
| :-- | :-- | :-- |
| Keep-alive: `select 1` | every hour at :45 | Cloud Scheduler `arknox-keepalive` |
| Dump to the bucket | daily 03:30 Asia/Kolkata | Cloud Scheduler `arknox-db-backup` starting Cloud Run Job `arknox-db-dump` |
| Size check | with every dump, and by hand | `dump-to-gcs.sh`, `size-monitor.sql` |
| Restore drill | before launch, then every quarter | owner and engineer |

## Keep-alive

Supabase pauses a free project after 7 days of low activity. Cloud Scheduler calls
`GET /internal/keepalive` (OIDC, definition in `infra/scheduler/arknox-keepalive.json`,
see `jobs-schedule.md`). The route reads the database size and nothing else, so it stays cheap and adds
no rows. The route name is the contract with the backend agent: if it is renamed, change the
`path` in that JSON file. The hourly `sweep` and the daily dump also touch the database, so
three things keep it awake.

## Dump

```
DATABASE_URL='<session pooler url>' scripts/db/dump-to-gcs.sh arknox-db-backups
```

- `pg_dump --format=custom --compress=gzip:6 --no-owner --no-privileges` (custom format
  is compressed with gzip already; a second gzip would only waste time). Use the session-mode
  pooler URL: the direct host is IPv6 only. The client must be the same major version as the
  Supabase server (check Dashboard > Database), or newer.
- Uploads to `gs://<bucket>/daily/YYYY-MM-DD.dump` with `gcloud storage cp`; on the 1st of the
  month it also copies to `monthly/`. It prints the database size and a WARNING line from
  400 MB (`DB_SIZE_WARN_MB` changes it).
- Retention is a bucket rule, not script logic: `infra/backup/lifecycle.json` deletes `daily/`
  after 35 days and `monthly/` after 366. Apply once:
  `gcloud storage buckets update gs://arknox-db-backups --lifecycle-file=arknox-platform/infra/backup/lifecycle.json`
- Local test without upload: `scripts/db/dump-to-gcs.sh x --no-upload <dir>`.
- A log-based alert on the line `WARNING: database size` (and on a failed job) sends the email.

The container image for the Cloud Run Job (Postgres 17 client plus `gcloud`) is `infra/backup/Dockerfile`, built with `infra/backup/cloudbuild.yaml` into `arknox/db-dump`.

## Size monitor

`psql "$DATABASE_URL" -f scripts/db/size-monitor.sql` shows size, status (ok, NOTICE at
300 MB, WARNING at 400 MB; Supabase free bills over 500 MB and the disk goes read-only at 95
percent of 2 GB) and the 15 largest tables. First relief: the 90-day job clean-up, activity-log
archives, then `loco_sessions` and `audit_logs`. At the warning, plan the move to Cloud SQL
(`deploy-plan.md` section 8).

## Restore steps (plain)

Drill, safe, on your own computer (needs PostgreSQL tools and, for a bucket, `gcloud`):

1. Start a local PostgreSQL that may create databases.
2. `DRILL_ADMIN_URL=postgres://<user>:<password>@localhost:5432/postgres scripts/db/restore-drill.sh gs://arknox-db-backups`
   or give a downloaded file instead of the bucket.
3. It creates a scratch database, restores, prints the row count of every table, checks that
   no index or constraint is invalid and that no row points at a missing parent, then drops the
   scratch database. It refuses any host other than localhost.
4. Compare the `users`, `staff`, `jobs` and `audit_logs` counts with the production figures
   from the day of the dump, then write the date and the time it took in `deploy-plan.md`.
5. Optional: run the API's `db migrate` against the scratch copy before dropping it (expect
   nothing to apply).

A real restore (production lost): follow `deploy-plan.md` section 8 "Real restore":
create a new Supabase project, `pg_restore --no-owner --dbname <new session pooler url> <file>`,
change the `DATABASE_URL` secret, redeploy, check `/_health`, then Admin > Operations.
Expect up to 24 hours of lost writes.

Checked locally on 25 Dec 2026 against the portable PostgreSQL 18 with a scratch database
(dump, restore and checks pass; a drill on a tiny database takes about a minute on Windows
because every check starts a new `psql`).
