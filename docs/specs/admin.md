# Staff admin

Decided 2026-12-13.

- A separate app served at `admin.arknox.in`; no admin code ships in the customer panel.
- Staff sign in with staff accounts; a customer account never gains admin access.
- Two-factor authentication is mandatory for staff.
- The API checks the staff role on every admin request and answers "not found" otherwise.
- Every admin action is written to the audit log; sessions are short.
- At deployment, Cloudflare Access sits in front of the hostname (ask before creating it).
- No temporary secret URL for the sign-in page.

Order: legacy rules (`admin-legacy.md`), flow, technical design, design images and
wireframe, the user's approval, then build.

The user asked for real screens instead of design images: `apps/admin` is built UI first on
sample data, backend after the look is approved.

Legacy areas, rebuilt as our own screens:

1. Settings (without payment gateways and reminders), My account.
2. Content, Operations (job status).

Content fields use one rich text editor (Tiptap); short audit reasons stay plain. The API must
sanitise the HTML against an allow list before saving it.

Support messaging is dropped. Billing, Projects, instalments, recurring services and store
orders wait until the old design is audited (`billing-legacy-audit.md`) and the new data
model is agreed: history must never be overwritten and each table has one writer.

Decided 2026-12-19: employee records and raw code editors are dropped; client site
monitoring moves to Hosting (waiting for the monitoring repository); no KYC before a project
for now. See `admin-legacy.md` section 8 and `admin-wireframe.md`.
