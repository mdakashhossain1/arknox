# Project delivery: rules found in the legacy code

Scope: how a finished client project is handed over (completion, files, documentation,
licences, certificates, invoice copies, download permission, repository use, assisted
delivery, support or warranty, acceptance). Sources read: `arknox-legacy-code/code/application`
(paths below are relative to it) and `creativlab-laravel`. Nothing in the sources was changed.
No personal data or secret is copied here; a hard-coded secret is named by file and line only.

## 1. Short answer

- The old system has **no project delivery at all**. A custom client project is only a row
  (`project_orders`) plus payment instalments (`payment_periods`). Nothing is attached to it:
  no file, zip, link, documentation, licence, repository, certificate, handover or acceptance
  record, and no warranty or support period.
- "Completed" is a status the admin sets by hand. Delivery happened outside the system
  (chat, email, a link sent by hand, or a developer doing the work on the client's server).
  The free-text `payment_structure` notes in the live data show it: "after the payment is done
  then we can give the full access", "work is done now client have to pay", "pay after work".
  That is the one real delivery rule the business used, and it was never enforced by code.
- The only file download that exists is the **Source Code Store** (ready-made products bought
  from a catalogue), not client projects. It is logged-in, paid-only, expiring, but is not
  self-service for projects, and has real holes (section 5).
- **No licence** is generated, stored, validated or signed anywhere in the app code (section 6).
- The `Certificate` page is a public page of the company's own credentials, not a delivery
  certificate (section 4).
- GitHub or any repository use for delivery: none. The only mention is a social-media icon
  (`helpers/social_media_helper.php:155,224`).

The store side is already specified in `docs/specs/store.md`; this file does not repeat it.
Anything below marked **KEEP** must survive the rebuild, **WRONG** must not be copied, **MISSING**
is something the owner needs and legacy never had.

## 2. Project completion and handover

| # | Rule or fact | Source | Verdict |
| :--- | :--- | :--- | :--- |
| 2.1 | Project statuses are `active`, `hold`, `success` (shown as "Completed"). Column is a free `varchar(50)`, not an enum, so any text can be saved. | `views/admin/startnew.php:234-238,430-434,686-687`; `database/arknox_database_updated.sql:1359` | KEEP the three states and the meaning; WRONG to leave it free text |
| 2.2 | Only an admin changes status, by editing the project. Create and update copy the posted status as is. | `controllers/Admin.php` `save_project_order` 252-319, `update_project_order` 991-1013 | KEEP (staff-only); WRONG: no allowed-values check, no transition rule, no history |
| 2.3 | Completing does not check payments. A project can be `success` with money still owed; the free-text note is the only reminder. | same functions; data pattern in `payment_periods` and `project_orders` dump 1374-1399 | WRONG; new rule needed (section 7) |
| 2.4 | Completing sends nothing to the client: no mail, no SMS. Only creation sends a mail with the payment schedule. | `Admin.php` `send_project_creation_email` 328-430, template `views/emails/project_created_notification.php` | MISSING |
| 2.5 | The client sees completed projects in a list (id, name, dates, status, price, payment mode) and a "View Invoice" link. No files column, no download. | `Users.php` `competed_projects` 206-213; `views/users/complete_projects.php:12-38` | KEEP the list; MISSING deliverables |
| 2.6 | A project may only be created if the client's profile is complete (name, contact and so on). | `Admin.php` 240-245 (`start_new_project`), 256-267 (`save_project_order`); `User_model::check_profile_completion` | KEEP |
| 2.7 | Project dates: start and end are required; end is a plan, never changed by completion. | `database/arknox_database_updated.sql:1361-1362` | KEEP as planned dates; add real completion date (MISSING) |
| 2.8 | `hold_note` gives the reason a project or an instalment is on hold; shown to the client. | `Admin.php:274,304`; `sql:1019` | KEEP |
| 2.9 | Admin can hard-delete a project; the instalments and any history go with it, no confirmation, no log, no block when money was paid. | `Admin.php` `delete_project_order` 1017-1026 | WRONG |
| 2.10 | The completed-projects page for an admin account loads the *admin's own* projects (it reads the session user). | `Users.php:206-213` (the route is under `Users`, the guard is `user_role == 'user'`, `Users.php:12`) | n/a, noted |

Handover and acceptance: no table, field, screen or mail exists. The only text is the unfilled
project agreement template (section 8).

## 3. Payment conditions that gate delivery

| # | Rule | Source | Verdict |
| :--- | :--- | :--- | :--- |
| 3.1 | Instalments (`payment_periods`) carry status `pending`, `hold` or `success`, a due date (`payment_date`), a last date (`last_payment_date`, in practice the paid date), base amount, currency (default INR), label. | `sql:1010-1021`; `Admin.php:294-311` | KEEP (as instalments with due date, state, paid date) |
| 3.2 | The admin enters the **base** amount. 18 percent tax is added at payment time, unless the project has `gst_applicable = 0` (then 0). | `Admin.php:281,307,1045,1055`; `models/PaymentModel.php` `get_tax_rate_for_payment` 665-674 | KEEP the "tax can be off per project" idea; WRONG hard-coded 18 and INR (arknox is global) |
| 3.3 | A client may pay only their own pending instalments. | `Users.php` `pending_payment` 331+; `ProjectOrderModel::get_pending_payments_by_user` | KEEP |
| 3.4 | Invoice for a paid instalment is made on demand: only for the signed-in user's own row with status `success`; number is `PAY-` plus the row number zero-padded to six; base = amount / (1 + rate); tax = amount - base; date = paid date. | `Users.php` `payment_invoice` 288-328; `helpers/pdf_helper.php` `project_payment_invoice_data` 92-113 | KEEP the "own paid bill only" rule; WRONG: invoice number is the database row number (public id rule) and is not a gap-free per-seller series |
| 3.5 | The project invoice page shows project name, price, payment structure, address, created date. | `Users.php` `view_invoice` 268-285 | WRONG, see 5.1 |
| 3.6 | Payment reminders go out by cron to users with pending instalments, by email, and SMS to only the last five users; frequency is a setting, with an on/off switch. | `controllers/Cron.php` `send_payment_reminders` 89-150, `master_cron` 204-245, `should_run_payment_reminders` 318-365 | KEEP reminders and the setting; WRONG the "last 5 users" SMS cap |
| 3.7 | The deliverable is never tied to a paid instalment, to the final instalment or to full payment. The only written rule is the agreement template: "Final payment before the final handover" and "Upon full payment the client will own the intellectual property". | `views/project_terms.php:124,135-137` | KEEP as business rule (section 7); MISSING in code |
| 3.8 | Cancellation and refund policy: no cancellation once substantial work began; partial refund by work done; no refund for services fully delivered or completed; approved refunds paid within 7 days. | `views/refund_cancellation.php:107-114,127` | KEEP as legal text owned by the owner; do not machine-translate |

## 4. Certificates

- `GET certificate` shows Arknox's own company credentials (tax registration, small-business
  registration, ISO 9001:2015 and a start-up programme) as images in modals.
  `config/routes.php:75`, `controllers/Home.php:191-195`, `views/certificate.php:31-74`.
