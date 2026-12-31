# Legacy data import

Status: importer written and verified on a local copy of the production schema (31 Dec 2026). It has
**not** been run against Supabase. The only person who runs it there is the owner (see "Running it").

Tool: `arknox-platform/scripts/legacy-import/import_legacy.py` (Python 3, standard library, `psql`),
with `dump_reader.py` (reads the MariaDB dump without a database server). It reads the dump path from
`--dump`, never stores it, and prints counts and sums only.

## How it works

- One transaction. Without `--apply` it ends in `ROLLBACK` (dry run); with it, `COMMIT`.
- It refuses a database host that is not local unless `--allow-remote` is given.
- Every insert has a fresh random `pid`. The private mapping old id to new `pid` is the table
  `legacy_import.map` (old numeric ids only, no names), created by the importer. It is what makes a
  re-run idempotent: mapped rows are skipped, the reconciliation is recomputed over everything.
- A `recon` step compares expected and actual counts and sums. Any mismatch raises an error and the
  transaction is aborted, so a failed check cannot be committed.
- Billing tables are append-only (triggers refuse update, delete and truncate), so a wrong import of
  money is undone by restoring the database, not by deleting. Hence the dry run first.
- Times: legacy `DATETIME` columns are Asia/Kolkata wall clock (the old app set that zone), `TIMESTAMP`
  columns are UTC. Both are stored as UTC `timestamptz`. Dates stay dates.
- Money: `decimal(10,2)` rupees to integer paise, currency `INR` (the only currency in the old data).

## Mapping

| Old | New | Notes |
| :-- | :-- | :-- |
| `users` (27) | `users`, `organizations`, `memberships` (owner) | One organization per client, named like the client, as sign-up does. Name = first + last. Email lower-cased. `email_verified_at` = sign-up time (the old site verified email by OTP or Google). |
| `users.password` | `users.password` = unusable marker | The old hashes are bcrypt, the new ones differ, so none are imported. The marker never verifies. The client sets a password with "Forgot password" (it also works for accounts that never had one). No mail is sent by the import. |
| `users.oauth_uid` (24 Google users) | `google_identities` (or `oauth_identities` once that migration is deployed; the importer detects which) | The Google subject, so those clients can keep signing in with Google. |
| `users.phone` | `users.phone`, `phone_country` `IN` | Only 10 digit mobile numbers; not verified. |
| `users.dob` | `birth_month`, `birth_day` | Year dropped; the birthday mail needs only month and day. |
| `project_orders` (28) | `projects` | `project_price` is the agreed amount before tax (old rule). `gst_applicable` gives `tax_rate_bp` 1800 or 0. `success` becomes `completed`, `active` becomes `ongoing`. |
| `payment_periods` (125) | `instalments` | Amount is **before tax**. Old online payments had overwritten the period amount with base plus GST, so the base is taken back from the gateway's own GST breakdown (Cashfree details, Razorpay order or details). |
| paid `payment_periods` (84) | `project_payments` + `payment_allocations` + `receipts` + `bank_references` | One payment per paid period, in paid-date order. Amount and tax as the client actually paid; `tax_rate_bp` 1800 where tax was charged, 0 where none was (offline and early online payments carried no GST). Method `razorpay`, `cashfree`, or the project's `upi`, `cash`, `bank_transfer`. Reference is the gateway payment id or the bank reference; `source_key` is `razorpay:<payment id>`, `cashfree:<id>` or `legacy-offline:<n>`. |
| `online_payments`, `razorpay_orders`, `cashfree_orders`, `offline_payments` | read only, to build the payments above | See "Dropped". |
| `blog_posts`, `blog_categories`, `blog_tags`, `blog_post_tags` | `content_posts`, `content_categories` | English only. Body cleaned to the editor's tags (scripts, styles, images and iframes removed). Tags kept as post tags. Author shown as "Arknox". `announced = true` so no announcement goes out for an old post. |
| `faqs` (6) | `content_faq_groups` (one group "General"), `content_faqs` | Imported **hidden** (`shown = false`): they are the template text of the old site ("credit/debit cards, PayPal"). The owner decides. |
| `product_categories`, `source_code_products` | `store_categories`, `store_products` | Imported as `inactive`: the product's file is an external link and the new store sells uploaded files only. List price kept; the old discount price is not. |
| `settings.social_media_settings` | `social_links` | Only platforms and https addresses the new site accepts. |

## Not moved, and why

