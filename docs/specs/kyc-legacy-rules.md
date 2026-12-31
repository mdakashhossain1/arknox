# KYC: legacy rules

Sources read: `arknox-legacy-code/code` (CodeIgniter 3) and `creativlab-laravel`. All paths below
are under `arknox-legacy-code/code/application/` unless stated. Nothing in the legacy code was
changed. No personal data or secrets are copied here; real KYC files and user rows exist in
the old repository and are only counted.

## 1. What the old code actually does

The old "KYC" is one uploaded file plus a few profile fields. There is no verification, no
reviewer, no status and no expiry. A client counts as "KYC done" the moment a file is
attached to the user row.

### 1.1 Data collected

| Item | Where stored | Source |
| :--- | :--- | :--- |
| Phone (10 digits, OTP verified when changed) | `users.phone` | `controllers/Users.php:452,471-481,618` |
| Alternate phone (optional) | `users.alternate_phone` | `Users.php:463` |
| Gender (Male, Female, Other) | `users.gender` enum | `datbase/u180592607_arknox_offecal.sql:1042` |
| Date of birth | `users.dob` varchar(11), not a date type | same file `:1043` |
| Citizenship (free text) | `users.citizenship` | `Users.php:452` |
| Address (free text, one line) | `users.address` varchar(255) | `Users.php:452` |
| Name, username | `users.first_name`, `last_name`, `username` | `Users.php:463` |
| Profile photo | `users.profile_picture` | `Users.php:955-1062` |
| One ID file | `users.kyc_document` (file name only) | `Users.php:484-511`, `User_model.php:366` |
| Profile lock flag | `users.profile_locked` tinyint | `migration_database/add_profile_locked_column.sql:4-11` |

Not collected anywhere: separate address proof, company documents, GST number, PAN, ID type or
ID number, expiry date, review status. The only accepted ID types are named in text:
"Aadhaar, Voter ID, Driving License, Passport" (`views/users/master_layout.php:1630`) and
"other valid Indian government-issued ID" (`views/users/general_setting.php:362`). The type is
never saved. (The `.pdf` found in the old upload folder with a business registration
certificate name shows a client once uploaded a company paper into the same single slot.)

### 1.2 Step by step, client side

1. Client signs up or signs in with Google. Login does no KYC check
   (`controllers/Login.php:187`, `Login_with_security.php:205`). Sign-up leaves phone, gender,
   dob, citizenship, address and KYC empty (rows with only name, email and OAuth id exist in
   the dump).
2. After sign-in, every client page that uses the master layout runs `check_profile_completion`
   (`views/users/master_layout.php:1571-1580`). If incomplete, a modal opens 2 seconds after
   load, listing missing items with a percentage ring and a "Later" button
   (`master_layout.php:1582-1673`). The dashboard and profile pages also compute it
   (`controllers/Dashboard.php:209`, `Users.php:860`).
3. The "complete" rule is exactly four non-empty fields: phone, gender, dob, kyc_document
   (`models/User_model.php:378-383`). Citizenship, address and photo are not part of it, though
   the form asks for them.
4. The settings page shows four step cards: profile photo, personal information, KYC document,
   "account security" (the last one is just the KYC test again, so KYC is counted twice)
   (`views/users/general_setting.php:15-28,100-140`). The KYC card says "Verified" as soon as a
   file exists (`:118-120`, `:367`).
5. The client fills one long form. Required on save: first name, last name, dob, citizenship,
   phone, address (`Users.php:452-460`). A changed phone must carry `phoneVerified=1`
   (`Users.php:471-481`), set by an SMS OTP step: 6 digit code, valid 10 minutes, 3 requests
   per hour per number (`Users.php:600-722`).
6. The client picks one file (jpg, jpeg, png, pdf, up to about 10 MB) in the same form
   (`Users.php:485-489`, `general_setting.php:378`). Saved under
   `uploads/kyc_documents/` with `uniqid()` plus the cleaned original name
   (`Users.php:489`).
7. On upload the profile is locked: `profile_locked=1` (`Users.php:504-505`). Name, username,
   gender, dob, citizenship, phones and address cannot change afterwards; only the photo and
   the password can (`Users.php:431-449`, `general_setting.php:380,418`). The form warns about
   this beforehand (`general_setting.php:379-381`).
8. The client cannot delete or replace the file: the delete endpoint is a stub that always
   refuses "for compliance" (`Users.php:1064-1075`) and the form hides the file input once a
   file exists (`general_setting.php:365-377`). Replacing needs support or an admin.
