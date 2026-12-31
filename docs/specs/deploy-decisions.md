# Deploy decisions for the owner

Answer one by one, or reply **"yes to all recommended"**. Nothing has been created in any
cloud account. Costs come from `deploy-plan.md` (INR at 85 per USD); items marked "unverified"
are checked on the official page before we spend anything. Context: `deploy-plan.md`,
`deploy-hardening.md`, `db-operations.md`, `jobs-schedule.md`, `apps/edge/README.md`.

## A. Names and accounts

**1. Web addresses (plan Q1).** Why: every cookie, mail link and webhook uses them, and changing later is painful.
- A (RECOMMENDED): `arknox.in` site, `app.arknox.in` panel, `admin.arknox.in` admin, `api.arknox.in` api. Cost Rs 0.
- B: `app` and `admin` forward `/api` themselves and there is no `api` host. Risk: the Razorpay webhook has no public door (see Contradictions).

**2. Who owns the domain and where its DNS lives.** Why: we cannot go live without the zone on Cloudflare.
- A (RECOMMENDED): you own it at your registrar, and you move the name servers to your Cloudflare account. Rs 0 extra.
- B: keep DNS at the registrar. Risk: no Workers custom domains, no WAF; not workable for this plan.

**3. Cloudflare account and plan (Q10).** Why: it is the only public door (site, panel, admin, edge Worker, rate limits, Turnstile, R2).
- A (RECOMMENDED): your own account, Free plan first. Rs 0. Risk: few rate-limit rules, 100,000 Worker requests a day (unverified).
- B: Workers Paid, about Rs 425 a month, when the limits are hit.

**4. Google Cloud project and region (Q5).** Why: it runs the API, jobs, scheduler and backups.
- A (RECOMMENDED): existing project `youtube-embedder-495514`, Mumbai (`asia-south1`), new service only. Rs 0 to set up. Risk: shared billing and org policy; "allow unauthenticated" must be permitted.
- B: a new clean project `arknox-prod`. Same cost, cleaner bills, one more setup step.

**5. Supabase project region and plan (Q4).** Why: it holds all data; the free plan has no automatic backups and can pause.
- A (RECOMMENDED): Free plan, Mumbai, our own daily dump covers backups. Rs 0. Risk: 500 MB limit, pauses after 7 quiet days (keep-alive stops that).
- B: Supabase Pro, about Rs 2,100 a month (unverified), has backups. C: move to Cloud SQL later, Rs 1,200 to 2,500 (unverified).

**6. How deploys run (Q11).** Why: it decides who can release and where the secrets sit.
- A (RECOMMENDED): Cloud Build for the Rust API (Linux x86 needed), started by hand at first, then by a `release-*` tag. Rs 0 to 300 a month (unverified).
- B: GitHub Actions for panel, admin and website only. Rs 0 on free minutes. Risk: two systems to watch.

## B. Services we connect

**7. Mail sender and domain.** Why: sign-up and reset mails fail or land in spam without SPF, DKIM and DMARC.
- A (RECOMMENDED): a real mail provider (we propose; you pick the one you trust), sender `no-reply@arknox.in`, SPF + DKIM + DMARC policy `p=none` for 2 weeks, then `quarantine`. Cost depends on provider (not chosen).
- Decided 31 Dec 2026 (owner: do it the professional way): display name `Arknox`, from `no-reply@arknox.in`, reply-to `support@arknox.in`, set as the default row in Admin > Mail. Merge the provider's SPF include into the existing SPF record (the Hostinger company mail must keep working); never replace the MX, SPF or DKIM records that exist now.
- B: Cloudflare Email Sending if it fits your volume (verify). Risk: newer product, limits unverified.

**8. Live Razorpay account and webhook.** Why: test keys never go to production; the webhook is how paid status reaches us.
- A (RECOMMENDED): keep payments OFF at launch; turn on later with live keys and webhook `https://api.arknox.in/api/v1/webhooks/razorpay`. Rs 0 until then. Needs `RAZORPAY_ALLOW_LIVE=true` too.
- B: payments on at launch. Risk: first real money before the restore drill and a staging test.

**9. Turnstile live keys.** Why: bot check on sign-in and sign-up; keys are pasted in Admin > Settings, not in a secret store.
- A (RECOMMENDED): one widget for the three hosts, client switch ON after a test on real hosts, staff switch stays OFF until you have signed in once. Rs 0.
- B: leave both OFF at launch. Risk: open forms to bots.

**10. Google sign-in (OAuth consent screen).** Why: an unverified app shows a warning and is capped at 100 users.
- A (RECOMMENDED): External app named Arknox, authorised domains `arknox.in`, redirect URLs only on `app.arknox.in`, scopes email and profile only (no review needed). Rs 0.
- B: skip Google sign-in at launch. Risk: fewer ways to join.

## C. Running it

**11. Who gets alerts, and where (Q3).** Why: a full disk or a failed backup is useless if nobody reads it.
- A (RECOMMENDED): email to you plus one more person; Google budget alerts at 50, 90, 100 percent of Rs 1,500 a month. Rs 0.
- B: also a phone channel (WhatsApp or Telegram bot). Extra setup, not built.

**12. Backup retention and second copy (Q12).** Why: our dump is the only backup on the free database.
- A (RECOMMENDED): daily dump at 03:30 kept 35 days, first-of-month copy kept 12 months, plus one copy outside Google (R2 bucket). Rs 5 to 15 a month.
- B: Google bucket only. Risk: one account problem loses everything.

**13. Keep-alive interval.** Why: Supabase pauses a free project after 7 quiet days.
- A (RECOMMENDED): `select 1` every hour at :45 (the route exists); the hourly sweep and daily dump also touch the database. About Rs 17 a month for Scheduler.
- B: every 6 hours. Cheaper, still safe, but one failed call matters more.