| Old | Why |
| :-- | :-- |
| `admins`, `admin_2fa_attempts`, `admin_remember_tokens` | Staff sign-in secrets; the new platform has its own staff and 2FA. |
| `cron_jobs`, `cron_logs`, `email_otp_verification`, `phone_otp_verification`, `password_reset_tokens`, `user_remember_tokens`, `payment_security_keys`, `migrations` | Operational or secret data, as the owner decided. |
| `settings` (13 keys) | Keys: `cashfree_settings`, `cron_security_token`, `footer_code`, `google_oauth_settings`, `head_code`, `json_code`, `maintenance_settings`, `payment_reminder_settings`, `razorpay_settings`, `setting_name`, `smtp_settings`, `social_media_settings`, `turnstile_settings`. Values hold keys and secrets; the new platform has its own settings. Only `social_media_settings` was used (above). `head_code` and `json_code` are pasted site scripts; the new site has no place for them. |
| `employees` (3) | HR data with salary. `staff` is for sign-in accounts only, and the owner said not to create logins. Payroll is not built. |
| `users`: `address`, `alternate_phone`, `gender`, `citizenship`, `kyc_document`, `profile_picture`, `profile_locked`, `assigned_db_id`, `monitor_api_url`, `monitor_api_secret` | Personal data the new model has no use for yet, or secrets. The new KYC (`kyc-verification.md`) is a provider flow and stores no document number, so the old document path is not imported. Clients re-enter an address when they get an invoice. |
| `admin_messages` (1) | A private message from a client to the admin, no reply record. |
| `images` (2), `product_files`, `portfolio_*` (0), `video_testimonials` (0), blog and product images | The files live on the old host and are not in the dump; the new site stores its own uploaded files. |
| `offline_payment_settings` | The bank details are owner-managed in the new `bank_account`. |
| `product_orders` (3), `store_orders` (2), `product_downloads` (5) | Two completed orders of test size (INR 57.76 in all, for products that were deleted) and three never paid. The new store order needs a live product, a project and an instalment. |
| Gateway orders never completed (39) | Abandoned checkouts, no money. |
| `online_payments` rows (98) | 65 became payments; 22 are the same payment written twice (Cashfree); 11 belong to instalments that were later deleted (test-size, about INR 53). |
| `offline_payments` (19) | 18 became payments; 1 (INR 5.00) belongs to a deleted instalment. |
| Wallet and balance | The old site had none. No `balance_entries` are written. |

## Decisions taken in the import (owner can change)

1. Client passwords are not imported; sign in by Google or "Forgot password".
2. FAQs and the store product arrive hidden or inactive.
3. Receipts are numbered by the database as the payments are inserted, in paid-date order. They are
   new receipt numbers for old payments; whether they may be issued to clients as tax documents is a
   question for the owner's CA (tax rules are still open, `product.md`).
4. Offline payments carried no GST in the old system even on GST projects; they stay tax 0.
5. One unpaid instalment (1 minor unit, INR 0.01) was reduced so the schedule does not exceed the
   agreed amount (the database refuses a schedule above the total).
6. `phone` is kept for 10 digit mobiles only. Birth year, address and gender are not kept.

## Reconciliation (local copy, counts and paise only)

| Item | Old | Dropped | New |
| :-- | --: | --: | --: |
| users, organizations, owner memberships | 27 | 0 | 27 |
| Google identities | 24 | 0 | 24 |
| projects | 28 | 0 | 28 |
| projects, agreed amount (INR minor) | 33,799,900 | 0 | 33,799,900 |
| instalments | 125 | 0 | 125 |
| instalments, amount before tax (INR minor) | 36,104,631 as recorded, less 2,385,732 tax | 1 rounding | 33,718,898 |
| payments (paid periods) | 84 | 0 | 84 |
| payments, amount plus tax (INR minor) | 26,473,132 | 0 | 26,473,132 |
| of which tax (INR minor) | 2,385,732 | 0 | 2,385,732 |
| payment allocations (amount plus tax) | 26,473,132 | 0 | 26,473,132 |
| receipts | 84 | 0 | 84 |
| unpaid instalments (INR minor) | 9,631,499 | 1 rounding | 9,631,498 |
| blog posts, categories | 1, 1 | 0 | 1, 1 |
| FAQs | 6 | 0 | 6 |
| social links | 5 | 1 (platform not accepted) | 4 |
| store categories, products | 1, 1 | 0 | 1, 1 |

Payments by method: razorpay 41, cashfree 25, bank_transfer 7, cash 6, upi 5. Currency: INR only, so
the per-currency sums above are the INR sums. A second run changes nothing (all rows mapped, same
figures).

## Running it

1. Local copy first: restore a schema-only dump of production (`pg_dump -n public --schema-only`), seed the
   counter rows (`payment_counter`, `receipt_counter`, `billing_settings`), then:
   `DATABASE_URL=postgresql://postgres@127.0.0.1:<port>/<db> python import_legacy.py --dump <dump.sql>`
2. Add `--apply` to commit, `--remove-qa` to delete the two QA clients (their organizations) and the
   contact messages named `QA Test...` in the same transaction before importing.
3. For Supabase the owner adds `--allow-remote` and reads `DATABASE_URL` from the secret manager into
   the environment; nothing is printed. Take a dump first (`scripts/db/dump-to-gcs.sh`), run once without
   `--apply`, read the reconciliation, then run with `--apply`.
4. Afterwards: the clients are told to use "Forgot password" or Google; `legacy_import.map` can be kept
   (old ids only) or dropped once the owner is satisfied.

## Legacy files (checked against the old site archive)

Every upload in the new platform is a `files` row with a storage key in the private R2 bucket, and
R2 is still unset (`deploy-state.md`). So no old file is placed yet.

Waiting for R2, to be uploaded by hand once the bucket exists, through the admin screens (never by
writing `files` rows directly):

| Old file | Use | Steps |
| :-- | :-- | :-- |
| 1 blog cover (JPEG, 35 KB) | cover of the one imported post | Admin, Content, the post, Upload cover. It is then stored as a `content` file, with alt text. |
| 5 store product PNGs (one main, four gallery) | images of the imported, inactive product | Admin, Store, the product, add images. |
| 1 demo ZIP (2.8 MB) | the product's file | Same screen, add file. The product stays inactive until it has a file. |

Not imported, on purpose: profile pictures (13), KYC documents (13), payment screenshots (15), temp
uploads (2), loose slider and stock images (4 plus 2 under `assets/uploads`), application logs (55) and
cache (265), vendor and system code. New KYC is a provider flow that stores no document, so old
documents are not needed and are not kept. The three certificate PDFs under `assets/certificates` are
company documents, not client data; the owner can upload them as certificates if still current.
