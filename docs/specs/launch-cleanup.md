# Launch cleanup checklist

Remove or switch each item before launch. Paths are under `arknox-platform/` unless stated.
Tick a box only after checking the real production result. Context: `deploy-decisions.md`.

## 1. Sample content

- [ ] Sample blog post `/blog/post/sample-how-to-plan-a-website-or-app-project` (en, hi, ar)
  exists only in the development database (`docs/specs/blog-seo.md` section 8). Never copy it to
  production; if it was copied, delete it in Admin > Content > Posts ("Sample: How to plan...").
- [ ] The "Guides" category: delete it in Admin > Content > Categories if it has no real post.
  With zero posts `apps/web/src/pages/[...locale]/blog/index.astro` serves the blog page as
  `noindex` and drops the feed; that state ends by itself when the first real post is published.
- [ ] Dev-only seed users `user1@example.com`, `user2@example.com`:
  `apps/api/src/fixtures/users.yaml`, loaded by `seed` in `apps/api/src/app.rs`. Never run it
  against production; check `select email from users` has no `example.com` row.
- [ ] Test users and staff made while testing: delete or disable in Admin; keep only the real
  Owner created with `apps/api/src/tasks/staff_owner.rs` (its help text shows `you@example.com`).

## 2. Sample-data screens (still read mock data)

- [ ] Admin: `apps/admin/src/shell/sample.ts` lists them: every `/hosting` page and the `tax`
  setting. Either wire them to the real API (then delete the entry) or hide the route; the
  "Sample data" badge (`apps/admin/src/components/SampleBadge.tsx`, strings `sample_data` and
  `sample_data_hint` in `apps/admin/messages/*.json`) must not stay on a live page.
- [ ] Mock files: `apps/admin/src/data/mock.ts`, `mockHosting.ts`, `mockMail.ts`,
  `mockProjects.ts`, `mockSales.ts`, `mockBalance.ts`, `mockCompany.ts`; remove what no page
  reads any more. `apps/admin/src/data/index.ts` and `platformApi.ts` say which still do.
- [ ] Panel: `apps/panel/src/hosting/sample.ts` (fake `shop.example.com`, `blog.example.com`,
  sample bank-transfer text), used by `pages/Hosting.tsx`, `HostingSite.tsx`, `ProductMap.tsx`,
  `shell/Find.tsx`, `balance/useForecast.ts`. Strings `hosting_sites_sample`,
  `find_hosting_sample`, `pay_reference_sample` in `apps/panel/messages/*.json`. Hide Hosting
  and sample transfer references from the menu until real, or label them clearly.

## 3. Keys and secrets: test to live

- [ ] `RAZORPAY_ALLOW_TEST_IN_PRODUCTION=true` is set on Cloud Run (31 Dec 2026) only because the Razorpay keys in Secret Manager (`arknox-razorpay-key-id`, `arknox-razorpay-key-secret`) are TEST keys, and `RAZORPAY_ENABLED` is false. When live keys go in: add new secret versions, remove this variable (`gcloud run services update arknox-api --remove-env-vars RAZORPAY_ALLOW_TEST_IN_PRODUCTION`), set `RAZORPAY_ALLOW_LIVE=true`, add `RAZORPAY_WEBHOOK_SECRET`, then `RAZORPAY_ENABLED=true`.

- [ ] Razorpay: `apps/api/config/production.yaml` lines 176 to 188. Needs `RAZORPAY_ENABLED=true`,
  live `RAZORPAY_KEY_ID`/`SECRET`/`WEBHOOK_SECRET` from Secret Manager, `RAZORPAY_ALLOW_LIVE=true`,
  and `RAZORPAY_ALLOW_TEST_IN_PRODUCTION` unset. `rzp_test_` keys are refused by
  `src/settings.rs` (line 121). Webhook URL: `/api/v1/webhooks/razorpay` on the API host.
- [ ] Turnstile: keys live in the database (Admin > Settings > Sign-in methods), not the repo.
  Replace any test keys (`1x0000...`, `2x0000...`) with the live widget's; set
  `bot_check_required` on, `bot_check_staff_required` off until the first staff sign-in.
- [ ] Mail: `MAILER_HOST`, `MAILER_PORT`, `MAILER_USER`, `MAILER_PASSWORD`
  (`config/production.yaml` lines 76 to 87) must be the real provider, not Mailpit
  (`config/development.yaml` line 62). Set the real sender in Admin > Mail (`mail_senders`
  table); `src/email.rs` line 432 says the app's own placeholder From is for development only.
- [ ] Secrets set only in Secret Manager, never in the repo: `DATABASE_URL`, `SESSION_SECRET`,
  `ORIGIN_SECRET`, `ADMIN_PROXY_SECRET`, `STAFF_SECRET_KEY(_ID)`, R2 keys,
  `CONTENT_DEPLOY_HOOK`, `CLOUDFLARE_API_TOKEN` (`deploy-plan.md` section 3). Keys used while
  building and testing locally are replaced with new values, not reused.
- [ ] `config/production.yaml` header and line 10 mention `JWT_SECRET` and `REDIS_URL`; confirm
  nothing reads them (plan Q9) and reword the header.