9. When a profile first becomes complete, an email goes to the admins (see 1.4)
   (`User_model.php:189-218`).

### 1.3 Step by step, admin side

1. Admin area is gated only by a session role check (`controllers/Admin.php:9-11`). All admins
   see everything; there are no roles.
2. The customers list derives a "KYC status" in the view: gender, dob, citizenship and file all
   non-empty gives "complete" (`views/admin/users.php:233-235,316-320`). This is a different
   rule from the client side (citizenship counted, phone not), so the two screens can
   disagree.
3. "Start Project" is greyed out with "KYC Required - Cannot start project" when incomplete
   (`views/admin/users.php:387-388`). The real block is server side in two places:
   - `Admin::start_new_project` redirects with an error listing the missing labels when a
     `user_id` is given (`controllers/Admin.php:230-250`).
   - `Admin::save_project_order` refuses to create the project with the same message
     (`Admin.php:252-267`).
4. Admin can open the file in a new tab or download it from a direct URL, upload another file,
   remove it, and tick or untick "profile locked" (`views/admin/users.php:580-620`,
   `Admin.php:51-142,193-228`). The admin upload takes pdf, jpg, jpeg, png, doc, docx up to
   5 MB and names the file `kyc_<id>_<time>` (`Admin.php:118-123`).
5. Admin unlock: the `profile_locked` box on the edit form; it is overwritten to 0 whenever the
   box is not ticked, so saving any other change silently unlocks the profile
   (`Admin.php:87-92`).
6. Deleting a user deletes the KYC file with it (`User_model.php:336-342`); this is the only
   retention rule, and it is "delete at once".

There is no approve, reject or "needs more information" step. The admin never records that
they looked at the file.

### 1.4 What blocks, and what does not

| Action | Blocked without KYC? | Source |
| :--- | :--- | :--- |
| Create or start a project (admin side) | Yes | `Admin.php:239-245,258-266` |
| Client sign in, dashboard, store, downloads | No | `Login.php:187` |
| Paying an instalment | No check found | grep of `check_profile_completion` shows only the places above |
| Delivery or handover | No check found | same |
| Store purchases | No | same |

So the old rule is "before the project starts", enforced when the admin creates it. It is a
staff-side gate, not a client-side one: the client only sees a reminder modal.

### 1.5 Mail, SMS and notices

- Admin mail "New User Profile Completed" to the first admin, other admins in CC, built from
  `views/emails/admin_profile_completion_notification.php`, sent by `send_template_mail` from
  "ArKnox System". It carries the client's name, contact details, gender, dob, address, a link
  to the admin user list and to a view page by row id (`User_model.php:417-475`, link built at
  `:462-463`).
- No mail to the client on upload, approval, rejection or a missing document.
- SMS: only the OTP for the phone (`Users.php:727-744`, template 197640, `libraries/Sms_lib.php`).
- In-page: the completion modal and the settings page banners above. Admin flash error when a
  project is blocked.
- No cron job touches KYC.

### 1.6 Third-party calls

- SMS gateway for the phone OTP (`libraries/Sms_lib.php`, `helpers/sms_helper.php`).
- Face check on the profile photo: browser-side detection posted as JSON, the server only checks
  file type and size (`Users.php:992-1015`, `config/face_validation.php`). Not a KYC check on
  the ID file. Nothing compares the face to the ID.
- No Aadhaar, DigiLocker, PAN, GST, video-KYC or any verification API anywhere in the old code.
- creativlab-laravel has only a `users.kyc_status` string column added by a migration
  (`creativlab-laravel/database/migrations/2026_10_17_000001_add_legacy_production_columns.php:14`)
  and no module, controller, route or view that uses it. Its values are undefined.

## 2. Business rules that must survive

1. A project does not start (cannot be created or moved to active) for a client who is required
   to have KYC and has not finished it. Keep the gate server side, on the project action itself.
   (Old: `Admin.php:239-266`. Decided 2026-12-13: required once a project is created, India
   only, not at sign up: `projects-billing.md:75-78`.)
2. The required set must be one definition used by every screen (the old code had two).
3. Once KYC is accepted, the identity fields it vouched for (legal name, dob, address) are
   frozen for the client; changes go through staff or a new review. Keep the idea, replace the
   blunt "lock everything" (old `Users.php:431-449`). The photo and password stay editable.
