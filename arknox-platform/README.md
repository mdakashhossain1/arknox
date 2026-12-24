# Arknox platform

| Path | What it is |
| :--- | :--- |
| `apps/api` | Rust API (Loco on Axum, SeaORM, PostgreSQL) |
| `apps/panel` | React + TypeScript client panel |
| `apps/admin` | React + TypeScript staff app |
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

cd apps\admin                               # third terminal
npm install
npm run dev                                 # http://localhost:5174
```

Sending mail needs an SMTP server on port 1025 (for example Mailpit). Without one,
registration still works and the mail job fails in the queue.

Restart `npm run dev` in the panel or the staff app after its `npm run build`; both write
`src/paraglide`.

### Optional parts

All of these are off, or show an error, until they are set. Values stay in your environment
and never in a file of this repository.

| Part | How to turn it on locally |
| :--- | :--- |
| Razorpay | `RAZORPAY_ENABLED=true`, `RAZORPAY_KEY_ID`, `RAZORPAY_KEY_SECRET` and `RAZORPAY_WEBHOOK_SECRET`; use test keys only. See `docs/specs/payments-razorpay.md` |
| Text messages | `sms.driver: log` in the settings writes each message to the API log instead of sending it. Without a driver every feature that needs a text message is hidden |
| PDF documents | Install [Tectonic](https://tectonic-typesetting.github.io) and the Noto Sans, Noto Sans Devanagari and Noto Naskh Arabic fonts, then set `pdf` in the settings as below |

`sms` and `pdf` go into `apps/api/config/development.local.yaml`. Git ignores that file, and
the API lays it over `development.yaml`:

```yaml
settings:
  sms:
    driver: log
  pdf:
    tectonic: C:/tools/tectonic.exe   # default: tectonic on the PATH
    fonts_dir: C:/tools/noto          # default: /usr/share/fonts/truetype/noto
    only_cached: false                # let Tectonic download what it needs the first time
```

`cargo run --example quotation_sample -- sample.pdf hi` makes a sample quotation in `en`, `hi`
or `ar`; its first lines name the variables it reads.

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

## Server image and files

`apps/api/Dockerfile` builds the API for x86-64 with Tectonic, the fonts and everything a PDF
needs, and compiles a sample quotation in each language before it finishes. The build has to
reach Debian, GitHub and Tectonic's own server (`relay.fullyjustified.net`).

The production settings keep uploads and PDFs in a private Cloudflare R2 bucket and need these
values from the host's secret store. The app does not start without them.

| Setting | Meaning |
| :--- | :--- |
| `R2_BUCKET` | the bucket's name; no public address |
| `R2_ENDPOINT` | `https://<account id>.r2.cloudflarestorage.com` |
| `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` | an API token that reads and writes objects in this one bucket |

The storage driver is the cargo feature `r2`, which only the image is built with.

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

The build reads these from the environment:

| Variable | Meaning |
| :--- | :--- |
| `ARKNOX_API_URL` | the API the blog, FAQ, testimonials, portfolio, banners, store and social links are read from, such as `http://127.0.0.1:5150`. Without it the site is built with the text kept in the repository and no blog posts or products. With it, an API that does not answer fails the build |
| `ARKNOX_PANEL_URL` | the client panel, where the store's Buy button leads. Without it Buy is not shown |

Before this replaces the live site, `/login` and `/register` must exist or redirect.

## Languages

English, Hindi and Arabic, with Paraglide JS. Each app keeps its text in
`messages/<language>.json`; add a new key to every file, or the build fails. The website
serves English at `/`, the others at `/hi` and `/ar`. Legal pages stay in English.
The panel and the staff app remember the chosen language in the browser. Mails to clients go
out in the account's language; mails to staff are in English.

## Checks

```powershell
cd apps\api
cargo fmt --check
cargo clippy --all-targets -- -D warnings -W clippy::pedantic -W clippy::nursery -W rust-2018-idioms
cargo test
cargo audit
```

In `apps\panel` and `apps\admin`: `npm run lint`, `npm test` and `npm run build`. In `apps\web`:
`npm run build`.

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

`CLIENT_COUNTRY_HEADER` is optional and needs `CLIENT_IP_HEADER`: the header in which the same
proxy names the visitor's country, `cf-ipcountry` on Cloudflare. Without it nobody is warned about
a sign-in from a new country (`docs/specs/activity-log.md`).

For staff sign-in also `ADMIN_URL` (https), `STAFF_SECRET_KEY`, `STAFF_SECRET_KEY_ID` and
`ADMIN_PROXY_SECRET` (32+ random characters). The API refuses to start without them.

Timed commands, run from `apps/api` (`cargo loco` is not set up here; use `cargo run --`, or
the built program with the same words):

| Command | When | What it does |
| :--- | :--- | :--- |
| `cargo run -- task jobs schedule:daily` | once a day | starts the day's jobs: bills of monthly services, exchange rates and auto-pay, payment reminders, birthday wishes, the due archives of the activity log and the clean-up. A second run on the same day starts nothing twice. A worker (`start --server-and-worker`) does the jobs |
| `cargo run -- task content_due` | every few minutes | asks the website to rebuild for blog posts whose time has come |

`cargo run -- task billing_autopay` does only the exchange rates and auto-pay, by hand. See
`docs/specs/jobs.md`.

Exchange rates come from `EXCHANGE_RATE_URL` (default: ExchangeRate-API's free open access
endpoint, no key; must be https; empty stops fetching). A rate older than 36 hours is never
used, so without fetching, conversion stops after 36 hours. `cargo run -- task exchange_rates`
fetches the rates alone. A new rate more than 1.2 times away from the stored one is held:
conversion from that currency waits until an Owner confirms it or staff reject it
(`/api/v1/admin/exchange-rates/holds`).