- No certificate of delivery, completion or ownership is generated for a client.
- Warning for the rebuild: the page asserts these credentials. They are held back until the
  owner confirms them (see project memory on the public website).
- A client "certificate" system appears only as the *content of a client job* (a project named
  for a certificate system in `project_orders`), not as a feature of this app.

## 5. Download permissions and defects (Source Code Store, the only download in legacy)

Rules to **KEEP** (already in `docs/specs/store.md`, repeated here with source):

| # | Rule | Source |
| :--- | :--- | :--- |
| 5.K1 | Only the signed-in buyer of a `payment_status = completed` order downloads; the order must belong to the session user. | `controllers/StorePayment.php` `download` 210-224; `controllers/Dashboard.php` `download_product` 331-343 |
| 5.K2 | Access ends at `download_expires_at` = payment time plus one year; expired means refuse. | `StorePayment.php:171,226-229`; `Dashboard.php:345-349` |
| 5.K3 | The file must belong to the order's product. | `StorePayment.php:234` |
| 5.K4 | Every download writes a log row: order, user, product, file, random token, IP, user agent, time. | `StorePayment.php:238-249`; `models/Store_model.php` `log_download` 435-439 |
| 5.K5 | A user cannot buy a product they already own. | `StorePayment.php:47-52`; `Store_model::verify_user_purchase` 425-431 |
| 5.K6 | Staff may download any paid, unexpired order file; logged as the buyer with "Admin Download" in the user agent. | `Admin.php` `download_file` 3801-3868 |
| 5.K7 | A file is either an upload or an external link; Google Drive, Dropbox and OneDrive share links are rewritten to direct-download links. | `Store_model::get_direct_download_url` 249-285 |
| 5.K8 | File kinds: source_code, documentation, database, additional, zip_archive, image, video, other. Upload types: zip, rar, 7z, tar, gz, pdf, doc, docx, txt, sql, json, xml, csv; max 100 MB. | `sql:1299`; `Admin.php:3489-3490` |
| 5.K9 | The buyer gets a purchase mail with a PDF invoice attached and a link to "my purchased products"; an SMS goes out on success and on failure. | `StorePayment.php` `send_purchase_confirmation_email` 277+; `views/emails/store_purchase_confirmation.php` |
| 5.K10 | The buyer gets documentation as a file of kind `documentation` inside the product; there is no separate documentation area. | `sql:1299`; `views/users/download_product.php:174-178` |

