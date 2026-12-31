# Google Cloud layout

Status: arknox-prod created and running the youtube-embedder service (25 Dec 2026). The custom domain is not switched yet.

## What is where

| Level | Name | Notes |
| :--- | :--- | :--- |
| Organization folder | Arknox (folder 538253424034) | Holds the production project. |
| Project | `arknox-prod` (number 568328165708) | Billing linked. Budget alert 500 INR per month (50, 90, 100 percent) on this project. |
| Old project | `youtube-embedder-495514` | Still serves the live domain. Not modified by this move. |

APIs enabled in arknox-prod: run, cloudbuild, artifactregistry, secretmanager, cloudscheduler, cloudtasks, storage, iamcredentials, billingbudgets.

### Cloud Run service `youtube-embedder-arknox-git` (asia-southeast1)

- URL: `https://youtube-embedder-arknox-git-568328165708.asia-southeast1.run.app`
- 1 CPU, 512Mi, max 3 instances, min 0, concurrency 80, port 8080, startup CPU boost, 300 s timeout, unauthenticated (same as the old service).
- Image: `asia-southeast1-docker.pkg.dev/arknox-prod/youtube-embedder/app:<tag>` (Artifact Registry repo `youtube-embedder`).
- Source: private GitHub repo `mdakashhossain1/youtube-embedder-arknox`. It is built with Cloud Build from a Dockerfile; the `NEXT_PUBLIC_APP_URL`, `NEXT_PUBLIC_APP_NAME` and `NEXT_PUBLIC_RAZORPAY_KEY_ID` values are build args because Next.js bakes them in.
- There is no Cloud Build trigger or GitHub deploy workflow in arknox-prod yet. The repo's own workflow still deploys to the old project.

### Service accounts

| Account | Purpose | Roles |
| :--- | :--- | :--- |
| `youtube-embedder-run@arknox-prod.iam.gserviceaccount.com` | Runtime identity of the service | `secretmanager.secretAccessor` on each of its secrets only |
| `568328165708-compute@developer.gserviceaccount.com` | Cloud Build identity (project default) | `cloudbuild.builds.builder` at project level |

### Secrets (names only, one per sensitive variable, environment variable = secret name in upper snake case unless noted)

database-url, database-url-unpooled, nextauth-secret, google-client-secret, google-sheets-client-secret, razorpay-key-id, razorpay-key-secret, razorpay-webhook-secret, smtp-user, smtp-password, embed-token-secret, youtube-api-key, redis-url, grok-api-key, blog-cron-secret, pagespeed-refresh-token, pagespeed-api-key, neon-auth-base-url, neon-auth-jwks-url, neon-data-api-url, github-token, r2-account-id (R2_ACCOUNT_ID), r2-media-access-key-id (R2_ACCESS_KEY_ID), r2-media-secret-access-key (R2_SECRET_ACCESS_KEY), credentials-encryption-key (CREDENTIALS_ENCRYPTION_KEY), cron-secret (CRON_SECRET).

Plain environment variables (not secret) are set on the service directly: NEXTAUTH_URL, NEXT_PUBLIC_*, GOOGLE_CLIENT_ID, GOOGLE_SHEETS_CLIENT_ID, SMTP_HOST, SMTP_PORT, EMAIL_FROM, STORAGE_DRIVER, R2_MEDIA_BUCKET, NEON_BRANCH, AUTO_BLOG_ENABLED, INACTIVE_ACCOUNT_*, EMBEDR_*.

## Deploy an update

1. Build: from a clean checkout of the repo run
   `gcloud builds submit . --project arknox-prod --region asia-southeast1 --config <cloudbuild.yaml> --substitutions _IMAGE=asia-southeast1-docker.pkg.dev/arknox-prod/youtube-embedder/app:<git-sha>,_APP_URL=...,_APP_NAME=...,_RZP=...`
   where the config is one `docker build` step passing the three `NEXT_PUBLIC_*` build args and pushing `$_IMAGE`.
