# Client page account tabs and suspending: wireframes

Status: approved by the user on 2026-12-19 ("build it as drawn") and built the same day.

Built: `GET /api/v1/admin/clients/<pid>/account` and `/activity`, `POST .../suspend`,
`.../unsuspend`, `.../keys/<key pid>/revoke`, `.../members/<user pid>/verification` and
`.../password-reset`, each with a 3 to 500 character reason and an audit row. Suspending sets
`organizations.suspended_at`, `suspension_reason` and `suspended_by` together; a suspended
organization's keys fail authentication without being revoked, and creating a key answers
`organization_suspended`. The panel reads `suspended` from `GET /organizations`.

Approved rules this follows (`admin-wireframe.md`, 2026-12-19): suspend is Owner only and at
organization level; API keys and new keys stop, sign in still works with a notice; resend
verification and password reset are offered from admin; every action needs a reason and is
logged; no delete, edit, sign in as the customer, or full key.

## 1. Client page with an account (`/clients/<pid>`)

The tabs below appear only for a client with an account. Quotations, Projects and Balance
stay Owner and Finance only.

```
| Clients / Asha Studio                                                  |
| (AS) Asha Studio  [Active]              [ New quotation ] [ Suspend... ]|
|------------------------------------------------------------------------|
| Overview | Quotations | Projects | Members 2 | API keys 1 | Activity | Balance |
|------------------------------------------------------------------------|
```

### Members tab (`?tab=members`)
```
| Name        Email                Role     Verified   Last sign in        |
| Asha Rao    asha@example.com     Owner    Yes        2 h ago        [:]  |
| Ravi K      ravi@example.com     Member   No         Never          [:]  |
                                              [:] Resend verification
                                                  Send password reset
```
- Resend verification shows only for an unverified member. Both ask for a reason in a small
  dialog, send the customer's existing email, and are logged.
- Who: Owner and Support. Finance sees the list without the menu.
- States: skeleton rows; an email that failed to send says so and keeps the reason.
- Mobile: each member is a card; the menu stays at the end.

### API keys tab (`?tab=keys`)
```
| Name     Prefix        Created       Last used   Status                   |
| Live     ak_9fQ2xLm    3 Dec 2026    2 h ago     Active      [ Revoke... ]|
| Old      ak_Ty71pQa    1 Nov 2026    -           Revoked 8 Dec            |
```
- Revoke is permanent and needs a reason. Who: Owner and Support.
- Only the shown prefix ever appears; never the full key.
- States: no keys; an already revoked key refreshes the list, and the dialog stays open to say so.

### Activity tab (`?tab=activity`)
```
| [ This organization ]  [ Members' sign-ins ]                            |
| Time (your zone)  Who              Action           IP                  |
| 13 Dec, 10:42     Riya (Staff)     Revoked a key    203.0.113.7         |
|   > Reason: key posted publicly                                         |
| 13 Dec, 10:30     Asha (Customer)  Created a key    198.51.100.4        |
|                                              [ Load more ]              |
```
- Members' sign-ins is a separate filter, because sign-ins belong to the person.
- Every role sees it, because it is about this client only. Events about money, and about the
  quotations, projects, services and orders behind it, are left out for a role without the
  billing permission (Support); the same holds for its own rows in the audit log and on Home.
- Verification and password reset mails are logged with the member's public id. Staff read the
  member's address there while the account exists.

## 2. Suspend and unsuspend (Owner only)

```
+-- Suspend Asha Studio? ---------------------+
| Its API keys stop working at once and no    |
| new keys can be made. Members can still     |
| sign in and see a notice.                   |
| Reason (required) [_______________________] |
| Type the organization name [______________] |
|                  [Cancel]  [Suspend]        |
+---------------------------------------------+
```
- After suspending, the page shows `[Suspended]` and a red notice under the title:
  "Suspended by Riya on 13 Dec 2026, 10:42", with the reason. The button becomes
  "Unsuspend...", which asks for a reason only.
- The client list row menu offers the same two actions; the Suspended status filter works.
- Home's "Suspended organizations" line starts counting.
- Mobile: the dialog becomes a bottom sheet.

## 3. Customer panel notice (new, small)

Shown on every panel page while the organization is suspended.
```
+------------------------------------------------------------------------+
| (!) This workspace is suspended. API keys are paused and new keys      |
|     cannot be made. Contact support to restore access.                 |
+------------------------------------------------------------------------+
| API keys                                        [ Create key ] (off)   |
```
- No reason is shown to the customer; staff reasons stay internal.
- The Create key button is off with the same message in a tooltip.

## Built as drawn

- The panel notice shows the text above, with no support address, since none is drawn.
- Suspending sends the customer no email.
