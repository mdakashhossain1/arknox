# Deploy state

Non-secret facts only. Project `arknox-prod` (568328165708). Updated 31 Dec 2026 (API, database, jobs and backups section by the API agent).

## API

- Cloud Run service `arknox-api`, region `asia-south1`, URL `https://arknox-api-568328165708.asia-south1.run.app` (no trailing slash). Min instances 0, max 3.
- Every request except `/internal/*`, `/_ping`, `/_health`, `/_readiness` needs the header `x-origin-secret` (Secret Manager `arknox-origin-secret`).
- Public hosts: `HOST=https://api.arknox.in`, `PANEL_URL=https://app.arknox.in`, `ADMIN_URL=https://admin.arknox.in`. No DNS record was created or changed.

## Edge, static apps and Turnstile (31 Dec 2026, edge agent)

Non-secret. Cloudflare account `c31283b936271d5006a3ff717d0dafc7`, zone `arknox.in`. Free plan only.

| Host | What | Cloudflare object |
| :-- | :-- | :-- |
| `api.arknox.in` | API through the edge Worker (custom domain, DNS created by Cloudflare) | Worker `arknox-api-edge` |
| `app.arknox.in` | client panel; `/api/*` goes to the API | Worker `arknox-panel` (assets, SPA fallback) plus route `app.arknox.in/api/*` to `arknox-api-edge` |
| `admin.arknox.in` | staff admin; `/api/*` goes to the API with `x-admin-proxy-secret` | Worker `arknox-admin` plus route `admin.arknox.in/api/*` to `arknox-admin-edge` |
| `new.arknox.in` | temporary website host (the apex still serves Hostinger) | Worker `arknox-web`; only `/api/v1/public/*` goes to `arknox-api-edge` |

- Origin URL in `apps/edge/wrangler.jsonc`: `https://arknox-api-568328165708.asia-south1.run.app` (the older-style URL `https://arknox-api-hxjim7klba-el.a.run.app` is the same service). Both refuse requests without the origin secret.
- Two copies of the edge Worker exist on purpose: only `arknox-admin-edge` holds `ADMIN_PROXY_SECRET`, so the client host can never reach staff routes. Both hold `ORIGIN_SECRET` (copied from Secret Manager `arknox-origin-secret`; `ADMIN_PROXY_SECRET` from `arknox-admin-proxy-secret`). The local secret file was deleted.
- DNS added (all proxied A `192.0.2.1`, placeholder origin, the Worker route answers): `app`, `admin`, `new`. `api` was created by the Worker custom domain. No other record was changed.
- Zone rule added: transform ruleset "Arknox staging noindex" sets `X-Robots-Tag: noindex, nofollow` on `new.arknox.in`. Existing zone rules ("Arknox custom rules", "Arknox rate limits") were left as they were; note the rule that challenges `curl`, `python` and similar User-Agents on pages.
- Turnstile: widget `arknox-launch` (managed) for `arknox.in`, `app.arknox.in`, `admin.arknox.in`, `new.arknox.in`. Site key (public) `0x4AAAAAAHKpmRUEgYdeQ_HK`. Secret key in Secret Manager `arknox-turnstile-secret` (project `arknox-prod`). The apps read the site key from the platform status (`bot_check.site_key`, `staff_bot_check`), which comes from Admin > Settings; the keys are not entered there yet and the bot-check switches are off. An older widget `ARKNOX` (`arknox.in` only) existed before and was left alone.
- Not set up: Cloudflare cache rule "bypass cache" on `api.arknox.in` (the Worker already sends `no-store`), Cloudflare Access on admin, extra rate-limit rules (the free plan holds one rule and it is already used).
- Cloudflare Web Analytics injects `static.cloudflareinsights.com/beacon.min.js`; the CSP blocks it (console noise only). Turn off Web Analytics for the zone or add the host to `script-src`.

Rollback: `npx wrangler rollback` in the app folder (`apps/edge` with `--env admin` for the admin copy, `apps/panel`, `apps/admin`, `apps/web`). To take a host offline, delete its route or DNS record; the API stays closed because it needs the origin secret. The apex and `www` cutover is in `cutover.md` and has not been run.

## API runtime (31 Dec 2026)