4. A client cannot delete an accepted KYC file; staff can, with a reason. (Old `Users.php:1064-1075`.)
5. Phone must be OTP verified before it counts, 6 digit code, 10 minute life, 3 requests per
   hour. Already in the new API as `phone_verified_at` (`apps/api/src/models/_entities/users.rs:31`).
6. Staff are told when a client finishes KYC so someone can start the project (old admin
   mail). Keep as a notice, but not with the client's personal data in the mail body.
7. Deleting an account removes the KYC file (old `User_model.php:336-342`); new rule must also
   respect any legal retention period, which the owner must set.
8. Owner decisions already recorded: India only; clients outside India have no KYC; Aadhaar
   number is never stored; an OTP based verification service is planned
   (`projects-billing.md:75-78,461`, `admin-legacy.md:57-58,167,181-183`,
   `admin.md:31-33`). Owner and Finance may see KYC files, Support may not
   (`admin-legacy.md:181-182`).

## 3. Pain points (why the owner found it lengthy)

1. It is asked all at once on one long form: six required text fields, a verified phone, a
   photo, an ID file, and the client is told it is irreversible. The old flow had no guidance
   about what is needed first.
2. It is not tied to the project. A client sees a "complete your profile" modal long before
   any project exists, and it re-opens on every page load, but the real gate is only hit later
   when staff try to start the project, so the client learns late that work is waiting on them.
3. Everything is on the client: no pre-filled data, no choice of the quickest proof, one slot
   for all document types, a manual upload of a photo of a card.
4. A wrong upload cannot be fixed by the client (no delete, form locked) and there is no
   rejection message; the client cannot tell if staff looked at it. The word "Verified"
   shows at upload time, which is untrue.
5. Staff must read the file by hand and there is no queue, status or comment, so there is no
   clear "waiting on us" state.
6. A locked profile with a typo in name or dob can only be fixed by an admin editing the user.
7. Three "ID" needs get mixed: phone check, photo check and ID file. They could be separate
   short steps, each done once and only when needed.

## 4. Bugs and security holes in the old code (do not carry over)

| # | Finding | Source |
| :--- | :--- | :--- |
| 1 | Public file URLs: KYC files are served straight from `uploads/kyc_documents/` by the web server with no access check, `no .htaccess` in `uploads/`, and the view links to the direct path. Anyone with the name can read an ID. | `general_setting.php:369`, `Users.php:486`, no `uploads/.htaccess` found |
| 2 | Guessable names: admin uploads are `kyc_<row id>_<unix time>` and the dump holds a name of that form, so the name can be guessed. Client uploads are `uniqid()` (time based) plus the original file name, which often contains the person's name or ID type. | `Admin.php:123`, `Users.php:489` |
| 3 | Row ids are used for access: `admin/get_user_details/<id>`, `update_user/<id>`, `delete_kyc_document/<id>`, `delete_user/<id>`, `view_user/<id>`. The full user row, including the KYC file name, is returned as JSON. | `Admin.php:40-48,51,183,194`, `User_model.php:463` |
| 4 | No CSRF protection; deletes via plain link or POST with no token (from `admin-legacy.md:116-117`). | `config/config.php:462` |
| 5 | The admin gate is only a session role. No per-role permission, no log of who viewed or deleted an ID. | `Admin.php:9-11` |
| 6 | Upload checks trust name and extension, not content. Admin form also allows `doc` and `docx`. Size limit for clients is 10 MB. A file cannot be scanned. | `Users.php:487-488`, `Admin.php:121-122` |
| 7 | "Verified" is shown on upload with no review; the server never records a reviewer, time or status. | `general_setting.php:119,367` |
| 8 | The phone OTP result is a flag the browser posts (`phoneVerified`), and the server does not check it against the stored verification, so an unverified phone can be saved. | `Users.php:473-480` vs `models/PhoneOtp_model.php:98-128` |
| 9 | The OTP, with the phone number, is written to the application log on every failed try, and phone numbers are logged on success. | `PhoneOtp_model.php:74`, `Users.php:663,668,716` |
| 10 | A profile can be unlocked by accident: saving the admin edit form with the lock box unchecked sets `profile_locked=0`. | `Admin.php:87-92` |
| 11 | The "KYC complete" rule differs between client, admin and the project gate (phone and gender vs citizenship). The admin list's "complete" test does not match the check that blocks the project. | `User_model.php:378-383` vs `views/admin/users.php:233-235` |
| 12 | The face check on the photo is browser-side; if `face_validation_data` is missing the server accepts the image. | `Users.php:1005-1015` |
| 13 | Admin mail with full personal data goes to every admin address, and links to a page by row id. | `User_model.php:446-464` |
| 14 | A dev-only test route sends a profile notification for any `user_id` (guarded by `ENVIRONMENT`). | `Users.php:530-600` |
| 15 | No expiry, no re-check, no retention rule, no consent text; files remain until the account is deleted. | whole module |
| 16 | KYC images, a database dump with real users and `.env` sit in the old repository and in `main` history of the arknox repo. They must never be copied into the new platform and need a decision on deleting them. | `uploads/kyc_documents/` (12 files), `datbase/*.sql`, `memory/legacy-code-sources.md:15` |
| 17 | `dob` stored as `varchar(11)` and `citizenship` as free text, so nothing can be validated or compared. | SQL `:1043-1044` |
| 18 | Delete of a user removes the file with `unlink` and no audit entry; if the DB delete fails the file is already gone. | `User_model.php:336-346` |

