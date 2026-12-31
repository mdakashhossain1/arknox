# Integration branch: verification record (2026-12-24)

Branch: `integration` (local and `origin/integration`, tip `5a0c274c`), 251 commits ahead of
`main` (`46fd647e`). `main` is untouched. Nothing here is merged; every feature waits for the
owner's manual test.

No report file exists in the repository or on any remote branch. This record was rebuilt from
the commits, the specs in `docs/specs` and a fresh run of every check.

## Checks run on 2026-12-24 (Windows, Rust 1.100.1, local PostgreSQL)

| Check | Result |
| :--- | :--- |
| `cargo fmt --check` | pass |
| `cargo clippy` (strict, as CI) | **fail**: 20 style errors in `src` (`map(..).unwrap_or_default()` to `map_or_default`, one needless `mut`, one `assert!` on emptiness); same count in the lib test build |
| `cargo test` | 85 unit pass; integration 399 pass, **17 fail** (see below) |
| `cargo audit` | pass |
| admin / panel `npm run lint` | pass |
| panel `npm test` | pass |
| admin `npm test` | 172 of 174 pass at the default wait; **all 174 pass** with a longer wait (two lazy pages take 7 to 9 seconds to load on this machine) |
| admin / panel / web `npm run build` | pass |
| admin / panel `npm audit --audit-level=high` | pass |
| secrets in tracked files | none found (only fake `rzp_test_Fake` values and the local `loco:loco` database login) |

### The 17 failing Rust tests

- 16 need the PDF stand-in `tests/fixtures/fake-tectonic`, a `#!/bin/sh` script. Windows cannot
  run it, so receipts, quotations and company-file tests return 500. Expected to pass on Linux
  (CI); not yet confirmed there.
- 1 (`store::pictures_and_files_larger_than_a_form_are_taken`) fails with "Sending request
  failed" on a body larger than the limit. Most likely a Windows connection reset; also
  unconfirmed on Linux.

## What the branch contains (from the merged branches and specs)

Built on the branch:

- Billing: ledger, projects and instalments, payments, reversals with held bills, exchange
  rates and converted auto-pay, rate-jump hold with an admin approvals screen, panel and admin
  connected to the real API, receipts PDF, payment reminders, bank transfers reported by
  clients and approved by staff, project totals by billing day.
- Razorpay checkout and test mode, gateway orders.
- Email backend: connections, senders, purposes; mail sent through the jobs outbox.
- Background jobs with Cloud Tasks, timed runs, retention cleanup, operations screen.
- Sales: leads, clients, company settings and certificates, quotations with PDF (Tectonic),
  versions, public link with emailed code, acceptance that creates the project.
- Admin: approved home and client search, client account tabs, suspending, rate holds.
- Account extras: language, phone and SMS verification, Google sign-in, birthdays, account
  deletion, avatar.
- Content (posts), SEO and recurring services, store (products, orders, downloads).
- Public website changes, redirect check script, CI jobs for admin and panel tests.

Recorded in the specs as not built: reversal button in the admin, removing the Google link,
phone sign-in, staff mail when a rate is held, KYC files.

## Follow-ups

1. Fix the 20 clippy errors (mechanical) so CI passes.
2. Run `cargo test` on Linux or CI to confirm the 17 failures are only the Windows setup.
3. `.claude/cloud/` (555 files, from the `cloud-setup` branch) holds a copy of the owner's
   local Claude skills, agents and memory notes. Decide whether it belongs in `main`.
4. Real company details remain in `apps/admin/src/data/mockCompany.ts` and the API tests and
   example; replace with sample values before any deploy.
5. Manual test by the owner, feature by feature, before any merge to `main`.
