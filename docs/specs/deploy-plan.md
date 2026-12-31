# Deploy plan

Planning only (25 Dec 2026). Nothing below has been run; no cloud resource was created or
changed while writing it. It follows `deploy-hardening.md` (limits and checklist), `jobs.md`
(Cloud Tasks and Scheduler) and `staff-auth.md` (admin proxy). Names such as `arknox.in`,
`app.arknox.in`, `admin.arknox.in` and `api.arknox.in` are the owner's decided hosts (`deploy-decisions.md`, A1). Where this file and `deploy-decisions.md` or `jobs-schedule.md` disagree, those two are the truth (reconciled 31 Dec 2026).

Owner decisions (final): API on a new Cloud Run service in GCP project
`arknox-prod` (number 568328165708), region `asia-south1` (Mumbai), scale to zero first; Supabase free
plan (Mumbai, plain Postgres); website, panel and admin static on Cloudflare; production runs
no queue worker. The existing service `youtube-embedder-arknox-git` (asia-southeast1), its secrets and its
Scheduler job `embedr-tick` are never touched; Arknox secrets all carry the `arknox-` prefix.

## 1. Architecture

```
Visitor ──> Cloudflare edge (DNS proxy, WAF, rate-limit rules, cache rules, Turnstile)
              ├─ arknox.in            Worker assets: Astro site (static, no API calls yet)
              ├─ app.arknox.in        Worker "arknox-panel": static React + /api/* forwarded
              └─ admin.arknox.in      Worker "arknox-admin": static React + /api/* forwarded
                                         (Cloudflare Access in front, optional)
              ├─ api.arknox.in        Worker "arknox-edge" (apps/edge): API host for webhooks
              │                       (Razorpay) and any direct client; adds the same headers
                     │  adds: x-origin-secret, x-client-ip (=cf-connecting-ip),
                     │        x-client-country (=cf-ipcountry); admin also x-admin-proxy-secret
                     ▼
Cloud Run service "arknox-api" (asia-south1, min 0, max 3, one Rust container, no worker)
   │  ├── DATABASE_URL ──> Supabase free Postgres, Mumbai (session-mode pooler, IPv4)
   │  ├── private files ─> Cloudflare R2 bucket (S3 API)
   │  └── mail ─────────> SMTP provider
   ▲
   ├── Cloud Tasks queue "arknox-jobs"  ─ POST /internal/jobs/{pid}        (Google OIDC)
   └── Cloud Scheduler: arknox-daily, arknox-monthly, arknox-sweep (POST /internal/schedules/{name}),
   │                    arknox-keepalive (GET /internal/keepalive)
Cloud Scheduler "arknox-db-backup" ──> Cloud Run Job "arknox-db-dump" ──> bucket "arknox-db-backups"
Cloud Run Job "arknox-migrate" (same image, `db migrate`) runs before each release.
Cloud Build builds the image ──> Artifact Registry "arknox" (asia-south1) ──> deploy
```

Why a Worker forwards `/api/*` instead of CORS: the panel and admin sessions are `__Host-`
cookies (`Secure`, no `Domain`, `SameSite=Lax`), so each host keeps its own cookie, and the
browser only ever talks to its own host. No CORS rule exists and none is added. Cloud Tasks
and Cloud Scheduler call the Cloud Run URL directly with a Google token, not through
Cloudflare.

Website: Workers static assets (the existing `apps/web/wrangler.jsonc`), not Pages; the same
mechanism as the panel and admin, one tool (`wrangler`) for all three.

## 2. Runbook

`Owner` = the owner in a browser or with their own login. `Us` = commands we run from the
terminal once the owner has approved that step. Every step names its check and its undo.
Placeholders: `PROJECT=arknox-prod`, `REGION=asia-south1`.

### Phase A, accounts and database

| # | Who | Step | Check after |
| :-- | :-- | :-- | :-- |
| A1 | Owner | Confirm host names (Q1) and that `arknox.in` is a zone in the Cloudflare account. | DNS tab lists the zone as Active. |
| A2 | Owner | Supabase: new organization (free), new project, region Mumbai (`ap-south-1`), strong DB password kept in the password manager. Turn off the Data API and Auth products we do not use. | Project shows Healthy; Settings > Database shows the region. |
| A3 | Owner | Supabase > Connect > Session pooler: copy the connection string into Secret Manager in step B4 (never into chat or the repo). The direct host is IPv6 only on free, and Cloud Run egress is IPv4, so the session pooler (port 5432) is the connection; it keeps prepared statements working. Transaction mode (6543) is not used. | `psql` from the owner's machine connects and `select version();` answers. |
| A4 | Owner | Supabase > Reports: note the pooler pool size and max client connections for this plan (Q4 - unverified). | Written in Section 4's sizing line. |

### Phase B, Google Cloud (all `Us`, owner approves each group first)