- [ ] Google sign-in: client id and secret for the production OAuth app and redirect URLs on
  `app.arknox.in` only (`src/jobs/google.rs`, `src/platform.rs`).

## 4. Dev flags and bypass settings

- [ ] `INTERNAL_DEV_BYPASS` / `jobs.dev_bypass`: set from the env in `apps/api/config/test.yaml`
  line 116 and read in `apps/api/src/controllers/internal.rs` line 36 and `src/settings.rs`
  line 258. The code ignores it in production, but the variable must not exist on Cloud Run;
  check `gcloud run services describe arknox-api` env list.
- [ ] `DB_AUTO_MIGRATE=false` on the service (migrations run only from the `arknox-migrate` job).
  The `dangerously_truncate` and `dangerously_recreate` keys in `config/production.yaml`
  (lines 121 to 123) must stay false.
- [ ] `CLIENT_IP_DIRECT` unset on Cloud Run (the app refuses it there); `CLIENT_IP_HEADER`
  and `CLIENT_COUNTRY_HEADER` equal the edge Worker's values.
- [ ] `JOBS_DELIVERY=cloud_tasks` with all five `CLOUD_TASKS_*` values set; `QUEUE_URL` unset.
- [ ] Website dev route: `apps/web/dev-sheets.mjs` line 6 injects `/dev/logo-seasons`
  (`apps/web/src/dev/logo-seasons.astro`, `noindex, nofollow`) only on `astro dev`; verify it is
  absent from `apps/web/dist` after the production build.
- [ ] Panel `apps/panel/src/preview/` and `season/`: confirm no dev-only switch (season
  override, preview scenes) is reachable on the production build.

## 5. Hosts, cookies and domains

- [ ] Cookie names: development uses `arknox_session` (`config/development.yaml` line 116,
  `config/test.yaml` line 106); production uses `__Host-arknox_session` (line 146) and the
  device cookie `__Host-arknox_device` (`src/activity/sign_ins.rs`). `__Host-` needs HTTPS, no
  `Domain`, so each of panel, admin and API host keeps its own cookie. Test after deploy.
- [ ] Localhost values to replace by env on Cloud Run: `host: http://localhost:5173`
  (`config/development.yaml` line 27), `PANEL_URL`, `ADMIN_URL` (lines 120 to 121), `API_URL`,
  `HOST`. Production must read the real `https://app.arknox.in` and `https://admin.arknox.in`.
- [ ] `apps/api/src/content/mod.rs` line 195 allows `http://localhost:` only for the
  website-rebuild hook in development; `CONTENT_DEPLOY_HOOK` in production must be https.
- [ ] `apps/edge/wrangler.jsonc`: replace `api.example.com` (line 11) with the API host and
  `ORIGIN_URL` (`arknox-api-PLACEHOLDER-el.a.run.app`, line 13) with the real Cloud Run URL. No
  trailing slash; the `run.app` URL is never put in public DNS.
- [ ] `apps/web/wrangler.jsonc` has no route yet; add the `arknox.in` custom domain at deploy.
  Panel and admin have no `wrangler.jsonc` yet (plan task T3).

## 6. Search visibility and the website

- [ ] `apps/web/astro.config.mjs` line 7 `site: 'https://arknox.in'`, `src/data/company.ts` line 8
  `origin`, and `public/robots.txt` lines 37 to 38 (`Sitemap:`) must match the final public host,
  or sitemaps and canonical links point at the wrong place. Also `src/pages/sitemap.xml.ts`,
  `sitemap-store.xml.ts`, `llms.txt.ts`.
- [ ] `noindex` states, none may remain on a live page: `src/pages/[...locale]/404.astro` and
  `search.astro` are meant to stay `noindex`; `blog/index.astro` is `noindex` while no post exists
  (see section 1); the quotation link sends `x-robots-tag: noindex` on purpose
  (`apps/api/src/controllers/quotation_link.rs` line 34). Panel and admin hosts should answer
  `X-Robots-Tag: noindex` and `Disallow: /` (check their Worker headers).
- [ ] `src/data/company.ts`: `foundingDate` is `2024-08-24`, the trademark date (certificate no.
  6590479), not a placeholder, but confirm it is still what you want shown. `legalName` is
  `undefined` and stays hidden until you give the registered name.
- [ ] Old-site claims held back until the owner confirms them (memory `public-website`); review
  `src/data/company.ts` certificates and `about.astro` before the site goes public.

## 7. Documents, tests and repository

- [ ] Testing-guide leftovers: `company-docs/manual-test-checklist.md` and
  `Downloads\arknox-testing-guide.md` are outside the repo (git-ignored); finish or archive them,
  and confirm the old live keys they mention were replaced.
- [ ] `docs/progress/` and `docs/specs/*wireframe*.md` are working notes; decide whether they
  stay in the repository.
- [ ] Local overrides never committed: `apps/api/config/development.local.yaml` and any `.env`.
- [ ] `apps/api/config/production.yaml` shows as modified in `git status` (uncommitted); review
  and commit it separately before release.
- [ ] Run the secret scan on tracked files once more on the release commit.
