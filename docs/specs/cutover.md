# Cutover: apex and www from Hostinger to the new website

Status: **executed 31 Dec 2026** (see "Executed" at the end). Written 31 Dec 2026 before it ran. Only the owner runs this, after the new site has been
checked on `https://new.arknox.in`. Nothing here touches mail records.

## What changes and what never does

Changes (4 A + 4 AAAA at the apex, 1 CNAME for `www`):

| Name | Type | Current value (rollback copy) | TTL | Proxy |
| :-- | :-- | :-- | :-- | :-- |
| `arknox.in` | A | `195.35.60.207`, `191.96.144.10`, `145.223.124.59`, `88.223.87.240` | auto | DNS only |
| `arknox.in` | AAAA | `2a02:4780:4d:c366:c675:947:84ae:5b46`, `2a02:4780:4a:334b:ce58:7cea:a380:30ca`, `2a02:4780:1e:ab50:2307:f992:cb9e:9e35`, `2a02:4780:21:4ab6:a416:16b2:f0fd:c28c` | auto | DNS only |
| `www.arknox.in` | CNAME | `www.arknox.in.cdn.hstgr.net` | auto | DNS only |

Never touched: every MX (`mx1/mx2.hostinger.com`, `mx1/mx2.hostinger.in`), the apex TXT records (SPF
`v=spf1 include:_spf.mail.hostinger.com ~all`, the Google site verification, the two hash records),
`_dmarc`, `hostingermail1._domainkey`, the `hostingermail-a/b/c._domainkey` CNAMEs, `autoconfig`,
`autodiscover`, the CAA records, `arknox.arknox.in` (tunnel), `youtube-embedder`, `ftp`, and the new
`api`, `app`, `admin`, `new` records.

Mail keeps working because it depends only on MX, SPF and DKIM, none of which change. Webmail and
mail clients use `autoconfig`/`autodiscover` and Hostinger hosts, also unchanged.

## Before the day

1. Confirm the new site on `https://new.arknox.in`: every page in `apps/web/public/_redirects` answers,
   the contact form sends, `/sitemap.xml`, `/robots.txt`, `/llms.txt` load.
2. Check nothing else is served from the Hostinger web space on the apex (old file downloads, a
   `/wp-*` or app path, cron endpoints, `ads.txt` is already in the new site). If something is, move
   it first or keep it on another hostname.
3. Make a full backup of the Hostinger web space and its database (hPanel backups) and keep the plan
   for at least 30 days.
4. Export the DNS zone from the Cloudflare dashboard (DNS, Records, Export) and keep the file. It holds
   the exact rollback values above.
5. TTL: the records are "auto" (300 seconds in Cloudflare), so no TTL change is needed. Pick a quiet hour
   (early morning India time).
6. Tell Search Console owners: after cutover, submit `https://arknox.in/sitemap.xml` again.

## Steps (in this order)

Each step says how to check it and how to undo it. Stop at the first failure and use the rollback.

1. **Attach the apex and www to the Worker.** In `apps/web/wrangler.jsonc` set `routes` to
   `{ "pattern": "arknox.in/*", "zone_name": "arknox.in" }`, `{ "pattern": "www.arknox.in/*", ... }` and
   keep `new.arknox.in/*`; run `npx wrangler deploy` in `apps/web`. A route does nothing until the
   DNS record is proxied, so the live Hostinger site is still served. Undo: remove the two patterns,
   deploy.
2. **Also route the form on the apex.** Add `{ "pattern": "arknox.in/api/v1/public/*", "zone_name":
   "arknox.in" }` to the routes of `apps/edge/wrangler.jsonc` and run `npx wrangler deploy` there (the
   website posts the contact form to its own origin). Add `www.arknox.in/api/v1/public/*` likewise.
   Undo: remove the patterns, deploy.
3. **Turn off the staging noindex rule only after step 5**, never before (it only matches `new.arknox.in`,
   so it needs no change for the apex).
4. **Swap the apex records (the switch).** In Cloudflare DNS, in one sitting:
   a. delete the four A and four AAAA records of `arknox.in`;
   b. add `A arknox.in 192.0.2.1`, **Proxied** (a placeholder; the Worker route answers, the address is never used);
   c. delete the CNAME `www` and add `A www 192.0.2.1`, **Proxied**.
   The new site now answers. DNS caches: 5 minutes at most.
