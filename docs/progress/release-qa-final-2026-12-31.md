# Final release QA, live staging stack (2026-12-31)

Re-check of defects D1-D12 from `release-qa-2026-12-31.md` on the live hosts (API revision 00005). Test data only: two QA clients, no imported client touched, no valid contact post, no payment.

## Result per item

| # | Item | Result |
| :--- | :--- | :--- |
| 1 | D1 cache: second client sees none of the first client's data; authenticated GETs `private, no-store` | Pass (panel host). 401s carry it on app, api and admin; website host only serves `/api/v1/platform` (also `private, no-store`). Authenticated 200s were read only on app.arknox.in |
| 2 | http to https 301 on the four hosts (and arknox.in, www) | Pass |
| 3 | Website | Partial: 31 sitemap URLs (en/hi/ar) 200, `lang`/`dir` right, no console errors, CSP clean, `/api/v1/platform` 200, noindex and canonical to apex as expected. D9 FAIL: blog has no RSS autodiscovery link in en, hi or ar |
| 4 | Panel | FAIL: Hosting card still "Sites: 4 · Sample data" (D10); Balance shows no "online payment not available" note (D4); phone country still GB +44 with an Asia/Calcutta time zone (D12). Delete dialog has no double scrollbar (D11 ok at 1280 and 390 wide) |
| 5 | Security | Pass: Cloud Run URLs 403, `/internal` on api 403, no CORS headers for a foreign origin, cookies `__Host-` HttpOnly Secure SameSite=Lax, sign-in rate limit answers 429 with Retry-After after about 15 attempts on a nonexistent email |
| 6 | Maintenance and mail DNS | Pass: arknox.in and www 503, `noindex, nofollow`, `Retry-After: 3600`, no-store. MX, SPF, google verification, two hash TXT, `hostingermail-a/b/c` DKIM CNAMEs unchanged |
| 7 | Sign-in buttons | FAIL: no social button shows. `/api/v1/platform` returns `google:false, github:false, claude:false, chatgpt:false`; Google was expected |

## Root cause of the panel and blog failures

The live panel bundle (`/assets/index-CfeiRqvV.js`) lacks the Balance note text ("Online payment is not available right now") and the `VITE_SAMPLE_DATA` gate in `hosting/sample.ts`. The fixes exist in commit 1505798d. The panel and website were probably not redeployed after it. Redeploy both from HEAD and re-run items 3 and 4.

## Other findings

- N1 Low, panel: opening the "Delete your account" dialog logs a CSP error, "Applying inline style violates ... style-src 'self'" (hash sha256-kLmvWqfziFavKtqHqRsb90f006UAK2Dmd0It5Iz2KFA=).
- N2 Medium, edge: bursts of requests (about 20 curl calls in a few seconds, then a page reload loop on `/balance` for the old QA account "QA Test Bravo") brought a Cloudflare "temporarily banned" 429 page on app.arknox.in for several minutes. A real user who hits a reload loop is locked out of the panel. The loop did not occur for the new QA accounts, so it is tied to that old account, not to the Balance screen.
- N3 Info: sign-up sends no usable session until email is verified, but sign-in works unverified (dashboard shows "Verify your email"). The sign-up mail could not be checked (example.org mailbox).
- N4 Info: sign-in 429 sometimes returns `Retry-After: 0`.

## QA clients left in production (delete needs an emailed code)

- qa+final@example.org (QA Final One), org pid 2574ec9e-2fe6-4a51-9908-50521196db87
- qa+final2@example.org (QA Final Two), org pid b95d7e43-28f3-4560-b598-1bdd70b373c5
- Password for both: the QA test password given in the run notes; delete from the admin side after Owner setup.
- Earlier run: "QA Test Bravo" (org 2d468750-b746-4fcc-b1d4-2059918a9394) was already present.

## Not tested

Admin host beyond headers (Owner not set up), any invite link, valid contact posts and the contact rate limit (D3), contact honeypot, payments and gateways, D2 scheduler and D6 backup (need GCP access), authenticated 200 cache headers on api and admin hosts, mail delivery, the Hindi and Arabic panel, RTL panel layout, blog post, Markdown twin and feed items (blog is empty), delete-account completion, browser back button beyond one sign-out check (it landed on the sign-in page).

## Blockers for switching arknox.in to the new website

1. Redeploy the website and panel from HEAD; D9, D10, D4 and D12 fixes are not live (the website D9 and panel D4/D10/D12).
2. Decide on social sign-in: Google is off in platform settings.
3. Clean the two QA clients from the production database.

Screenshots: `C:\Users\ARKNOX\Documents\arknox-test-screenshots-2026-12-25\release-qa\final-*.png`