2. Deploy: `gcloud run deploy youtube-embedder-arknox-git --project arknox-prod --region asia-southeast1 --image <that image>`. Settings and secrets carry over from the previous revision.
3. Check `/api/health` returns `{"ok":true,"database":"ok",...}`.

Change a secret: `gcloud secrets versions add <name> --project arknox-prod --data-file=-` (pipe the value in), then deploy a new revision, because the service reads `latest` at start.

## Roll back

`gcloud run services update-traffic youtube-embedder-arknox-git --project arknox-prod --region asia-southeast1 --to-revisions <previous-revision>=100`

List revisions with `gcloud run revisions list --service youtube-embedder-arknox-git --project arknox-prod --region asia-southeast1`. Until the domain is switched, the old project's service is the live fallback and needs no action.

## Domain switch (needs the owner's approval; DNS records do not change)

`youtube-embedder.arknox.in` keeps the same Google A/AAAA records. A domain can be mapped to only one service, so there is a short gap between the delete and the create (usually a few minutes, the certificate is reissued).

```
gcloud beta run domain-mappings delete --domain youtube-embedder.arknox.in --project youtube-embedder-495514 --region asia-southeast1
gcloud beta run domain-mappings create --service youtube-embedder-arknox-git --domain youtube-embedder.arknox.in --project arknox-prod --region asia-southeast1
gcloud beta run domain-mappings describe --domain youtube-embedder.arknox.in --project arknox-prod --region asia-southeast1
```

The owner's Google account must be a verified owner of `arknox.in` in Search Console for the new project's mapping to be allowed. Roll back by deleting the new mapping and creating it again in the old project with the old service.

## What remains in the old project

Everything: the live service, its Cloud Build trigger, the GitHub deployer service account, the Artifact Registry images and the source of the R2/encryption/cron secrets. Nothing was changed or deleted. Remove it only after the domain runs from arknox-prod for a while and the owner agrees.

## Later: the Arknox API

The Rust API goes into arknox-prod in region asia-south1 (Mumbai), with its own service account and its own secrets, using the same layout: Artifact Registry repo, Cloud Run service, Secret Manager, Scheduler and Tasks for jobs.

## OAuth clients must be recreated by the owner

Google OAuth clients cannot be moved between projects. The existing `GOOGLE_CLIENT_ID` and `GOOGLE_SHEETS_CLIENT_ID` belong to the old project, so sign-in keeps working through them after the domain switch as long as the old project exists. To own them in arknox-prod:

1. Console, project `arknox-prod`, Google Auth platform (APIs and Services, OAuth consent screen). Create the app: name Arknox, support email, audience External, contact email. Add authorized domain `arknox.in`. Publish to production.
2. Enable the YouTube Data API v3 and the Google Sheets API (and the Google Drive API only if the Sheets flow needs it) under APIs and Services, Library.
3. Credentials, Create credentials, OAuth client ID, Web application, for each of the two clients below. Authorized JavaScript origin: `https://youtube-embedder.arknox.in`.
4. Client 1 (sign-in and YouTube connect, env `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`). Redirect URIs:
   - `https://youtube-embedder.arknox.in/api/auth/callback/google`
   - `https://youtube-embedder.arknox.in/api/youtube/callback`
   Scope used: `https://www.googleapis.com/auth/youtube.readonly` plus basic profile and email.
5. Client 2 (Google Sheets export, env `GOOGLE_SHEETS_CLIENT_ID` and `GOOGLE_SHEETS_CLIENT_SECRET`). Redirect URI: `https://youtube-embedder.arknox.in/api/oauth/google-sheets/callback`. Sheets scopes are requested by the app at connect time.
6. Put the new values in Secret Manager (`google-client-secret`, `google-sheets-client-secret` as new versions; update the two plain `*_CLIENT_ID` variables on the service) and deploy a new revision. Do not paste them into chat or the repo.
7. Sensitive scopes (YouTube, Sheets) need Google's app verification before the consent screen drops the unverified warning. Users who already connected must reconnect, because refresh tokens belong to the old client.