- Live revision `arknox-api-00005-55g`, image tag `0b631d9d` (previous revision `arknox-api-00004-g68`, kept for rollback). Image `asia-south1-docker.pkg.dev/arknox-prod/arknox/api:<git sha>` (Artifact Registry repo `arknox`, built by Cloud Build from a clean `git archive`; see `apps/api/cloudbuild.yaml`). Runtime service account `arknox-api`. 1 vCPU, 1 GiB, concurrency 20, timeout 60 s, gen2, startup probe `/_health`, args `start` (server only, no worker; Loco has no `--server` flag, the Dockerfile CMD is `start`).
- Env: `JOBS_DELIVERY=cloud_tasks` (queue `arknox-jobs`), `DB_MAX_CONNECTIONS=4`, `DB_MIN_CONNECTIONS=0`, `DB_AUTO_MIGRATE=false`, `RAZORPAY_ENABLED=false`, `RAZORPAY_ALLOW_TEST_IN_PRODUCTION=true` (remove with live keys, see `launch-cleanup.md`).
- Cloud Run Jobs: `arknox-migrate` (same image, args `db,migrate`; run once, 49 migrations, 82 public tables; can also run `task,staff_owner,email:<address>`), `arknox-db-dump` (image `arknox/db-dump`, runs as `arknox-backup`; re-running on the same day overwrites the day's object).
- Cloud Tasks queue `arknox-jobs`. Scheduler (asia-south1): `arknox-daily`, `arknox-monthly`, `arknox-sweep` (:15), `arknox-keepalive` (:45, GET `/internal/keepalive`), `arknox-contact-purge` (daily 03:15), `arknox-db-backup` (03:30 IST, starts `arknox-db-dump`). `/internal/keepalive` was checked with a real Google token (200) and refused without one (403).
- Backup bucket `gs://arknox-db-backups` (asia-south1, private, lifecycle from `infra/backup/lifecycle.json`); first dump written and verified.
- Service accounts: `arknox-api` (secretAccessor on its secrets, `cloudtasks.enqueuer` on the queue, `serviceAccountUser` on `arknox-scheduler`), `arknox-scheduler` (no roles; signs Scheduler and Cloud Tasks tokens), `arknox-backup` (secretAccessor on `arknox-database-url`, `storage.objectAdmin` on the bucket only, `run.invoker` on `arknox-db-dump`).
- Secrets (names only): `arknox-database-url`, `arknox-queue-url` (not used), `arknox-session-secret`, `arknox-admin-proxy-secret`, `arknox-origin-secret`, `arknox-staff-secret-key` (key id `k1`), `arknox-mailer-user`, `arknox-mailer-password`, `arknox-razorpay-key-id`, `arknox-razorpay-key-secret` (TEST keys), plus the edge agent's `arknox-turnstile-secret`. No `JWT_SECRET` exists in the code.
- The first Owner invite link is in a private local file (not in git), valid 24 hours; the Owner address used is the Google account `arknoxindia@gmail.com`.
- Roll back: `gcloud run services update-traffic arknox-api --region asia-south1 --project arknox-prod --to-revisions=<previous revision>=100`; pause jobs with `gcloud scheduler jobs pause <name> --location asia-south1 --project arknox-prod`.

Checked on 19c1c168 and again on 0b631d9d (revision 00005: `/_health` 200, platform lists the four sign-in booleans all false, `/api/v1/auth/current` 401 `private, no-store`, 27 users rows): `/_health` 200, contact-purge with an OIDC token 204 (the handler's success code), keep-alive 200, API errors carry `Cache-Control: private, no-store`. The per-address contact cap (429) was not exercised on purpose: a valid post stores a message and queues a real support email.

## Fast API build

`apps/api/Dockerfile` uses cargo-chef (dependencies compile in their own layer, reused until `Cargo.toml` or `Cargo.lock` change) and `apps/api/cloudbuild.yaml` uses BuildKit `buildx` with a registry cache at `asia-south1-docker.pkg.dev/arknox-prod/arknox/api-cache:buildcache`. Run from `apps/api` on a clean copy of the source:

```
gcloud builds submit . --project arknox-prod --region asia-south1 --config cloudbuild.yaml --substitutions _TAG=<git-sha>
```

Measured 31 Dec 2026: 24 min with a cold dependency cache, 11 min after a source-only change (was about 40 min). E2_HIGHCPU_8 and E2_HIGHCPU_32 are refused by a quota in arknox-prod (asia-south1); ask for the quota, then add `--machine-type=e2-highcpu-32`. A test build uses `_TAG=cache-test,_EXTRA_TAG=cache-test`; `_EXTRA_TAG` defaults to `latest`. Rollback: deploy the previous tag; or delete `api-cache:buildcache` to force a cold build.

## Still missing (owner)

- Private file storage: `R2_BUCKET`, `R2_ENDPOINT`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` are placeholders (`unset`), so uploads and stored documents will fail until an R2 bucket and token exist (Secret Manager `arknox-r2-*`).
- `RAZORPAY_WEBHOOK_SECRET` (payments stay off until set; live keys later).
- `CONTENT_DEPLOY_HOOK` (website rebuild) is unset.
- Mail: SMTP login is the legacy Hostinger mailbox (`smtp.hostinger.com:465`); the sender row in Admin > Mail and SPF/DKIM/DMARC are owner tasks (`deploy-decisions.md`, 7).
- Offline copy of `arknox-staff-secret-key` (included in the private setup file).
- Monitoring alerts (failed dump job, database size warning) are not created yet.

Edge fixes after release QA (31 Dec 2026):
- Cloudflare's Browser Cache TTL (14400) was added to Worker subrequest answers that had no Cache-Control, so signed-in GETs were cached by browsers. The edge Worker now replaces a bare `max-age=N` with `private, no-store` (the API's own policy is kept). A cache rule "Arknox staging cache" (bypass cache, respect origin browser TTL for `/api/*` on the four hosts) is also in place.
- Redirect rule "Arknox staging https redirect": 301 to https on the four staging hosts only.
- `new.arknox.in/api/v1/platform` (exact path, no query string) is routed to the API besides `/api/v1/public/*`.
- Configuration rule "Arknox staging config" turns off Web Analytics injection (`disable_rum`) for the four hosts only; the zone-wide setting is unchanged.

- GitHub Actions deploy (`.github/workflows/deploy-api.yaml`) is prepared and manual only; its Workload Identity setup in `deploy-plan.md` section 11 has not been run.

Frontend redeploy (31 Dec 2026, 14:21 India time): panel, admin and website rebuilt from `integration` (panel built with its uncommitted working-copy edits to App.tsx, api.ts, index.css, main.tsx) and deployed to the existing Workers; website built against the live API with `ARKNOX_PANEL_URL=https://app.arknox.in`. Versions: panel 641e6b45, admin 20a5913c, web 8e29954a (roll back with `npx wrangler rollback` in each app folder).

Frontend redeploy (31 Dec 2026, from a clean git archive of bfdcffb7): website without the CEO page (version 24987f9d, /ceo answers 301 to /about) and admin with the light and dark toggle (version 3f073705, bundle index-DSUF7HzS.js). The API, panel and edge Workers were not touched. Roll back with `npx wrangler rollback` in apps/web and apps/admin.

Frontend redeploy (31 Dec 2026, from a clean git archive of 8320d75c, apps/web only): website with Sign in, Get started and Client login links to the panel in the header and footer (version c5605dfe, built against https://api.arknox.in with `ARKNOX_PANEL_URL=https://app.arknox.in`). The API, panel, admin and edge Workers were not touched. Roll back with `npx wrangler rollback` in apps/web.

Frontend redeploy (31 Dec 2026, from a clean git archive of f68ff619, apps/web only): redesigned home page (version 2bc00560, built against https://api.arknox.in with `ARKNOX_PANEL_URL=https://app.arknox.in`). Known issue: the site CSP (`style-src 'self'`, `apps/web/public/_headers`) blocks the inline `style` attributes the home page uses (orbit hero `--r`, `--a`), so the orbit does not render in the browser. Roll back with `npx wrangler rollback` in apps/web (previous version c5605dfe).

Frontend redeploy (31 Dec 2026, from a clean git archive of a7b3ed8b, apps/web only): redesigned home page with the inline styles removed so the strict `style-src 'self'` CSP no longer blocks the orbit hero (version 1cfd00d0-7fa3-4305-b63c-49226fac7db6, built against https://api.arknox.in with `ARKNOX_PANEL_URL=https://app.arknox.in`; `npm test` 20/20). Verified live at 1440 and 390 in en and ar: orbit icons visible, no CSP violation except Cloudflare's analytics beacon. Mobile Lighthouse on `/`: Performance 98, Accessibility 100, Best practices 92, SEO 100. Roll back with `npx wrangler rollback c5605dfe-48fd-4640-9737-2e5bee954638 --name arknox-web` (the earlier 2bc00560 deploy is the one with the broken hero; do not return to it).

Correction (31 Dec 2026): version 1cfd00d0 was rolled back at the owner's request; the live website is again c5605dfe-48fd-4640-9737-2e5bee954638. The redesigned home page ships only after the owner approves the design.

Release of 22ac536e (31 Dec 2026, API, panel, admin; web and edge untouched): image `api:22ac536e` built by Cloud Build from a clean `git archive`; pre-release dump at `C:\Users\ARKNOX\Documents\arknox-backups` (outside git). Migrate job `arknox-migrate` ran first (migrations m20261231_000801/000802, succeeded). Live API revision `arknox-api-00011-6db` (image 22ac536e plus `CASHFREE_ENABLED=true`, `CASHFREE_ENVIRONMENT=sandbox`, `CASHFREE_CURRENCIES=INR`, `CASHFREE_ALLOW_TEST_IN_PRODUCTION=true`, `CASHFREE_APP_ID` and `CASHFREE_SECRET_KEY` from Secret Manager `arknox-cashfree-app-id` / `arknox-cashfree-secret-key`, TEST keys). `arknox-api-00011-suy` is the same image without Cashfree. Previous revision `arknox-api-00009-z6w` kept. Panel version d7b128e6-b585-4b43-a4c1-87a83c4ff3ff (was 641e6b45), admin version 624f68b4-94b4-4939-bbe4-f30c9f9ff24b (was 3f073705). Cashfree webhook (TEST dashboard, version 2025-01-01) `https://app.arknox.in/api/v1/webhooks/cashfree` for success, failed and user-dropped payment, refund, dispute created, updated and closed; it uses the Cashfree secret key as signing secret.
Roll back API: `gcloud run services update-traffic arknox-api --region asia-south1 --project arknox-prod --to-revisions=arknox-api-00009-z6w=100`. Roll back panel/admin: `npx wrangler rollback 641e6b45 --name arknox-panel` and `npx wrangler rollback 3f073705 --name arknox-admin` (use the full version ids from `npx wrangler deployments list`). Cashfree off: set `CASHFREE_ENABLED=false` on the service.
Not yet tested: a sandbox payment end to end and admin Settings > Payments (needs a staff and a client sign-in).
Release of 806a5297 (31 Dec 2026, API and panel; web, admin and edge untouched): image `api:806a5297` built by Cloud Build from a clean `git archive` of origin/integration with the committed `cloudbuild.yaml` (default machine; `e2-highcpu-32` is refused by quota in asia-south1). No new migrations since 22ac536e, so the migrate job was skipped. Live API revision `arknox-api-00012-jqm` (same 42 env entries and secrets as 00011-6db, Cashfree sandbox and Razorpay test unchanged); traffic is pinned by revision, so a deploy needs `update-traffic`. `/_health`, `/api/v1/platform` 200. Panel version e049f531-e1e5-4058-8048-6161d8376af1 (was d7b128e6). Panel CSP now carries `style-src-elem 'unsafe-inline'` for Cashfree; POST `/api/v1/auth/google/one-tap/nonce` with browser-like headers answers 200 with a Set-Cookie (without `Sec-Fetch-Site` it answers 403 `cross_site_request`, by design). CI note: the panel job of run 53004058631 failed on `googleOneTap.test.tsx` (it asserts no `'unsafe-inline'` anywhere in `_headers`, which 806a5297 contradicts); API job green. Sandbox payment tests not run: the automation browser tab has no signed-in session.
Roll back API: `gcloud run services update-traffic arknox-api --region asia-south1 --project arknox-prod --to-revisions=arknox-api-00011-6db=100`. Roll back panel: `npx wrangler rollback d7b128e6-b585-4b43-a4c1-87a83c4ff3ff --name arknox-panel`.

Release of 02f94c04 (1 Jan 2027, API and panel; web, admin and edge untouched): image `api:02f94c04` built by Cloud Build from a clean `git archive` of origin/integration (cargo-chef build, about 19 min); CI green on that commit. No new migrations since 22ac536e, so the migrate job was skipped. Live API revision `arknox-api-00013-fzm` (env and secrets identical to 00012-jqm, Cashfree sandbox and Razorpay test unchanged; a `new` tag points at it). Panel version db507a41-0fb8-43c5-90ae-93a22535f88f (was e049f531); `style-src-attr 'unsafe-inline'` verified in the app.arknox.in headers. Razorpay webhook check not done: the dashboard was in Live mode, so it was left alone (owner action: switch to Test mode and check Webhooks).
Roll back API: `gcloud run services update-traffic arknox-api --region asia-south1 --project arknox-prod --to-revisions=arknox-api-00012-jqm=100`. Roll back panel: `npx wrangler rollback e049f531-e1e5-4058-8048-6161d8376af1 --name arknox-panel`.

Frontend redeploy (1 Jan 2027, from a clean git archive of 8db78c42, apps/web only): new design, rewritten legal pages (payment and billing, acceptable use, cookies, data deletion added to the footer, sitemap and search index in en, hi and ar) and the founder card (version d4c56796-c863-4a56-b7d5-e262b2b61113, built against https://api.arknox.in with `ARKNOX_PANEL_URL=https://app.arknox.in`; `npm test` 20/20, 74 redirects ok). Sitemap went from 35 to 47 URLs with none removed; `/ceo` still answers 301 to `/about`. Console on `/` and `/contact` shows only Cloudflare's analytics beacon blocked by the CSP. Roll back with `npx wrangler rollback c5605dfe-48fd-4640-9737-2e5bee954638 --name arknox-web`.
