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
`MAILER_PASSWORD`, and either `CLIENT_IP_HEADER` (behind a trusted proxy) or
`CLIENT_IP_DIRECT=true` (no proxy).