| # | Who | Step | Check after |
| :-- | :-- | :-- | :-- |
| B1 | Owner | Billing: create budget alerts on the project at 50, 90 and 100 percent of Rs 1,500 a month to an inbox the owner reads. | Budget appears in Billing > Budgets. |
| B2 | Us | Enable only the missing API: `gcloud services enable cloudtasks.googleapis.com --project $PROJECT`. | `gcloud services list --enabled` shows it. Undo: `services disable`. |
| B3 | Us | Service accounts: `arknox-api` (runtime), `arknox-scheduler` (the identity Google signs Scheduler and Cloud Tasks tokens as) and `arknox-backup` (dump job). Roles below. | `gcloud iam service-accounts list`. |
| B4 | Owner + Us | Secrets: `gcloud secrets create NAME --replication-policy=user-managed --locations=asia-south1` then the owner pastes each value through `gcloud secrets versions add NAME --data-file=-` (stdin, no file, no shell history) or the Secret Manager page. Names in Section 3. | `gcloud secrets list` shows every name; versions: 1 each. |
| B5 | Us | Artifact Registry: `gcloud artifacts repositories create arknox --repository-format=docker --location=$REGION` plus a cleanup policy keeping the last 5 versions. | `repositories describe` works. |
| B6 | Us | Build the first image in Cloud Build (Section 6). | Build succeeds; image digest listed; the Dockerfile's own proof step (three languages compile offline) passed. |
| B7 | Us | Cloud Run Job `arknox-migrate` from that image: command `/usr/app/arknox_api-cli`, args `db,migrate`, secrets `DATABASE_URL`, `QUEUE_URL`, all other env the config needs. Execute it once. | Job exit 0; in Supabase Table Editor the tables and `loco_sessions` exist. |
| B8 | Us | Create `arknox-api` (settings in Section 4) with `--no-traffic` first, unauthenticated invoker, `JOBS_DELIVERY=loco` and the Cloud Tasks variables empty. | Revision Ready; startup probe passes; the app starts (it refuses to start on a bad setting, and the log names it). |
| B9 | Us | Read the service URL (`gcloud run services describe arknox-api --format='value(status.url)'`). Update env `API_URL` and `CLOUD_TASKS_AUDIENCE` to that URL (same value, no trailing slash); move traffic to 100. | `curl -i $URL/_health` answers 200 (confirm Loco's built-in route name, Q9). A request without `x-origin-secret` answers 403 `origin_not_allowed`. |
| B10 | Us | Cloud Tasks: `gcloud tasks queues create arknox-jobs --location=$REGION --max-attempts=5 --min-backoff=10s --max-backoff=3600s --max-doublings=6 --max-dispatches-per-second=5 --max-concurrent-dispatches=5`. Grant `arknox-api` `roles/cloudtasks.enqueuer` on the queue and `roles/iam.serviceAccountUser` on `arknox-scheduler`. | `queues describe` shows 5 attempts. |
| B11 | Us | Scheduler (Mumbai), all with OIDC as `arknox-scheduler`, audience `<API_URL>/schedules`, attempt deadline 180s, retry 3 (definitions in `infra/scheduler`, applied by `apply.sh`): `arknox-daily` `30 2 * * *` Asia/Kolkata, `arknox-monthly` `0 3 1 * *`, `arknox-sweep` `15 * * * *` (POST `/internal/schedules/<name>`), `arknox-keepalive` `45 * * * *` (GET `/internal/keepalive`, `select 1` and the database size), and `arknox-db-backup` (Section 8): five jobs. `arknox-scheduler` needs no IAM role, because the service allows unauthenticated calls and the app checks the token. | `gcloud scheduler jobs run arknox-sweep` once; Admin > Operations shows the sweep as Finished (or `schedule_runs` row in the database). |
| B12 | Us | Switch to Cloud Tasks: set `JOBS_DELIVERY=cloud_tasks`, `CLOUD_TASKS_PROJECT`, `_LOCATION`, `_QUEUE`, `_SERVICE_ACCOUNT` (the `arknox-scheduler` address) and redeploy. | App starts (it refuses with any one missing). Send a test account mail from the panel: the task shows in the queue and the job ends `done` in Operations. |
| B13 | Us | Backups: bucket, dump job and its Scheduler entry (Section 8). | A dump file exists in the bucket; the restore drill (Section 8) passes once before launch. |

IAM, least privilege. `arknox-api`: `secretmanager.secretAccessor` per secret (not project
wide), `cloudtasks.enqueuer` on the queue. `arknox-scheduler`: no role of its own (the app checks its token and audience);
the Cloud Tasks and Scheduler service agents sign as it.
Dump job account `arknox-backup`: `storage.objectCreator` on the backup bucket, access to the
one DB-URL secret. The Cloud Build account: `run.admin` scoped to the three resources,
`artifactregistry.writer`, and `iam.serviceAccountUser` on `arknox-api`.

### Phase C, Cloudflare

| # | Who | Step | Check after |
| :-- | :-- | :-- | :-- |
| C1 | Owner | Create an API token limited to Workers Scripts edit, Workers Routes, DNS edit and Rate-limit rules for this one zone; store it in Cloud Build's Secret Manager (`CLOUDFLARE_API_TOKEN`). | `wrangler whoami` with it names the account. |
| C2 | Us | Build and deploy the three static apps with `wrangler deploy` (website first, then panel and admin Workers, Section 5). Panel and admin Workers get `ORIGIN_SECRET`, `API_ORIGIN` and, admin only, `ADMIN_PROXY_SECRET` through `wrangler secret put`. | Hosts load on `*.workers.dev` first. |
| C3 | Owner | Add custom domains to the Workers (Workers > Settings > Domains). DNS records are created by Cloudflare as proxied (orange). | Browser shows the site over HTTPS; `curl -I` shows `server: cloudflare`. |
| C4 | Us | Rate-limit and cache rules (Section 5). | Hit the sign-in route 20 times: the later calls answer 429 from Cloudflare, not the app. |
| C5 | Owner | Turnstile: create one widget for the three hosts; paste site and secret keys in Admin > Settings > Sign-in methods; leave the client switch off until tested, the staff switch off by default (Section 5). | Admin screen shows keys stored; sign-in unchanged while off. |
| C6 | Us | Run the checklist of `deploy-hardening.md` section 2 line by line and record each result in this file's Section 10 log. | Every box ticked or an open question. |

### Phase D, first launch

D1 Owner creates the first Owner staff account the way `staff-auth.md` describes (invite or
the one-time seed task, run as the Cloud Run Job image with `task` args) and enrols the
authenticator. D2 Us: end-to-end test in one browser tab: client sign up, mail arrives, sign
in, staff sign in with code, a quotation PDF, a failed job retried. D3 Owner decides when
Razorpay goes on (test keys never in production; separate staging, Q7).

## 3. Secrets (names only)

Secret Manager, project `arknox-prod`, replication in `asia-south1`, mounted as
env on the service. Values are never in the repo, the chat or Cloud Run's plain env list.

| Name | Used for |
| :-- | :-- |
| `DATABASE_URL` | Supabase session-pooler URL. |
| `QUEUE_URL` | Not needed with `JOBS_DELIVERY=cloud_tasks` (built, T2): leave it unset and the app starts with no queue. Required only with `JOBS_DELIVERY=loco`, same value as `DATABASE_URL`; the app refuses to start with `loco` and no `QUEUE_URL`. |
| `SESSION_SECRET` | Stored as `arknox-session-secret`. Signs the session cookie. 64+ random bytes. |
| `ADMIN_PROXY_SECRET` | 32+ characters; the admin Worker sends it; admin routes answer 404 without it. |
| `ORIGIN_SECRET` | Built (T1). 32+ characters; our Workers send it in `x-origin-secret`. The app refuses to start on Cloud Run (`K_SERVICE` set) without it, and with a shorter one anywhere in production. |
| `STAFF_SECRET_KEY_ID`, `STAFF_SECRET_KEY` | Encrypts staff TOTP secrets. Also `STAFF_SECRET_KEY_OLD_ID`, `STAFF_SECRET_KEY_OLD` only during rotation. Losing the key locks staff out of codes: keep an offline copy. |
| `MAILER_USER`, `MAILER_PASSWORD` | SMTP login. |
| `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` | Token limited to the one private bucket. |
| `CONTENT_DEPLOY_HOOK` | Secret URL that rebuilds the website. |
| `RAZORPAY_KEY_ID`, `RAZORPAY_KEY_SECRET`, `RAZORPAY_WEBHOOK_SECRET` | Test keys only until payments go live (`RAZORPAY_ENABLED=false` at launch). Live keys additionally need `RAZORPAY_ALLOW_LIVE=true`; test keys in production need `RAZORPAY_ALLOW_TEST_IN_PRODUCTION=true`, which must be removed when live keys go in (`launch-cleanup.md`). |
| `CLOUDFLARE_API_TOKEN` | Used by Cloud Build to deploy Workers. |

Plain env (not secret): `HOST`, `PANEL_URL`, `ADMIN_URL`, `API_URL`, `JOBS_DELIVERY`,
`CLOUD_TASKS_PROJECT`, `_LOCATION`, `_QUEUE`, `_SERVICE_ACCOUNT`, `_AUDIENCE`,
`CLIENT_IP_HEADER`, `CLIENT_COUNTRY_HEADER`, `MAILER_HOST`, `MAILER_PORT`, `R2_BUCKET`,
`R2_ENDPOINT`, `REQUEST_TIMEOUT_MS`, `LOG_LEVEL`, `DB_*`, `DB_AUTO_MIGRATE=false`,
`RAZORPAY_ENABLED=false`, `RAZORPAY_ALLOW_LIVE` (default false), `RAZORPAY_ALLOW_TEST_IN_PRODUCTION`.
In Secret Manager the names are `arknox-` plus the lower-case name with dashes, for example `arknox-session-secret`; the live list is in `deploy-state.md`.

Cloudflare: Worker secrets `ORIGIN_SECRET` (panel, admin), `ADMIN_PROXY_SECRET` (admin only);
the Turnstile keys live in the database through the admin screen, not in any secret store.
No `JWT_SECRET` exists: sessions use `SESSION_SECRET`.
Rotate: add a new Secret Manager version, redeploy, disable the old version after a day.

## 4. Cloud Run settings

```
gcloud run deploy arknox-api --project $PROJECT --region asia-south1 \
  --image asia-south1-docker.pkg.dev/$PROJECT/arknox/api:<git sha> \
  --service-account arknox-api@$PROJECT.iam.gserviceaccount.com \
  --cpu 1 --memory 1Gi --cpu-boost --concurrency 20 --timeout 60 \
  --min-instances 0 --max-instances 3 --port 5150 \
  --ingress all --allow-unauthenticated \
  --args=start,--server \
  --set-env-vars DB_MAX_CONNECTIONS=4,DB_MIN_CONNECTIONS=0,DB_AUTO_MIGRATE=false,... \
  --set-secrets DATABASE_URL=DATABASE_URL:latest,... --no-traffic
```

| Setting | Value | Reason |
| :-- | :-- | :-- |
| CPU / memory | 1 vCPU, 1 GiB; try 2 GiB if a PDF compile is killed (Q8) | Argon2 hashing (4 at once, default) plus Tectonic in the same container. |
| Concurrency | 20 | Mostly waiting on the database; hashing is capped inside by `password_hashing.concurrency`, a wait over 2 s is `429 server_busy`. |
| Max instances | 3 | `DB_MAX_CONNECTIONS` 4 x 3 = 12 connections, leaving room for the migrate and dump jobs and a `psql` session under the Supabase free pooler's pool (Q4). Raise both together only after raising the database plan. |
| Min instances | 0 | Scale to zero first. To remove cold starts (about 2 to 5 s on the first request after idle, and the first hourly sweep also wakes it): `gcloud run services update arknox-api --region asia-south1 --min-instances 1` (about Rs 700 to 1,100 a month more, Section 7). Undo with `--min-instances 0`. |
| Request timeout | 60 s | Above the app's 30 s `REQUEST_TIMEOUT_MS`. |
| Args | `start --server` | The Dockerfile default is now `start --server` (built, T2); a local worker runs with `start --server-and-worker`, see the Dockerfile comment. |
| Ingress | `all`, no IAM invoker check | Cloud Tasks, Scheduler and our Workers call the public URL. Protection is layered: Google token checked by the app on `/internal/*`, origin secret header on everything else (task T1). Without a load balancer Cloud Run cannot check a header itself. Needs "allow unauthenticated" permitted by org policy (Q5). |
| Origin secret | Workers add `x-origin-secret`; the API answers `403 origin_not_allowed` (a code, no text) to any request without the right one, except `/internal/*` and `/_ping`, `/_health`, `/_readiness` | Stops direct use of the `run.app` URL, which would skip Cloudflare's limits and could forge the client-address header. Compared in constant time. On the exempt routes the `CLIENT_IP_HEADER` and `CLIENT_COUNTRY_HEADER` headers are removed, so the address is believed only on requests that carried the secret. Razorpay webhooks are not exempt: route them through a Worker that adds the header (open point). |
| `CLIENT_IP_HEADER` | `x-client-ip`, set by our Worker from `cf-connecting-ip` | Never `X-Forwarded-For`. The Worker overwrites any client-sent copy. `CLIENT_IP_DIRECT` stays unset (the app refuses it on Cloud Run). `CLIENT_COUNTRY_HEADER=x-client-country` from `cf-ipcountry`. |
| Startup probe | HTTP `/_health`, period 5 s, failure 12 | Rust starts fast; migrations are not run at start. |
| Execution env | gen2 | Needed for `prlimit` and Tectonic. |
| Logs | JSON to Cloud Logging (free 50 GiB a month) | `LOG_LEVEL=info`. |

Each deploy: run `arknox-migrate` first, then deploy `--no-traffic --tag canary`, check
`https://canary---<url>/_health`, then `update-traffic --to-latest`.

## 5. Cloudflare

**DNS.** `arknox.in`, `app`, `admin` are created by attaching Workers custom domains; all
proxied. Email records (SPF, DKIM, DMARC) follow the SMTP provider and stay DNS-only. No
public record points at the Cloud Run URL.

**Workers.** `apps/web/wrangler.jsonc` stays as is. Add `apps/panel/wrangler.jsonc` and
`apps/admin/wrangler.jsonc`: assets from `./dist`, `not_found_handling:
"single-page-application"`, `run_worker_first: ["/api/*"]`, and a small `src/worker.ts` that
for `/api/*` removes any inbound `x-client-ip`, `x-client-country`, `x-origin-secret`,
`x-admin-proxy-secret`, then sets them from Cloudflare data and secrets and forwards to
`API_ORIGIN`. It passes `Set-Cookie`, never caches `/api/*` itself, and adds the security
headers of `deploy-hardening.md` (CSP, HSTS, nosniff, Referrer-Policy, Permissions-Policy) to
static responses. Free Workers allow 100,000 requests a day (an upgrade is $5 a month, about
Rs 425, if the panel and admin together pass it; unverified current limit, Q10).

**Rate-limit rules** (a tighter limit than the app's, per client address, action Block 10
minutes or Managed Challenge on sign-in). Paths are the API paths under `/api/v1`; fill the
exact strings from the router when writing the rules.

| Route | Start limit |
| :-- | :-- |
| Client sign-in | 10 per minute |
| Register | 5 per 10 minutes |
| Forgot password, resend verification | 5 per 10 minutes |
| Phone code | 5 per 10 minutes |
| Staff sign-in and code (admin host) | 10 per minute |
| Quotation public link | 30 per minute |
| Gateway orders | 10 per minute |

The free plan allows very few rules and short periods (unverified, Q10). If only one fits,
make it one rule on the union of the sign-in and register paths and let the app's own
`auth_rate_limit` and `read_rate_limit` carry the rest; the paid plan is the way to the full
table.

**Cache rules.** Public GET routes (`/content`, `/store`, platform status, public images):
Eligible for cache, respect origin `Cache-Control` and `ETag`. Everything else, and all of
admin: bypass cache. Admin API replies already send `no-store`.

**Turnstile.** One widget, hostnames the three hosts; keys entered in the admin Settings
screen. Client switch stays off until the form is tested on the real hosts; the staff switch
(own switch, owner only) is **off by default** and turned on only after the owner has signed in
once with the keys stored. If Cloudflare is down: Section 8.

**Access (optional, ask first).** Cloudflare Access on `admin.arknox.in`, free up to 50 users
(confirm when creating, per `staff-auth.md`).

## 6. CI/CD outline

The Rust image is built in Cloud Build, never on a laptop (an x86-64 Linux build; the
Tectonic download in the Dockerfile is x86-64 only).

1. `apps/api/cloudbuild.yaml` (new, task T3): step 1 `docker build` with BuildKit
   (`DOCKER_BUILDKIT=1`; the Dockerfile uses `RUN --network=none --mount=type=bind`), with
   `--build-arg BUILD_SHA=$COMMIT_SHA`, `--cache-from` the previous image; machine type
   `E2_HIGHCPU_8`, timeout 1800 s; step 2 push `api:$COMMIT_SHA`; step 3 run the migrate job
   (`gcloud run jobs update arknox-migrate --image ...` then `execute --wait`); step 4 deploy
   `--no-traffic --tag canary`; step 5 probe `/_health`; step 6 `update-traffic`. Fails and
   stops at the first bad step, leaving the old revision serving.
2. `apps/panel`, `apps/admin`, `apps/web`: `npm ci`, the messages check script, build,
   `wrangler deploy` (token from Secret Manager). Run on the Cloud Build trigger for their
   paths, or GitHub Actions if the owner prefers (Q11); no paid minutes used either way.
3. Trigger: start by hand with `gcloud builds submit --config apps/api/cloudbuild.yaml
   arknox-platform` (source uploads, build runs in Google). Then a trigger on `main` once the
   owner connects GitHub (Owner, browser: Cloud Build > Repositories, install the GitHub app
   for `mdakashhossain1/arknox`). Tag-only deploys (`release-*`) so a merge does not release
   by itself.
4. Gate before the deploy step: `cargo test` and the web and panel tests run in a separate
   earlier build; the image build is the compile proof for the PDF templates.
5. Image retention: Artifact Registry keeps the last 5 images, so rollback has real targets.

## 7. Monthly cost (INR at 85 per USD)

Cloud Run Mumbai is Tier 1 pricing (verified on cloud.google.com/run/pricing, 25 Dec 2026,
default prices, no committed-use discount). Request-based (the default we use): active CPU
$0.000024 per vCPU-second, active memory $0.0000025 per GiB-second, requests $0.40 per
million (first 2 million free), idle time of a minimum instance $0.0000025 per vCPU-second and
$0.0000025 per GiB-second. Instance-based: $0.000018 per vCPU-second and $0.000002 per
GiB-second. Free tier (billing-account wide, shared with the existing service): 180,000
vCPU-seconds, 360,000 GiB-seconds, 2 million requests a month, applied as a Tier 1 discount.

| Item | Scale to zero | Min instance 1 | Note |
| :-- | :-- | :-- | :-- |
| Cloud Run API | Rs 0 to 250 | Rs 700 to 1,300 | Min 1, 1 vCPU, 1 GiB idle: 2,592,000 s x $0.000005 = $12.96 (Rs 1,100) before the free-tier credit of about $5 (Rs 425) plus active time. Instance-based at min 1 would be about $52 (Rs 4,400) and is not chosen. |
| Cloud Run jobs (migrate, dump) | Rs 0 | Rs 0 | Seconds a month, inside free tier. |
| Cloud Tasks | Rs 0 | Rs 0 | First 1 million operations free (unverified, Q10). |
| Cloud Scheduler | about Rs 17 | about Rs 17 | 3 free jobs per billing account; the existing `embedr-tick` uses one, we add 5 (daily, monthly, sweep, keepalive, backup): 3 paid at $0.10 (unverified). |
| Secret Manager | about Rs 70 | about Rs 70 | About 20 secret versions, 6 free, then $0.06 each (unverified). |
| Artifact Registry | Rs 0 to 25 | Rs 0 to 25 | About 1 GB per image x 5, 0.5 GB free, then $0.10 per GB (unverified). |
| Cloud Storage backups | Rs 5 to 15 | Rs 5 to 15 | 30 daily dumps, small, Mumbai standard. |
| Cloud Build | Rs 0 to 300 | Rs 0 to 300 | A Rust image build is 15 to 25 minutes on `E2_HIGHCPU_8`; free minutes and price unverified (Q10). Fewer, tagged releases cost less. |
| Cloud Logging, monitoring | Rs 0 | Rs 0 | Under free allowances. |
| Supabase free | Rs 0 | Rs 0 | Free plan limits in Section 9. |
| Cloudflare Workers, DNS, Turnstile, R2 (10 GB free) | Rs 0 | Rs 0 | Workers paid plan Rs 425 only if limits are passed. |
| Mail provider | not chosen | not chosen | Outside this plan. |
| **Total** | **about Rs 100 to 700** | **about Rs 800 to 1,750** | Domain renewal not included. |

Cold start: the first request after idle waits 2 to 5 s (estimate, to measure at B9). Staff
and clients notice it on the first sign-in of the day. The hourly sweep and keep-alive keep
waking the instance (about 720 wake-ups a month, a few seconds each, well inside the free
tier), so the instance is rarely cold during working hours only if traffic is regular.

## 8. Backups, rollback and failure plans

**Why we must back up.** Supabase free has no automatic backups and no point-in-time
recovery. Our own dump is the only copy.

**Daily dump.** A Cloud Run Job `arknox-db-dump` from a small image (new, task T4: Postgres
client of the same major version as the Supabase server, plus the Google CLI) runs
`pg_dump --format=custom --no-owner "$DATABASE_URL"` over the session pooler, gzip is built
in, writes `gs://arknox-db-backups/daily/YYYY-MM-DD.dump`, prints the file size and the
database size. Cloud Scheduler `arknox-db-backup` triggers it at 03:30 Asia/Kolkata through
the Cloud Run Jobs API, as `arknox-backup`. The image is built from `infra/backup/Dockerfile`.

**Bucket.** Created in `asia-south1`, uniform access, no public access, object versioning
off, lifecycle: delete `daily/` after 35 days; copy the first of each month to `monthly/`
(kept 12 months). A second copy to a bucket in another account or region is Q12. Access
logs and the dump job's failure (non-zero exit) raise a Cloud Monitoring alert by email;
a log-based alert also fires on the dump script's `WARNING: database size` line, which prints from 400 MB (`DB_SIZE_WARN_MB`); `scripts/db/size-monitor.sql` shows a notice from 300 MB.

**Keep-alive.** Supabase pauses a free project after 7 days of low activity. A separate Scheduler job `arknox-keepalive` (hourly at :45, `GET /internal/keepalive`, OIDC) runs `select 1` and reads the database size; it writes nothing. The hourly sweep (:15) and the daily dump also touch the database.

**Restore drill** (before launch, then every quarter; Us, owner watches):
1. Download the newest dump. 2. Create a scratch local Postgres (Docker) or a throwaway
Supabase project. 3. `pg_restore --no-owner --clean --if-exists -d <scratch> file.dump`.
4. Run the API's `db migrate` against it (expect nothing to apply) and start the API against
it with `JOBS_DELIVERY=loco`. 5. Check: row counts of `users`, `staff`, `jobs`, `audit_logs`
match the production figures taken at the dump time; sign in with a test account. 6. Record
the date and the time it took in Section 10. A backup never restored counts as no backup.

**Real restore:** stop traffic (deploy a maintenance page on the Workers), restore into a new Supabase project, change the `DATABASE_URL`
secret to the new URL, redeploy, switch traffic back. Expect up to 24 hours of lost writes;
payments from the gateway are reconciled from the gateway's own records.

**Rollback.**
- API: `gcloud run services update-traffic arknox-api --region asia-south1
  --to-revisions=<previous revision>=100` (seconds). Revisions stay listed.
- Migrations are written expand-then-contract, so the previous revision still runs on the new
  schema; a destructive migration is a separate release after the code that no longer needs it.
  If a migration itself is wrong, restore from the dump taken just before it (the migrate step
  starts with a manual on-demand dump).
- Workers: `wrangler rollback` (or deploy the previous commit); the website: previous deployment
  in the Cloudflare dashboard.
- Scheduler and Cloud Tasks: `gcloud scheduler jobs pause <name>`; set `JOBS_DELIVERY=loco`
  only with a worker running, so in production pause instead and retry failed jobs in Operations.
- Secrets: the previous Secret Manager version is re-enabled, then redeploy.

**If Supabase pauses** (or is down): the API answers 5xx. Owner: open the project and press
Restore (free projects can be restored within a window after pausing; check the limit, Q4).
Check `/_health`, then Admin > Operations for failed jobs and use Retry all. If the project
cannot be restored, follow Real restore into a new project.

**If Cloudflare is down:** nothing public works (the edge is the only door). Do not expose the
`run.app` URL. If the outage is long: the owner sets the DNS records of a Workers-free static
status page (kept ready at a second host, Q12). For staff stuck behind a failing Turnstile,
use the SQL in `deploy-hardening.md` (`bot_check_staff_required = false`) through the Supabase
SQL editor. Jobs keep running: Tasks and Scheduler call Cloud Run directly.

**If the disk limit nears.** Supabase free: 500 MB billing quota, and the 2 GB disk goes
read-only at 95 percent. Notice from 300 MB, warning from 400 MB (above). Cheap relief first: the 90-day jobs
clean-up and activity-log archives already delete old rows; check `loco_sessions` and
`audit_logs` growth.

**Move to Cloud SQL.** Trigger: the database reaches 300 to 400 MB, or the owner needs
backups and recovery managed, no pause, or more connections. Roughly Rs 1,200 to 2,500 a month
for the smallest Mumbai instance (unverified). How: create the instance in `asia-south1`,
take a dump, a maintenance window (about 30 minutes), `pg_restore`, set the `DATABASE_URL`
secret to the Cloud SQL URL (private IP needs a VPC connector; the Cloud SQL socket needs
`--add-cloudsql-instances`), redeploy, verify, keep Supabase read-only for 7 days as the way
back, and move the dump job to the new URL.

## 9. Supabase free plan, designed around

| Limit (Supabase docs, per the owner) | Our answer |
| :-- | :-- |
| 500 MB billing quota; 2 GB disk read-only at 95 percent | Notice at 300 MB, warning at 400 MB; Cloud SQL trigger above. |
| Pause after 7 days of low activity | Hourly keep-alive job (and the sweep and dump) touch the database. |
| No automatic backups | Daily dump, retention, restore drill. |
| Connection limits (direct is IPv6 only; pooler pool size small, Q4) | Session-mode pooler, `DB_MAX_CONNECTIONS` 4, max-instances 3. |
| Shared compute | Expect slower heavy queries; PDF and report routes are paged already. |

## 10. Risks, tasks and questions

**Code and config tasks this plan needs (not done):**
- [x] T1 Built: origin-secret middleware (`ORIGIN_SECRET`, header `x-origin-secret`, 403
  `origin_not_allowed`, `/internal/*` and the health routes exempt). The Worker that sets the
  header is built too (code ready, not deployed): `arknox-platform/apps/edge`, 20 unit tests,
  runbook in its README. Owner still runs `wrangler secret put ORIGIN_SECRET` and deploys.
- [x] T2 Built: Dockerfile `CMD` is `start --server`; `production.yaml` has `workers` and `queue`
  only when `QUEUE_URL` is set, so `JOBS_DELIVERY=cloud_tasks` starts with no queue.
- [ ] T3 `apps/api/cloudbuild.yaml`, the migrate job, panel and admin `wrangler.jsonc` and
  `worker.ts`.
- [~] T4 Backup: `scripts/db/dump-to-gcs.sh`, `restore-drill.sh`, `size-monitor.sql` and
  `infra/backup/lifecycle.json` are written and the drill is tested locally
  (`db-operations.md`). Still to do: the small image for the Cloud Run Job `arknox-db-dump`.
- [x] T6 Scheduler and queue definitions (`infra/scheduler`, `jobs-schedule.md`, `apply.sh`
  prints the commands): code ready, nothing created. Needs the `keepalive` route from the
  backend agent before `arknox-keepalive` is applied.
- [ ] T5 Confirm Loco's `/_health` and `/_ping`, or add a plain health route that does not touch
  the database (so a paused Supabase does not mark the service unhealthy).

**Left for the owner (nothing below is created yet):** edit the host and `ORIGIN_URL` in
`apps/edge/wrangler.jsonc`; `wrangler secret put ORIGIN_SECRET`; `wrangler deploy`; create the
backup bucket and apply `lifecycle.json`; create the service accounts `arknox-scheduler` and
`arknox-backup`; run `apply.sh --apply`; run the restore drill and record its date here.
**Risks.**
1. Single points: one free database with no automatic backups; our daily dump is everything.
2. Cold starts of 2 to 5 s on the scale-to-zero setting; sign-in feels slow first thing.
3. The PDF compiler shares the API container; a burst of PDFs can starve sign-in (hardening
   suggests a worker container later; a second Cloud Run service for PDFs is the fix).
4. Free Cloudflare plan limits may not hold the full rate-limit table or 100,000 Worker
   requests a day.
5. A loss of `STAFF_SECRET_KEY` or `SESSION_SECRET` has real effects (staff codes, all sessions).
6. Cloud Run is open to the internet by design; the layers are the origin secret and Google
   token checks, so T1 (built) is mandatory.
7. Migrations on a live free database cannot be undone except from the dump.

**Questions for the owner.**
- Q1 Final host names: website `arknox.in`, panel `app.arknox.in`, admin `admin.arknox.in`?
- Q2 May we change `production.yaml` so no `QUEUE_URL` is needed (T2)?
- Q3 Is the Cloud Run budget alert amount of Rs 1,500 right, and who gets the emails?
- Q4 Supabase pooler pool size and the project-restore window after a pause: owner to read
  them from the dashboard; sizing in Section 4 depends on it.
- Q5 Is "allow unauthenticated" allowed on this Google organisation, and may the existing
  project (shared with the other service) hold this one?
- Q6 Daily run time: 02:30 India time, or a time that suits clients in other countries?
- Q7 A staging copy (second Supabase free project and a second Cloud Run service) for test
  payment keys: yes or later?
- Q8 Accept 1 GiB memory to begin, raising to 2 GiB if a PDF fails?
- Q9 Confirm Loco's health route and that `JWT_SECRET` is unused (we will check).
- Q10 Current free limits and prices marked unverified (Cloud Tasks, Scheduler, Secret Manager,
  Artifact Registry, Cloud Build, Cloudflare free rate-limit rules and Workers): we check the
  official pages before the first paid step.
- Q11 Deploy the static apps from Cloud Build or from GitHub Actions?
- Q12 A second backup copy outside Google (another account or a Cloudflare R2 bucket), and a
  static status page on another host?

**Deploy log** (filled during the runbook): date, step, result, who.

## 11. Deploy from GitHub Actions (prepared, not enabled)

Workflow `.github/workflows/deploy-api.yaml`: manual `workflow_dispatch` only, never on push. It builds the API image with buildx and the GitHub Actions cache, pushes `arknox/api:<sha8>` to Artifact Registry, runs `arknox-migrate`, deploys `arknox-api` with no traffic and a `canary` tag, checks `/_health` on the canary and then moves traffic. A failed step leaves the previous revision serving. Settings and secrets of the service carry over from the live revision. No key is stored in GitHub: it signs in through Workload Identity Federation.

One-time setup (owner approves, then run once; nothing here has been run). The existing pool `github-pool` belongs to the youtube-embedder service and is not touched.

```
PROJECT=arknox-prod; NUM=568328165708; REGION=asia-south1; REPO=mdakashhossain1/arknox
SA=arknox-deployer@$PROJECT.iam.gserviceaccount.com

gcloud iam service-accounts create arknox-deployer --project $PROJECT --display-name arknox-deployer
gcloud iam workload-identity-pools create arknox-github --project $PROJECT --location global --display-name "Arknox GitHub"
gcloud iam workload-identity-pools providers create-oidc github --project $PROJECT --location global \
  --workload-identity-pool arknox-github --issuer-uri https://token.actions.githubusercontent.com \
  --attribute-mapping "google.subject=assertion.sub,attribute.repository=assertion.repository,attribute.ref=assertion.ref" \
  --attribute-condition "assertion.repository=='$REPO' && assertion.ref in ['refs/heads/integration','refs/heads/main']"
gcloud iam service-accounts add-iam-policy-binding $SA --project $PROJECT --role roles/iam.workloadIdentityUser \
  --member "principalSet://iam.googleapis.com/projects/$NUM/locations/global/workloadIdentityPools/arknox-github/attribute.repository/$REPO"

gcloud artifacts repositories add-iam-policy-binding arknox --project $PROJECT --location $REGION --member serviceAccount:$SA --role roles/artifactregistry.writer
gcloud run services add-iam-policy-binding arknox-api --project $PROJECT --region $REGION --member serviceAccount:$SA --role roles/run.developer
gcloud run jobs add-iam-policy-binding arknox-migrate --project $PROJECT --region $REGION --member serviceAccount:$SA --role roles/run.developer
gcloud iam service-accounts add-iam-policy-binding arknox-api@$PROJECT.iam.gserviceaccount.com --project $PROJECT --member serviceAccount:$SA --role roles/iam.serviceAccountUser
```

Undo: delete the provider, the pool and the service account (`gcloud iam workload-identity-pools providers delete github ...`, `... pools delete arknox-github ...`, `gcloud iam service-accounts delete $SA`). Then run the workflow once from the Actions tab and compare with Cloud Build.

Cloud Build against Actions: a cold Rust build took about 40 minutes on the default Cloud Build machine (the larger machine type is not allowed in this project); a GitHub-hosted runner is a similar speed. The Dockerfile copies the whole source before `cargo build`, so the Actions cache only helps when the source did not change; a dependency-first layer (cargo-chef) would cut warm builds to roughly 10 to 15 minutes in either system. Cost: Cloud Build gives 2,500 free build minutes a month on the default machine, so about Rs 0 for a handful of releases; Actions are free for a public repository and 2,000 free minutes a month for a private one (unverified, check the current pricing page). Both are Rs 0 at this volume; Cloud Build keeps the build inside Google next to Artifact Registry and needs no federation setup, Actions keeps the release next to the code and review.
