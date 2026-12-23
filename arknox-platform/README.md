# Arknox platform

| Path | What it is |
| :--- | :--- |
| `apps/api` | Rust API (Loco on Axum, SeaORM, PostgreSQL) |
| `apps/panel` | React + TypeScript client panel |
| `apps/web` | Public website (Astro, static, Cloudflare Workers assets) |

## Run locally (Windows PowerShell)

PostgreSQL is a portable copy in `%LOCALAPPDATA%\arknox-dev`; it does not start with Windows.

```powershell
$pg = "$env:LOCALAPPDATA\arknox-dev"
& "$pg\pg\pgsql\bin\pg_ctl.exe" -D "$pg\data" -l "$pg\pg.log" -o "-p 5432 -c listen_addresses=127.0.0.1" start

cd apps\api
cargo run -- start --server-and-worker      # API on http://127.0.0.1:5150

cd apps\panel                               # second terminal
npm install
npm run dev                                 # http://localhost:5173
```

Sending mail needs an SMTP server on port 1025 (for example Mailpit). Without one,
registration still works and the mail job fails in the queue.

Restart the panel's `npm run dev` after `npm run build`; both write `src/paraglide`.

## Staff sign-in

The staff API is under `/api/v1/admin`. Setting up an authenticator needs a 32-byte key,
which stays in your environment and never in a file of this repository. Without it staff
can pass the password step only.

```powershell
$bytes = New-Object byte[] 32
[Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
$env:STAFF_SECRET_KEY = [Convert]::ToBase64String($bytes)   # keep it; reuse it next time
$env:STAFF_SECRET_KEY_ID = "1"

cd apps\api
cargo run -- task staff_owner email:you@example.com   # prints the one-time link
```

The same task resets an Owner who is locked out (`force:true` when another Owner still
works). Keep two Owners.

| Setting | Meaning |
| :--- | :--- |
| `ADMIN_URL` | URL of the staff app, used in invite and reset links (development: `http://localhost:5174`) |
| `STAFF_SECRET_KEY`, `STAFF_SECRET_KEY_ID` | 32 random bytes in base64 that encrypt authenticator secrets, and a short name for that key |
| `STAFF_SECRET_KEY_OLD`, `STAFF_SECRET_KEY_OLD_ID` | the previous key while rotating |
| `ADMIN_PROXY_SECRET` | the proxy in front of the staff app sends it as `x-admin-proxy-secret`; without it admin routes answer 404. Optional in development |

To rotate the key, move the current pair to `_OLD` and set a new pair with a new id. Each
authenticator secret is encrypted again the next time its owner uses it; drop the old pair
only after every secret and set of backup codes has been replaced. If the key is lost,
every staff member has to set up again, starting with the task above. Keep it in the host's
secret store with one offline copy, apart from database backups.

## Website

```powershell
cd apps\web
npm install
npm run dev        # http://localhost:4321 with live reload
npm run build      # type check and build into dist
npx wrangler dev   # serve dist with the real redirects and headers
```

Restart `wrangler dev` after a rebuild. Old `/home/*` URLs redirect from
`public/_redirects`. Pages live in `src/pages/[...locale]`; add new public pages to
`src/pages/sitemap.xml.ts`.
Legal text in `src/content/legal` was copied verbatim from the old site.

Before this replaces the live site, `/blog`, `/store`, `/login` and `/register`
must exist or redirect.

## Languages

English, Hindi and Arabic, with Paraglide JS. Each app keeps its text in
`messages/<language>.json`; add a new key to every file, or the build fails. The website
serves English at `/`, the others at `/hi` and `/ar`. Legal pages stay in English.
The panel remembers the chosen language in the browser; emails from the API are still
English only.

## Checks

```powershell
cd apps\api
cargo fmt --check
cargo clippy --all-targets -- -D warnings -W clippy::pedantic -W clippy::nursery -W rust-2018-idioms
cargo test
cargo audit
```

## Adding a service

Each service keeps to itself so it can later be deployed on its own:

- its routes live under `/api/v1/<service>`,
- it owns its tables and never queries another service's tables,
- it identifies users by session and API clients with `ApiKeyAuth`,
- it scopes every row and every query to an organization.

## Production settings

`SESSION_SECRET` (32+ random characters), `DATABASE_URL`, `QUEUE_URL`, `HOST` (https URL),
`PANEL_URL` (https URL of the panel, used in email links), `MAILER_HOST`, `MAILER_USER`,
`MAILER_PASSWORD`, and either `CLIENT_IP_HEADER` (behind a trusted proxy: a header with one
address, such as `cf-connecting-ip`, not `X-Forwarded-For`) or `CLIENT_IP_DIRECT=true` (no
proxy).

For staff sign-in also `ADMIN_URL` (https), `STAFF_SECRET_KEY`, `STAFF_SECRET_KEY_ID` and
`ADMIN_PROXY_SECRET` (32+ random characters). The API refuses to start without them.

Billing: run `cargo run -- task billing_autopay` once a day. It first fetches the day's
exchange rates from `EXCHANGE_RATE_URL` (default: ExchangeRate-API's free open access
endpoint, no key; must be https; empty stops fetching), then pays due bills. A rate older
than 36 hours is never used, so without fetching, conversion stops after 36 hours. `cargo run -- task exchange_rates` fetches the rates alone.
A new rate more than 1.2 times away from the stored one is held: conversion from that currency
waits until an Owner confirms it or staff reject it (`/api/v1/admin/exchange-rates/holds`).
