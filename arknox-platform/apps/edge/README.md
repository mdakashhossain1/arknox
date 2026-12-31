# arknox-edge

Cloudflare Worker in front of the API host. It is the only public door to Cloud Run.

What it does on every request:

- answers `403 {"code":"origin_not_allowed"}` for `/internal` and `/internal/*` (any case,
  encoded or doubled slash) without contacting the origin;
- removes any inbound `x-origin-secret`, `x-admin-proxy-secret`, the client-address and
  country headers and `x-forwarded-for`, `x-real-ip`, `forwarded`; then sets
  `x-origin-secret` from the Worker secret, the client address from `cf-connecting-ip` and
  the country from `cf-ipcountry`, under the names in `CLIENT_IP_HEADER` and
  `CLIENT_COUNTRY_HEADER` (must equal the API service's settings of the same names);
- streams request and response bodies, passes cookies and every `Set-Cookie`, never follows
  redirects, and adds `cache-control: private, no-store` when the API sent none;
- refuses bodies over `MAX_BODY_BYTES` (12 MiB, above the API's 11 MiB upload limit) with
  `413 {"code":"payload_too_large"}`, and over `WEBHOOK_MAX_BODY_BYTES` (64 KiB, the API's own
  limit) on `/api/v1/webhooks/*`;
- sends the Razorpay and Cashfree webhook bodies, `x-razorpay-signature`, `x-webhook-timestamp`
  and `x-webhook-signature` on unchanged.

`/internal/*` is exempt from the origin secret on the API side (`apps/api/src/origin.rs`)
because Cloud Scheduler and Cloud Tasks call the Cloud Run URL directly with a Google OIDC
token. That route must never be routed through this Worker, and the Worker blocks it so a
mistake in the route table cannot open it. Do not put the `run.app` URL in any public DNS.

Also set a Cloudflare cache rule of "bypass cache" for the API host; the Worker sends
`cache-control: private, no-store` and `cf.cacheTtl: 0`, but a dashboard rule is the second lock.

## Local checks

```
npm install
npm test
npm run typecheck
npx wrangler deploy --dry-run --outdir "$TEMP/edge-dry"
```

## Runbook for the owner (run later, nothing here has been run)

1. Edit `wrangler.jsonc`: replace `api.example.com` with the API host and `ORIGIN_URL` with
   the Cloud Run service URL of `arknox-api` (no trailing slash).
2. `npx wrangler login`
3. Put the origin secret, the same 32+ character value as `ORIGIN_SECRET` on Cloud Run
   (generate with `openssl rand -base64 48`):
   ```
   npx wrangler secret put ORIGIN_SECRET
   ```
   `wrangler secret put` before the first deploy creates the Worker; if it asks, answer yes.
4. Only if this Worker also fronts the admin host:
   `npx wrangler secret put ADMIN_PROXY_SECRET`
5. On Cloud Run set `CLIENT_IP_HEADER=x-client-ip` and `CLIENT_COUNTRY_HEADER=x-client-country`.
6. `npx wrangler deploy`
7. Check: `curl -i https://<api host>/internal/jobs/x` answers 403 `origin_not_allowed`;
   `curl -i https://<run.app url>/api/v1/...` answers 403 (no secret); a request through the
   API host answers normally.

Rotate: add the new value on Cloud Run first only if the API accepts two secrets (it does not
today: one `ORIGIN_SECRET`). So rotate in one go: `npx wrangler secret put ORIGIN_SECRET`, then
update the Secret Manager value and redeploy the API; expect a minute of 403 answers.

Rollback: `npx wrangler rollback` (previous version), or `npx wrangler versions list` then
`npx wrangler rollback <version id>`. To take the edge offline, remove the custom domain
route in the dashboard; the API stays closed to the public because it needs the secret.
