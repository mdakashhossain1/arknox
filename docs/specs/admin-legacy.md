# Staff admin: rules from the old system

Source: `arknox-legacy-code/code`. Paths below are relative to `application/`.
`Admin` means `controllers/Admin.php`. Numbers are line numbers.

`creativlab-laravel`: a search of its Admin module, middleware, Team module and route files
found no role or permission system to reuse. It was not audited feature by feature.

## 1. Admin login and roles

- Separate `admins` table: email, username, bcrypt password, TOTP secret, 2FA flag
  (`datbase/*.sql` in the code root, table `admins`).
- One sign-in form for all. The email is checked in `admins` first, then `users`
  (`models/User_model.php:23-54`).
- **One role only.** Every admin can do everything, including creating, editing and deleting
  other admins (`Admin:2163-2229`). No permissions, no audit log.
- Guard: session `user_role == 'admin'` (`Admin:9`, `controllers/SeoServices.php:13`,
  `controllers/ImageController.php:8`, `controllers/Dashboard.php:257`).
- 2FA is optional TOTP (`Admin:2254-2370`). Five failed codes per admin per hour lock it
  (`controllers/Login.php:245-250`).
- "Remember me" gives a 30-day token that signs the admin in without password or 2FA
  (`controllers/Login.php:27-45`, `models/TwoFactor_model.php:138-243`).
- Turnstile on the form only when set to required (`controllers/Login.php:83-118`).
- Session lasts 24 hours (`config/config.php:391`). Admins bypass maintenance mode
  (`controllers/Home.php:35`, `controllers/Blog.php:50`).

## 2. Features

| Group | Feature | Data | Source |
| :--- | :--- | :--- | :--- |
| Overview | Counts, revenue, monthly charts, project progress, cron warning | users, payments, projects, content, cron logs | `Dashboard.php:112-195` |
| Overview | Notifications: sign-ups and store orders of the last 24 h, latest 5 | users, store_orders | `Admin:1421-1468` |
| Customers | List, edit, delete users; lock profile; manage photo and KYC file | users, uploads | `Admin:31-228` |
| Customers | Read, mark, reply to and delete user messages | messages | `Admin:1344-1481` |
| Customers | Send, edit, delete messages to a user | admin_messages | `Admin:954-965`, `1484-1537` |
| Projects | Create with payment schedule, edit, delete; active, completed and hold lists | project_orders, payment_periods | `Admin:230-401`, `969-1143` |
| Billing | Approve offline (bank transfer) payments; pending, approved, rejected lists | offline_payments, payment_periods | `Admin:2487-2577` |
| Billing | Offline payment instructions, on or off | offline_payment_settings | `Admin:2580-2612` |
| Billing | All due and paid instalments; send a reminder to one user | payment_periods | `Admin:2699-2764` |
| Billing | Monthly SEO service: add, change amount, hold, stop, delete | project_orders, payment_periods | `controllers/SeoServices.php` |
| Billing | Client site monitor and usage invoices: view, generate, mark paid or unpaid | users.monitor_api_*, remote API | `Admin:4073-4254` |
| Store | Products, categories, files (upload or link), gallery | store tables, uploads | `Admin:3127-3615`, `3873-4067` |
| Store | Orders, order detail, invoice, download history, download a file | store_orders, downloads | `Admin:3620-3868` |
| Content | Blog posts, categories, tags, draft or publish | blog tables | `Admin:2771-3120` |
| Content | Portfolio, FAQ, video testimonials, home banners | respective tables, uploads | `Admin:1146-1211`, `1540-1805`; `ImageController.php` |
| Site | Raw head, footer and JSON-LD code; sitemap.xml; robots.txt | code tables, web root files | `Admin:1214-1341` |
| Settings | SMTP, Razorpay, Cashfree, Google sign-in, Turnstile, maintenance, reminder frequency, social links | settings | `Admin:1808-2157`, `2617-2648` |
| Settings | Send test and sample emails | none | `Admin:437-934`, `1941-1975` |
| Staff | Admin accounts and their 2FA | admins | `Admin:2163-2370` |
| Staff | Employee records with salary, generated employee number | employees | `Admin:2374-2480` |
| Operations | Cron logs, manual test runs, SMS tests | cron_logs | `controllers/CronTest.php`, `SmsTest.php` |