### Third-party or licensed code

KYC itself uses no third-party library. Items nearby that need a licence check: Bootstrap and
Font Awesome in the old views (icons must be replaced, project rule), the SB Admin 2 template
in `design/` (MIT), `libraries/Google2fa_lib.php`, and the vendor tree in
`application/third_party/vendor` (razorpay, firebase/php-jwt). None is needed for KYC.

## 5. What exists in the new platform

- No KYC, identity-document, address-proof or Aadhaar code, table, setting or message exists
  in `arknox-platform/apps` (grep for kyc, aadhaar, identity document found nothing in
  source; "identity" hits are only OAuth identities).
- Specs only: the decisions in `docs/specs/projects-billing.md:75-78,461`, `admin.md:31-33`,
  `admin-legacy.md:57-58,118-119,167,181-183`, and "KYC files" listed as not built in
  `docs/progress/integration-verification-2026-12-24.md:54`.
- Building blocks that can be reused: phone with `phone_country` and `phone_verified_at` on
  users (`apps/api/src/models/_entities/users.rs:24-31`, OTP flow in `panel/src/account/VerifyPhone.tsx`);
  a private file module that sniffs content, stores under random keys and serves only through
  an access-checked route (`apps/api/src/files.rs:1-5`); staff roles with Owner, Finance and
  Support, and an audit log (`docs/specs/admin-legacy.md:165-182`, `models/audit_logs.rs`).

## 6. Unknowns for the owner

1. When exactly does "project created" block: no work until KYC is accepted, or no payment
   either? Old code blocked only project creation.
2. Which proof is the minimum: one government ID only (as before), or ID plus address proof
   plus photo? Is a selfie match needed?
3. Do company clients (GST, PAN, business registration) need different papers from individuals,
   and is a GST number needed on invoices? The old code had no field for it.
4. Is staff review required after an OTP-based verification service says yes, or does a pass
   count as approved? Who approves (Owner, Finance) and within what time?
5. Which provider for OTP-based verification, and is DigiLocker acceptable? Aadhaar number must
   never be stored; may only a masked last four digits and a reference be kept?
6. Should a document expire or be re-checked (yearly, on name change, on a large project)?
7. How long are files kept after delivery, and after an account is deleted? Legal advice on
   Indian retention and deletion rights is needed.
8. What must the client be told and agree to before uploading (purpose, retention)?
9. Can a client change legal name, dob or address after acceptance, and through whom?
10. Existing clients with files already uploaded: grandfather them as accepted, or ask again?
    The 12 old files and the dump must be deleted or moved to private storage; owner to decide.
11. Should Support see a yes or no status only, never the file (current decision) and may Owner
    download the file or only view it?
12. For clients outside India: truly nothing, or a lighter check later (sanctions, business
    registration) per country?
13. Mail wording: which notices go to the client (received, accepted, rejected with a reason,
    reminder) and to which staff group.

## 7. Suggested direction (a proposal, owner decides)

- Ask only when the first project is created, as short guided steps, each saved on its own:
  1) confirm phone by OTP (already built), 2) one verification step by the provider or one ID
  upload, 3) address only if the provider does not return it.
- Statuses to record: not started, in progress, submitted, accepted, rejected with a reason
  code, expired. Store the reviewer, time and reason; the API returns codes, not sentences.
- Files in private storage with random keys, served by an access-checked route; row id never
  leaves the server, only a `pid`; every view of a file is audit logged.
- One definition of "KYC complete" in the API, used by the project gate and every screen.
- Staff mail without personal data, a link by `pid`; client mail for received, accepted,
  rejected, and a reminder.
