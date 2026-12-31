# Deploy state

Non-secret facts only. Project `arknox-prod` (568328165708). Updated 31 Dec 2026 (draft, being filled during the first release).

## API

- Cloud Run service `arknox-api`, region `asia-south1`, URL `https://arknox-api-568328165708.asia-south1.run.app` (no trailing slash). Min instances 0, max 3.
- Every request except `/internal/*`, `/_ping`, `/_health`, `/_readiness` needs the header `x-origin-secret` (Secret Manager `arknox-origin-secret`; the same value was handed to the edge agent in a local file).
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