## 3. Business rules to keep

### Projects and instalments

- A project needs a complete client profile: phone, gender, date of birth and KYC document
  (`models/User_model.php:364-409`, `Admin:256-267`).
- Project status: `active`, `hold`, `success`. Instalment status: `pending`, `hold`, `success`.
  A hold keeps a note.
- Each instalment has a label, amount, currency, issue date and last date (`Admin:294-312`).
- When all instalments are paid the project becomes `success`; SEO services never do
  (`models/Admin_model.php:805-856`).

### Tax (India only today)

- Amounts are stored without tax. 18% GST is added at online payment, with a per-project
  `gst_applicable` switch (`Admin:281`, `1050-1100`; `PaymentController.php:191-230`).
- New design: tax is a per-country, per-item rule, not a constant.

### Payments

- Offline: user sends reference number and screenshot; amount must equal the instalment;
  status `pending` (`PaymentController.php:56-158`).
- Approval sets the offline payment and instalment to `success`, records today as the paid
  date and checks project completion (`Admin:2506-2538`, `models/Admin_model.php:161-189`).
- The old admin has a rejected list but **no reject action**. Add one with a reason.

### Monthly SEO service

- Amount above 0, up to 10,00,000 (INR), two decimals (`models/Seo_model.php:6`, `169-173`).
- Billing day is the start day, capped at 28. Due 7 days later. One bill per service per month
  (`models/Seo_model.php:7`, `49`, `108-139`).
- Status `active`, `hold`, `success` (stopped). Only unpaid months can be re-priced; a new
  amount may also apply to the open bill (`models/Seo_model.php:55-78`).
- A service with any paid month cannot be deleted, only stopped (`models/Seo_model.php:82-95`).

### Store, content, staff

- Admin downloads need a completed, unexpired order and are logged (`Admin:3814-3842`).
- Only published posts and active products are in the sitemap (`Admin:2842`, `3237`).
- A portfolio item needs at least one image; one is primary (`Admin:1556`, `1613`).
- Employee email and phone are unique (`Admin:2390-2395`). Do not carry over religion or
  blood group unless there is a legal need.

### Emails, cron and third parties

- On project creation the client is emailed the schedule (`Admin:328-401`). A new SEO bill is
  emailed with a pay link (`models/Seo_model.php:141-167`).
- Manual reminder lists all of one user's pending payments
  (`models/Admin_model.php:262-295`). Offline approval sends no email.
- Cron `master_cron` (`controllers/Cron.php:204-301`): birthday wishes daily; payment reminders
  every N days (at least 1) when enabled; expired admin token cleanup daily; SEO bills each run.
- Third parties: SMTP, Razorpay, Cashfree, Google OAuth, Cloudflare Turnstile, an SMS provider
  (`libraries/Sms_lib.php`), the client monitor API (`libraries/Creativlab_monitor.php`) and
  `api.qrserver.com` for 2FA QR codes (`libraries/Google2fa_lib.php:41`).

## 4. Security holes: do not carry over

Critical:

1. `CronTest`, `SmsTest` and `SmsExample` have no login check: anyone can send email and SMS
   (including bulk), and read or delete cron logs.
2. `master_cron` is public; its token check is never called, and the token is hard-coded
   (`controllers/Cron.php:383-390`). An encryption key is hard-coded too (`config/config.php:331`).
3. CSRF protection is off (`config/config.php:462`) and deletes accept a plain link, for
   example `Admin:183`, `2225`, `2506`. Only SEO actions have their own token.
