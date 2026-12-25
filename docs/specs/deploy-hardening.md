# Deploy hardening

What the code now does for abuse and cost limits, the settings that tune it, and what only the
deploy can do. The code part is under `settings:` in `apps/api/config/*.yaml`; every key has a
default, so a deploy sets one only to change it.

## 1. Settings added in the API

| Setting | Default | What it limits |
| :-- | :-- | :-- |
| `password_hashing.concurrency` | 4 | Password hashes and checks running at once in one instance. |
| `password_hashing.wait_ms` | 2000 | How long a request waits for a slot before `429 server_busy`. |
| `mail_caps.per_ip_daily` | 50 | Register and forgot-password mails per client address (IPv4, IPv6 /64) per 24 hours. `0` turns it off. |
| `mail_caps.per_domain_daily` | 200 | The same, per recipient domain. `0` turns it off. Answer: `429 daily_mail_limit`. |
| `read_rate_limit` | session 1 per 100 ms, burst 30; address backstop 1 per 20 ms, burst 150 | Signed-in reads, counted per session cookie, so one account cannot hammer the database from many addresses and many accounts behind one address are not lumped together. |
| `api_key_rate_limit` | 1 per 50 ms, burst 60 | The API-key route, counted per key (hash of the token). |
| `sms.daily_cap` | 200 | Phone codes sent per day across the platform. Answer: `429 sms_daily_limit`; staff see one `sms_daily_limit` entry in the activity log per day. |
| `sms.per_number_daily` | 5 | Codes per phone number per 24 hours, across accounts. |
| `sms.countries` | `["IN"]` | Dialling countries that may be texted (ISO codes). `["*"]` allows every country. Widen it only with a price list in hand. |

Other rules that need no setting: a password is at most 128 characters and is refused before
hashing; a phone code needs a verified email first and, when the platform bot check is on, a
bot-check token; a request body or JSON text with a NUL character is `400 invalid_request`;
a JSON body over 1 MB is `413 payload_too_large`; one organization may leave 10 unpaid gateway
orders a day (`409 too_many_open_orders`) and make 100 API keys a day (`409 too_many_keys`);
revoked API keys older than 90 days are deleted; `last_used_at` of a key is written at most
every 5 minutes; the receipts report comes in pages (`page`, `perPage` up to 500, header
`x-has-more`); a receipt PDF is kept in file storage per payment and language.

Production only: `REQUEST_TIMEOUT_MS` (default 30000) is the global request timeout;
`DB_CONNECT_TIMEOUT` (5000) and `DB_IDLE_TIMEOUT` (600000) are milliseconds;
`DB_MIN_CONNECTIONS` and `DB_MAX_CONNECTIONS` size the pool per instance.

`CLIENT_IP_DIRECT=true` is only for a host where clients reach the app with no proxy. The app
refuses to start with it when `K_SERVICE` is set (Cloud Run): every client would share the
proxy's address and the per-address limits would lock everyone out together. Set
`CLIENT_IP_HEADER` to the header the load balancer or Cloudflare sets.

Choices made without a product decision: the SMS caps and country list live in config, not in
the platform settings table; the daily SMS counter shows to staff as an activity-log entry, not
a dashboard figure; the bot check on register, sign-in, forgot, resend and the phone code
applies only when the platform setting is on and the keys are configured.

### Staff sign-in bot check, and getting back in

Staff sign-in has its own switch (Settings > Sign-in methods, owner only), separate from the
client one. It uses the same Turnstile keys and only takes effect while both keys are stored.
If Cloudflare is down and the owner cannot sign in, turn it off in the database:

```sql
UPDATE platform_settings SET bot_check_staff_required = false, updated_at = now() WHERE id = 1;
```

Staff sign-in works again at once; the public status cache clears within 10 seconds. To open
the client forms the same way, set `bot_check_required = false`.

## 2. Deploy checklist

Nothing below can be done in the code.

- [ ] Cloud Run ingress: allow only the load balancer, or require an origin secret header that
  Cloudflare adds and the load balancer checks, so the service URL cannot be used to skip the
  edge limits.
- [ ] Cloud Run `max-instances` and `concurrency`: set both, sized with the pool
  (`DB_MAX_CONNECTIONS` times max-instances under the database connection limit) and with
  `password_hashing.concurrency` against the CPU of one instance.
- [ ] Budget alerts on the cloud project and the database, at least at 50, 90 and 100 percent,
  sent to a person who reads them.
- [ ] Cloudflare rate-limit rules per route: sign-in, register, forgot, resend, phone code,
  quotation link, gateway orders; a tighter rule than the app's, to stop the traffic before it
  costs an instance.
- [ ] Cloudflare cache rules for the public GET routes (`/content`, `/store`, the platform
  status, public images), honouring the origin `Cache-Control` and `ETag`.
- [ ] The admin proxy forwards the real client address in the header named by
  `CLIENT_IP_HEADER`, and the `x-admin-proxy-secret` header; without it every staff sign-in
  looks like one address.
- [ ] Security headers (`Content-Security-Policy`, `Strict-Transport-Security`,
  `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`) on the panel and admin
  hosts; the API sets its own.
- [ ] Migrations run as a release step, once, before the new revision takes traffic, not at
  instance start.
- [ ] A separate worker container for PDF compiling and background jobs, so a burst of PDFs or
  mail cannot starve the API; the API container then needs no `tectonic`.