Defects to **avoid** (WRONG):

1. **5.1 View-invoice IDOR.** `Users::view_invoice($order_id)` loads any project by row number and
   prints its price and payment notes under the caller's own name. No ownership check.
   `Users.php:268-285`. Same shape for other id-in-URL pages (`store/download/(:num)/(:num)`,
   `config/routes.php:157`).
2. **5.2 Anyone can cancel a paid order.** `StorePayment::verify_payment` takes `store_order_id`
   from the request and never checks the caller owns it, that it is still pending, or that the
   gateway order id matches the stored one. A bad signature sets the order to
   `failed`/`cancelled`, which locks a real buyer out. `StorePayment.php:129-207`.
3. **5.3 Price and tax from the browser.** `create_order` trusts posted `tax_rate`, `tax_amount`
   and `total_with_tax`, falling back to 18; the order stores the client's total. `StorePayment.php:38-40,
   67-76`. Tax is computed three different ways in the same flow (`:61-64`, `:285-292`, `Store.php:277-280,336-339`).
4. **5.4 "Downloads" is counted at purchase.** `increment_downloads` runs after payment, not
   after a download. `StorePayment.php:186`; `Store_model.php:173-178`.
5. **5.5 Access length contradicts itself.** Product page says "Lifetime access"
   (`views/store/product.php:586`); mail and code say one year (`views/emails/store_purchase_confirmation.php:163`;
   `StorePayment.php:171`).
6. **5.6 No download limit, no one-time link.** The logged `download_token` is never checked.
   External files are a permanent redirect to the stored URL, so the link leaks to the buyer
   and can be shared. `StorePayment.php:252-262`.
7. **5.7 Files readable by guessable path.** Uploads go to `uploads/store/files/` named
   `<time>_<product id>_<original name>` and no `.htaccess` was found in that folder; whether the
   web server blocks direct access is unproven. `Admin.php:3483-3506`. Files are loaded whole into
   memory to send (`file_get_contents`), a problem for 100 MB files.
8. **5.8 ZIP handling is dead code.** `is_zip_archive` and `zip_extracted_path` exist, and delete
   code cleans an extracted folder, but nothing in the app ever extracts a zip
   (`Store_model.php:346-349`; no `ZipArchive` in application code). Do not build on it.
9. **5.9 No refund path closes access.** `payment_status` allows `refunded` (`sql:1329`) but no
   code revokes a download on refund.
10. **5.10 Order table drift.** Code reads and writes `store_orders` (with subtotal and tax
    columns); the dump in `database/arknox_database_updated.sql` only holds `product_orders`
    (`:1321`). The real schema was not recoverable from the repository.
11. **5.11 Universal delete.** `Users::delete_record` deletes any row of several message tables by
    posted id, with no ownership check. `Users.php:133-179`.
12. **5.12 Admin has no second check** on destructive actions (project and product delete):
    plain GET or POST, no CSRF token was seen on these calls. `Admin.php:1017-1026,3470+`.

## 6. Licences and signing: how it was ever done

- **Licence key generation or validation: none.** A search of controllers, models, helpers,
  libraries, config and views found no licence, serial, activation or purchase-code logic. The
  word "licence" appears only in the generated terms of service (`views/terms.php`, in the
  third-party text) and in "Driving License" as an accepted ID type (`views/users/general_setting.php:362`).
- The store product record has a `version` and `requirements` but no licence type or key
  (`sql:1550-1572`). The store shows "Full source code, Documentation included"
  (`views/store/checkout.php:241-242`) and "one-time purchase" (`views/store/product.php:586`),
  with no licence terms attached to the purchase.
- **What was signed or verified, and for what:**
  - Razorpay payment signature checked through the Razorpay SDK `verifyPaymentSignature`
    (`StorePayment.php:163`) and for project payments in `controllers/PaymentController.php`.
  - `helpers/hmac_helper.php` (HMAC-SHA256 with `hash_equals`, `generate_nonce`) and
    `helpers/jwt_helper.php` (firebase/php-jwt) produce a short "security token" returned with a
    payment order (`StorePayment.php:93,117`). They protect the payment handshake only.
  - Cron endpoints compare a query-string token to a **hard-coded token in the source**
    (`controllers/Cron.php:383-390`; value not copied here). Rotate it; never carry it over.
  - The cost-probe PHP file a client downloads is protected by a secret the client sets in the
    file (`views/users/probe/arknox-probe.txt:20-31`). Not a licence.
- **Nothing was digitally signed:** no signed download URL, no signed PDF, no signed invoice, no
  e-signature on the agreement.
- In `creativlab-laravel`: the Ecommerce module issues a per-order-item `download_token`
  (`hash('sha256', Str::random(40))`, unique column) when a digital order is approved or paid;
  the buyer must be signed in and own the order to use it, then is redirected to the product's
  plain `download_url`. Sources: `Modules/Ecommerce/Database/Migrations/2026_06_18_000002_add_download_token_to_order_details_table.php`,
  `Modules/Ecommerce/Http/Controllers/Admin/OrderController.php:49-131` (`paymentStatus`,
  `dispatchDigitalDelivery`), `EcommercePaymentController.php:547-605`, `UserPaypalController.php:308-350`,
  `app/Http/Controllers/User/ProfileController.php:241-266` (`downloads`, `serveDownload`),
  `routes/web.php:142-143`, mail `app/Mail/DigitalProductDelivery.php`. It is **not a licence**.
  Weak points: no expiry, no limit, no log, no one-time use, the stored URL is permanent, the
  token is re-issued on each dispatch in `EcommercePaymentController.php:559-561` (no
  `whereNull` guard, unlike `OrderController.php:71`). A separate `ValidateSignature` middleware
  and `URL::signedRoute` exist only for a public invoice link
  (`Modules/Webinar/App/Services/LandingPayments.php:106`). It is a sound idea for invoices.
- In `creativlab-laravel` the `client_projects` table has status `active`, `paused`, `completed`;
  instalments `pending`, `paid`, `overdue`, a unique `invoice_number`, base, GST and total
  amounts, `paid_at`, with per-project `gst_enabled` and `gst_percent`
  (`Modules/Subscription/Database/Migrations/2026_06_13_000001_create_client_projects_table.php`,
  `..._000002_create_client_project_installments_table.php`). Better shaped than legacy
  (a real paid state, percentage per project, invoice number) but it also has no deliverables,
  handover, warranty or licence.

## 7. Rules that must exist in the rebuild (decisions for the owner, from the above)

These come from the evidence; none was in legacy code except where a source is given.

1. **KEEP:** delivery of project work is conditional on payment. Legacy evidence: agreement
   template clauses (`project_terms.php:124,135-137`) and the free-text payment notes.
   Proposed: the self-service download of a project's final files opens only when the project is
   Completed and the instalments the owner marks as "required before handover" are paid.
   Partial-payment projects: owner decides whether early deliverables (design, demo) are allowed.
2. **MISSING (owner confirmed no self-service download existed):** a client opens a completed
   project and sees deliverables: files or zip, documentation, any link, plus a copy of the
   quotation and the paid invoices. Reuse the store's proven rules 5.K1-5.K8 (signed-in owner,
   expiry, per-file download log, private storage, direct-link rewriting) and fix defects 5.2-5.7.
3. **MISSING:** a handover record per project: who delivered, when, what was delivered, and a
   client acceptance (accept, or report an issue) with a date. Legacy agreement text promises a
   client testing window (`project_terms.php:147-148`, number left blank) and revision rounds
   (`:129-131`, blank); these are the only acceptance-like rules and are unfilled placeholders.
4. **MISSING:** assisted or personal delivery (the developer installs on the client's server,
   publishes to the app stores). The agreement says the developer helps with store submission and
   the client pays the store fees (`project_terms.php:152-153`); several real projects were exactly
   this (hosting setup, publishing an app). Needs its own deliverable type (a step list and a
   done date, no file).
5. **MISSING:** support period or warranty. No field, text or rule exists for project work. The
   only "support" is a contact address on mails. The agreement has bug-fix wording tied to the
   testing window only (`:147-148`). Owner must set a default (days after handover) and whether it
   is per project.
6. **MISSING:** licence for what is handed over (and for store products). Legacy had none. The
   agreement gives ownership on full payment and lets the developer show the work in their
   portfolio unless forbidden (`project_terms.php:135-137`): KEEP that ownership-on-full-payment
   and portfolio rule, but record it per project. If a licence key is ever wanted, it needs new
   design (signing with a private key, never a bare random string).
7. **MISSING:** repository handover (GitHub or similar): none in legacy. If wanted, store the
   link as a deliverable of kind "repository"; do not store tokens.
8. **KEEP:** paid-bill copies come from one place and only for the owner of the bill (3.4);
   add the quotation copy once the sales-document module issues one (`docs/specs/sales-documents.md`).
9. **KEEP:** reminders for unpaid instalments (3.6), plus a handover mail when a project becomes
   Completed (2.4).
10. **Design principles from the project rules:** public ids only (`pid`), never the row number in
    a link; money in minor units with currency; tax and invoice numbering per seller country, not
    a fixed 18 percent; times in UTC; text through message keys, not sentences in the API.

## 8. Third-party, licensed or copied code seen on this path

- `third_party/vendor` (Composer): `razorpay/razorpay`, `firebase/php-jwt`, a very large
  `google/apiclient-services` tree, plus the Composer loader files. Third-party licences apply;
  do not copy the folder; take the payment gateway's own current SDK instead.
- PDF: `helpers/pdf_helper.php` tries TCPDF, then mPDF, then Dompdf (`:129-139,212-264`), whichever
  is installed; each has its own licence (TCPDF and mPDF are GPL/LGPL family; check before reuse).
- `views/terms.php`: markup classes `block-component` and `statement-end-if-in-editor` indicate
  text produced by an online policy generator; its licence and terms of use are not known. Treat
  as copied; the owner needs original or lawyer-written legal text.
- `views/project_terms.php`: a generic agreement template with unfilled placeholders such as
  `[Amount]%`, `[number]`, `[Your Jurisdiction]` and an empty "Signatures" section. Origin unknown;
  never publish as is, and never present it as the signed agreement.
- Mail/SMS templates and the store page include Font Awesome icons (`fas fa-*`), which the project
  rules forbid; replace with the rounded set.
- `Controllers` and views follow the CodeIgniter 3 framework (system folder not examined).
- `creativlab-laravel` is a Laravel app using `nwidart`-style modules (`Modules/`, `modules_statuses.json`)
  and a purchased-theme layout (the `Modules/Attendance` view mentions a signed installer); treat
  that code as licensed and do not copy it; use it only as a behaviour reference.
- The Android `andoid_app` folder is a thin wrapper, out of scope here.

## 9. Open questions for the owner

1. Which instalments must be paid before the final files are released (all, or a share)?
2. How long after handover does fix support last, and does it differ for small jobs?
3. Does the client sign an agreement in the app, and should acceptance be mandatory before the
   last instalment or before ownership passes?
4. Are repositories or hosting credentials ever delivered, or only files and a walkthrough?
5. Are licence keys wanted at all (for store products or for software the studio licences), or is
   a licence just a statement on the invoice?
6. Should downloads expire for project files (the store used one year), or stay available while
   the client's account lives?