4. KYC documents, photos and payment screenshots sit in web-served folders with guessable
   names and no access rule found (`Admin:118-124`, `PaymentController.php:99-119`).
5. The repository holds `.env` and SQL dumps with real data, admin accounts and tokens;
   `.htaccess` only blocks `*.ini`. Check the live server, rotate every secret, import no dump.

High:

6. User detail returns the whole row, including the password hash (`Admin:40-47`). The admin
   list returns TOTP secrets (`models/Admin_model.php:60-64`).
7. Remember-me token stored in plain text, cookie not `Secure`, not revoked on password change
   or 2FA reset (`models/TwoFactor_model.php:149-243`, `Admin:2210-2223`).
8. No password attempt limit; no session ID regeneration at sign-in.
9. 2FA can be disabled for any admin with no password or code (`Admin:2357`). Creating an
   admin "with 2FA" turns it on before any QR is scanned (`Admin:2185-2192`).
10. The TOTP secret is sent to a third-party QR service.
11. Monitor proxy calls any stored URL and path with TLS checks off (`Admin:4106-4208`).
12. Raw code, sitemap and robots editors let any admin run script on every public page.
13. Uploads keep the client's file name (`Admin:1603`, `3181`, `3506`); the editor image check
    trusts the browser's MIME type (`Admin:2663`).
14. Stored payment and mail secrets are passed back to the settings page (`Admin:1808-1819`).
15. No ownership or role checks beyond "is admin"; row ids are exposed everywhere. XSS filter
    is off and several values reach HTML unescaped (`Admin:3670-3672`).

## 5. Bugs: do not carry over

- Offline payment matches the amount without GST while online adds 18%.
- Approval does not check the current status, so it can be repeated or applied to any record.
- Instalment labels read "2st", "3st" (`Admin:305`).
- Editing or deleting a project leaves its instalments unchanged (`Admin:991-1026`); paid
  history can also be deleted (`Admin:1106`).
- The profile check is skipped when no user is given (`Admin:257`).
- Success messages promise GST even when it is off (`Admin:1055`, `1091`).
- The "last date" (due date) is overwritten with the paid date on approval.
- SEO bills are only made for the current month; a month with no cron run is lost.
- Employee number uses highest id + 1 and can collide (`models/Admin_model.php:120-127`).
- `Login_with_security.php` declares a second `Login` class (dead code).

## 6. Third-party or licensed code

- SB Admin 2 template (`views/admin/startnew.php:29`, `557`). Do not reuse.
- Composer packages under `application/third_party/vendor` (not licence-audited).
- Old views use Font Awesome icons and a Summernote editor. Neither is carried over.

## 7. Suggested build order

Ours to decide; only the grouping comes from the old system.

1. **Staff foundation**: staff sign-in with mandatory 2FA, roles and permissions, audit log,
   invite and disable staff.
2. **Customers**: list, detail, suspend, KYC review behind signed, logged access.
3. **Billing**: instalments, offline approval and rejection, payment history, reminders.
4. **Projects and recurring services**: project schedules and the SEO subscription
   (design together with billing).
5. **Support**: one threaded inbox replacing both message tables.
6. **Settings and operations**: gateway and mail settings (write-only secrets), job status.
7. **Store**, when the store is ported.
8. **Content** (blog, portfolio, FAQ, testimonials, banners, SEO files), with the public website.
9. **Employees/HR** and client monitoring, only if still wanted.

Suggested starting roles (not from the old system): owner, admin, finance, support, content.

## 8. Decided by the user on 2026-12-19

- Roles: Owner, Support and Finance. Owner and Finance approve payments (built: both have
  the billing permission) and may see KYC files; Support may not. KYC files are not built.
- KYC is not required before a project for now; add a rule per country later if needed.
- Old employee records and the raw head, footer and code editors are dropped.
- Client site monitoring belongs in Hosting. That work waits until the user attaches the
  monitoring repository.