5. **Check at once** (browser with a private window, then curl with a browser User-Agent):
   `https://arknox.in/`, `/about`, `/contact`, `/blog`, `https://www.arknox.in/` (should redirect to or
   serve the apex as designed), `/home/about` answers 301 to `/about`, the contact form sends a test
   message, `https://arknox.in/robots.txt`, `/sitemap.xml`, security headers present, TLS valid
   (the Universal certificate covers the apex and `*.arknox.in`; the CAA records already allow
   Google Trust Services, Let's Encrypt, DigiCert and Sectigo). Mail: send a test mail to and from
   an `@arknox.in` address.
6. **Search.** Submit the sitemap in Search Console; keep 301 redirects (already in `_redirects`).
   Watch Search Console coverage for a week.
7. **Panel links.** If the panel or emails link to the old site, nothing to do; they already use the
   apex.

## Rollback (takes about 5 minutes)

1. In Cloudflare DNS delete the proxied `A arknox.in 192.0.2.1` and `A www 192.0.2.1`.
2. Re-create exactly the rows in the table above (4 A, 4 AAAA at the apex, DNS only; CNAME `www` to
   `www.arknox.in.cdn.hstgr.net`, DNS only). Or import the zone export from step 4 of "Before the day"
   (DNS, Records, Import, choose "do not overwrite").
3. The old site is back as soon as caches expire (5 minutes). Mail was never affected.
4. Afterwards remove the apex and www routes from `apps/web/wrangler.jsonc` (or leave them; they do
   nothing without a proxied record) and redeploy, and note the reason in `deploy-state.md`.

A Worker rollback does not replace the DNS rollback: `npx wrangler rollback` in `apps/web` returns the
previous website version only.

## After a stable week

Remove `new.arknox.in` (DNS record, route, and the "Arknox staging noindex" transform rule) or keep it
as the preview host. Cancel the Hostinger web hosting only after the 30 days; keep the domain
nameserver arrangement and the Hostinger mail plan as they are.

## Rollback snapshot of the apex and www (taken 31 Dec 2026, before any change; non-secret)

Zone `arknox.in` (`96a60024a115417d0cd9f1359a339a25`), SSL mode `full`, no Page Rules, no redirects for the apex or `www`.
Worker routes on the zone: only the staging hosts (`app.`, `admin.`, `new.` and their `/api` paths). None for the apex or `www`.
Zone rulesets: "Arknox custom rules" (block probe paths, challenge scraper user agents), "Arknox rate limits",
and four "Arknox staging ..." rules that match only `api.`, `app.`, `admin.`, `new.arknox.in`.

DNS records of `arknox.in` and `www` (all DNS only, TTL auto unless stated; the id lets the record be recreated exactly):

| Type | Name | Content | Record id |
| :-- | :-- | :-- | :-- |
| A | arknox.in | 195.35.60.207 | 742e980693cbcf4f1ed912c0dca6e43d |
| A | arknox.in | 191.96.144.10 | cf76cdd083933debd836405221209d73 |
| A | arknox.in | 145.223.124.59 | 400428e5595a054ee3a15a1c21241e7a |
| A | arknox.in | 88.223.87.240 | 76b007c43e1166a26037553eaae6d40c |
| AAAA | arknox.in | 2a02:4780:4d:c366:c675:947:84ae:5b46 | 70c45ae4557ee485ac7b3f52d847f9e2 |
| AAAA | arknox.in | 2a02:4780:4a:334b:ce58:7cea:a380:30ca | cf1d59bbe13af3068978ba01d4a6dd44 |
| AAAA | arknox.in | 2a02:4780:1e:ab50:2307:f992:cb9e:9e35 | 1164f725f6cfccbebc73b76053cfef07 |
| AAAA | arknox.in | 2a02:4780:21:4ab6:a416:16b2:f0fd:c28c | 37b8958357eda4d965dc87eacf2ac053 |
| CNAME | www.arknox.in | www.arknox.in.cdn.hstgr.net | a70bbf7c88f13f7b0fa6f0ea0a89ce7b |
| MX | arknox.in | mx1.hostinger.com (5), mx1.hostinger.in (5), mx2.hostinger.in (10), mx2.hostinger.com (10) | unchanged |
| TXT | arknox.in | SPF `v=spf1 include:_spf.mail.hostinger.com ~all`, Google verification (TTL 3600), two hash records | unchanged |
| CAA | arknox.in | 12 records (issue and issuewild: sectigo, digicert, globalsign, comodoca, pki.goog, letsencrypt) | unchanged |

## Maintenance page on the old site (prepared, not active)

Owner instruction of 31 Dec: take the old site offline while its data is migrated. The old Hostinger site itself
stays untouched and keeps running behind the page; only what visitors are shown changes.

Prepared: Worker `arknox-maintenance` (`apps/maintenance`), deployed with **no routes**, so it serves nothing yet.
It answers every request with static HTML (English plus a short Hindi line, support@arknox.in), status 503,
`Retry-After: 3600`, `Cache-Control: no-store`, `X-Robots-Tag: noindex, nofollow`, CSP `default-src 'none'`.

Why it is not active: every apex and `www` record is DNS only, so visitors reach Hostinger directly and
Cloudflare never sees the request. A Worker route or any rule works only on a proxied record. Making the records
proxied is a DNS change, which the instruction did not allow, so it waits for the owner.

To activate (reversible, no record is added or deleted):
1. DNS, set **Proxied** on the four A and four AAAA records of `arknox.in` and on the CNAME `www` (ids above). Nothing else.
2. Add routes `arknox.in/*` and `www.arknox.in/*` to Worker `arknox-maintenance` (dashboard, Workers Routes, or `routes` in
   `apps/maintenance/wrangler.jsonc` then `npx wrangler deploy`). Mail is unaffected: MX, SPF and DKIM stay DNS only.
3. Check: `curl -sI -A "Mozilla/5.0" https://arknox.in/` answers 503 with `Retry-After: 3600`; same for `www`.

To restore: delete the two routes, then set the same nine records back to **DNS only** (ids above). Hostinger answers again
within about 5 minutes. The cutover steps above later replace the proxied records with the placeholder `192.0.2.1` records.

### Maintenance page ACTIVE since 31 Dec 2026, 12:36 India time (about 07:06 UTC)

Owner approved ("take the site offline now"). Done: the nine records above set to Proxied (nothing added or deleted), routes
`arknox.in/*` and `www.arknox.in/*` added to `arknox-maintenance` (routes are in `apps/maintenance/wrangler.jsonc`).
Verified at Cloudflare: https and http, apex and `www`, deep paths all answer 503 with `Retry-After: 3600`, `no-store`, `noindex`.
Resolvers that cached the old addresses keep showing Hostinger for up to a few minutes. MX, SPF, DKIM, DMARC, CAA, the tunnel,
`ftp`, `youtube-embedder` and the api/app/admin/new hosts were not touched. The Hostinger site and its data are untouched behind the page.

Restore the old site (about 5 minutes):
1. `apps/maintenance/wrangler.jsonc`: remove the `routes` block and run `npx wrangler deploy` (or delete both routes in the dashboard).
2. Set the nine record ids from the snapshot back to DNS only (API: PATCH `/zones/96a60024a115417d0cd9f1359a339a25/dns_records/<id>` with `{"proxied": false}`).
3. Check `curl -sI -A "Mozilla/5.0" https://arknox.in/` answers 200 from Hostinger.

## Executed (31 Dec 2026, owner approved "put the site live")

State before: apex and www were proxied (Hostinger addresses behind) and routed to the `arknox-maintenance` Worker.
Website built from a clean `git archive` of HEAD with `ARKNOX_API_URL=https://api.arknox.in` (tests 16/16, build and redirect check ok, 66 pages).

Done:
- `arknox-web` deployed (version 65bd9414). Routes `arknox.in/*` (id 86a7323265294ad18862900c307ee766) and `www.arknox.in/*` (id a58088254cdc4aedb864b5acf27f12b4) re-pointed from `arknox-maintenance` to `arknox-web`. The maintenance Worker still exists.
- `arknox-api-edge` deployed (version 33aff006) with `arknox.in/api/v1/public/*` and `www.arknox.in/api/v1/public/*`.
- Ruleset "Arknox staging https redirect" got two rules: `www.arknox.in` to `https://arknox.in` 301 keeping path and query, and apex http to https 301.
- DNS: the 4 A and 4 AAAA at the apex and the `www` CNAME were deleted; `A arknox.in 192.0.2.1` and `A www 192.0.2.1`, both proxied, were added. MX, SPF, TXT, CAA, DKIM, `_dmarc`, `ftp`, tunnel, `youtube-embedder`, `api`, `app`, `admin`, `new` untouched.

Rollback (old records, all were proxied before the cutover; ids above in the snapshot are now gone, recreate by value):
1. Delete `A arknox.in 192.0.2.1` and `A www 192.0.2.1`; recreate the 4 A and 4 AAAA at the apex and the CNAME `www` to `www.arknox.in.cdn.hstgr.net` (values in the table at the top), proxied.
2. Point both routes back to `arknox-maintenance` (PUT `/zones/{zone}/workers/routes/{id}` with `script`) or delete them to serve Hostinger directly.
3. Optionally delete the two new redirect rules.