The redirect URIs come from `lib/sso.ts`, `lib/youtubeConnect.ts` and `lib/googleSheets.ts` in the repo and from NextAuth's standard callback path; `NEXTAUTH_URL` is the custom domain, so the run.app URL cannot complete a Google sign-in.

## Deploy path from GitHub (youtube-embedder)

The repo `mdakashhossain1/youtube-embedder-arknox` deploys on push to `main` through `.github/workflows/deploy-cloud-run.yml` on the self-hosted runner (labels `self-hosted`, `embedr-cloudrun`). Every project value comes from GitHub repo variables, so the workflow file is unchanged.

| Variable | Value |
| :--- | :--- |
| `GCP_PROJECT_ID` | `arknox-prod` |
| `GCP_REGION` | `asia-southeast1` |
| `CLOUD_RUN_SERVICE` | `youtube-embedder-arknox-git` |
| `AR_LOCATION` / `AR_REPOSITORY` / `AR_PACKAGE` | `asia-southeast1` / `youtube-embedder` / `app` |
| `HEALTH_URL` | `https://youtube-embedder.arknox.in/api/health` (works only after the domain switch; until then use the service's run.app URL) |
| `WORKLOAD_IDENTITY_PROVIDER` | `projects/568328165708/locations/global/workloadIdentityPools/github-pool/providers/github-actions` |
| `DEPLOYMENT_SERVICE_ACCOUNT` | `github-deployer@arknox-prod.iam.gserviceaccount.com` |
| `CLEANUP_DRY_RUN` | pre-existing, `false`: the cleanup step really deletes unserved images in `youtube-embedder/app` |

Workload Identity: pool `github-pool`, OIDC provider `github-actions`, condition `assertion.repository=='mdakashhossain1/youtube-embedder-arknox' && assertion.ref=='refs/heads/main'`. No keys exist.

`github-deployer` has `run.developer` on the project, `iam.serviceAccountUser` on `youtube-embedder-run` only, `artifactregistry.writer` plus the custom role `arExtraDeleteImages` (versions/tags/packages delete) on the `youtube-embedder` repo only, and `workloadIdentityUser` for the repo's principal set.

Roll back to the old project by setting the variables back (all nine, `gh variable set NAME --repo mdakashhossain1/youtube-embedder-arknox --body VALUE`): the old values are the fallbacks written in the workflow's `env` block (project `youtube-embedder-495514`, AR `asia-south1/cloud-run-source-deploy/mdakashhossain1-youtube-embedder-arknox/youtube-embedder-arknox-git`), or delete the variables to fall back to them. To roll back a bad release in the new project without a deploy: `gcloud run services update-traffic youtube-embedder-arknox-git --to-revisions=<previous-revision>=100 --project arknox-prod --region asia-southeast1`.

Scheduler: job `embedr-tick` exists in arknox-prod (asia-southeast1), `11,41 * * * *` UTC, POST to the new service's run.app `/api/cron/tick`, same retry config and 120s deadline, same `Authorization` header (copied in memory, never stored). The old job in the old project is paused, not deleted; resume it with `gcloud scheduler jobs resume embedr-tick --project youtube-embedder-495514 --location asia-southeast1` and pause the new one when rolling back. After the domain switch the URI may be changed to the custom domain.

## Database (Supabase), created 31 Dec 2026

- Supabase organization `Arknox Technology` (Free), project `arknox-prod`, region South Asia (Mumbai, ap-south-1), Postgres 17. Data API switched off: the API connects to Postgres directly.
- Project ref `gzcshqununpmhqgoleds`. Session pooler host `aws-1-ap-south-1.pooler.supabase.com:5432`, user `postgres.<ref>` (the `aws-0` host answers "tenant not found").
- Secrets in GCP `arknox-prod`: `supabase-db-password`, `arknox-database-url` and `arknox-queue-url` (same pooled URL, `sslmode=require`). The names `database-url*` belong to the youtube-embedder service: never reuse them.
- Connection checked with psql from a developer machine. Migrations are not applied yet: run `db migrate` once the contact messages migration is committed.
- Free projects pause after 7 days without activity: the keep-alive job in `jobs-schedule.md` must be applied before launch.