**14. Minimum Cloud Run instances.** Why: scale to zero means 2 to 5 seconds of wait on the first request after idle (estimate).
- A (RECOMMENDED): 0 at launch (about Rs 100 to 700 a month in total); raise to 1 when real users complain.
- B: 1 always on, Rs 800 to 1,750 a month in total; no cold start. Command: `--min-instances 1`, undo with 0.

**15. Maintenance window and daily job time (Q6).** Why: migrations and restores need a quiet time; daily jobs follow the clock.
- A (RECOMMENDED): releases and migrations Tuesday to Thursday, 23:00 to 01:00 India time; daily job 02:30 India time.
- B: a window that suits your main clients in other countries (tell us the time zone).

**16. Staging copy (Q7).** Why: test payment keys must never touch production.
- A (RECOMMENDED): later; use local testing until payments go live. Rs 0.
- B: now, a second free Supabase project plus a second Cloud Run service. Rs 0 to 250 a month.

**17. Cloudflare Access on admin (optional).** Why: a second lock in front of the staff screens.
- A (RECOMMENDED): yes, free up to 50 users (confirm when creating). Rs 0. Risk: a mistake can lock staff out.
- B: no, rely on staff sign-in with codes and the admin proxy secret.

## D. Launch and safety net

**18. First-launch checklist (what "ready" means).** All of these must be true, and we record each in the deploy log.
- A (RECOMMENDED): the cleanup list in `launch-cleanup.md` done; `deploy-hardening.md` section 2 all ticked; restore drill passed once; first Owner account created and authenticator enrolled; one full test (sign up, mail, sign in, staff code, quotation PDF, retried job).
- B: launch earlier with open items listed in writing. Risk: you carry them.

**19. Rollback plan.** Why: every release needs a way back that takes minutes.
- A (RECOMMENDED): API `update-traffic` to the previous revision (seconds); panel, admin, site and edge `wrangler rollback`; secrets re-enable the old version; wrong migration restores the dump taken just before it (up to 24 hours of writes may be lost). Last 5 images kept.
- B: also pause Scheduler and the queue first (`gcloud scheduler jobs pause`, `gcloud tasks queues pause`). We do this in A when a job is the cause.

## Runbook: what happens on deploy day

Marks: **[PAID]** can cost money; **[REAL]** creates a real resource or public change; nothing else is free and reversible.
Only start a step when you say "go" for that step. Every step has its check and its undo in `deploy-plan.md`.

| # | Who | Step | Mark |
| :-- | :-- | :-- | :-- |
| 1 | Owner | Answer this page; confirm the domain zone is Active in your Cloudflare. | |
| 2 | Owner | Create the Supabase project (Mumbai, strong password in your password manager). | [REAL] free plan |
| 3 | Owner | Set Google budget alerts at 50, 90, 100 percent of Rs 1,500. | |
| 4 | Us | Enable Cloud Tasks API; create service accounts, Artifact Registry. | [REAL] [PAID] small |
| 5 | Owner + Us | Create each secret in Secret Manager; you paste the values, we never see them. | [REAL] [PAID] about Rs 70 |
| 6 | Us | Build the first image in Cloud Build; run the migrate job once. | [PAID] build minutes |
| 7 | Us | Create `arknox-api` with no traffic, then move traffic after the health check. | [REAL] [PAID] |
| 8 | Us | Create queue, Scheduler jobs, backup bucket, dump job. | [REAL] [PAID] about Rs 17 plus storage |
| 9 | Owner | Create the Cloudflare API token (limited to this zone); you give it only to Secret Manager. | [REAL] |
| 10 | Us | Deploy website, panel, admin and the edge Worker; set Worker secrets. | [REAL] |
| 11 | Owner | Attach the custom domains in Cloudflare. This makes the site public. | [REAL] public |
| 12 | Us | Add rate-limit and cache rules; check the 403 tests from the edge README. | [REAL] |
| 13 | Owner | Add Turnstile keys in Admin > Settings; mail DNS records (SPF, DKIM, DMARC). | [REAL] |
| 14 | Owner + Us | Create the first Owner account, enrol the authenticator, run the full test. | |
| 15 | Us | Run the restore drill; record the date and time taken. | |
| 16 | Owner | Go or no-go against decision 18. Payments stay off until you decide. | |
| 17 | Us | Switch live keys on (Razorpay, Turnstile) only after step 16 (see `launch-cleanup.md`). | [REAL] |

## Contradictions found in the plan

1. `deploy-plan.md` has no `api` host (panel and admin forward `/api/*`), but `apps/edge` fronts a separate API host and the Razorpay webhook needs it. Decision 1 option A settles this; the plan must be updated.
2. Service account: plan uses `arknox-jobs` for Scheduler and Cloud Tasks; `infra/scheduler` and `jobs-schedule.md` use `arknox-scheduler`. The plan also grants it `run.invoker`, while `jobs-schedule.md` says it needs no role. Pick one name before step 4.
3. Sweep time `7 * * * *` in the plan versus `:15` in `jobs-schedule.md`; keep-alive is a separate job at :45 now, while the plan says the sweep is the keep-alive. Scheduler paid-job count is 5, not 4 (plan section 7).
4. Plan section 3 omits `RAZORPAY_ALLOW_LIVE` and `RAZORPAY_ALLOW_TEST_IN_PRODUCTION`, which `production.yaml` requires for live keys.
5. The database size alert is 300 MB in the plan but the dump script warns from 400 MB (`DB_SIZE_WARN_MB`).
6. The production mail sender is chosen in the admin `mail_senders` table, not only by `MAILER_*`; the plan lists only the env names.
